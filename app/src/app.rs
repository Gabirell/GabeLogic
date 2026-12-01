//! The GabeLogic window.
//!
//! ```text
//! ┌ GabeLogic · project ▾ · patches (one per thing) · ⏵ ⟲ ↶ ↷ · Save ──────┐
//! │ Library  │                                          │ Inspector         │
//! │ (search, │              canvas (boxes, wires,       │───────────────────│
//! │  groups) │              live values)                │ Code (Luau),      │
//! │          │                                          │ two-way           │
//! ├──────────┴──────────────────────────────────────────┴───────────────────┤
//! │ Stage seen from above (W A S D moves the Player)      │ Console          │
//! └──────────────────────────────────────────────────────────────────────────┘
//! ```
//!
//! The patch always runs. Any change (boxes, inspector or code) goes into
//! the running patch at once, and into the code / the boxes on the other
//! side.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use egui::{Color32, Key, RichText};
use gabe_patch::project::Project;
use gabe_patch::{luau_in, luau_out, Library, Patch, Stage};
use gabe_patch_run::Runner;
use gabe_patch_ui::canvas::{self, BoxDrag, CanvasState};
use gabe_patch_ui::{code_view, inspector, stage_view, style, Live};

/// Things the command line can ask of the window (screenshots for the guide).
#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub frames: u64,
    pub keys: Vec<(String, u64, u64)>,
    pub screenshot: Option<PathBuf>,
    pub select: Option<u64>,
    pub patch: Option<u64>,
    pub hide_code: bool,
}

enum CodeState {
    Synced,
    Notes(Vec<String>),
    Error(String),
}

pub struct App {
    /// The code panel's search, and the box it last showed.
    code_search: code_view::CodeSearch,
    /// "Save this box as…" being named.
    save_box: gabe_patch_ui::save_box::SaveBox,
    /// The game's mouse over the stage (last frame) and gamepads.
    mouse: stage_view::StageMouse,
    pads: crate::pad::Pads,
    lib: Library,
    root: PathBuf,
    project: Project,
    current: usize,
    runner: Runner,
    canvas: CanvasState,
    code: String,
    code_state: CodeState,
    code_focus: bool,
    undo: Vec<(usize, Patch)>,
    redo: Vec<(usize, Patch)>,
    last_change: f64,
    running: bool,
    search: String,
    left_tab: usize,
    message: String,
    examples: Vec<String>,
    import_path: String,
    show_import: bool,
    plan: Plan,
    frame: u64,
    shot_sent: bool,
    new_thing: String,
}

const KEYS: [(Key, &str); 22] = [
    (Key::W, "W"), (Key::A, "A"), (Key::S, "S"), (Key::D, "D"), (Key::E, "E"), (Key::Q, "Q"), (Key::R, "R"), (Key::F, "F"),
    (Key::Space, "Space"), (Key::ArrowUp, "Up"), (Key::ArrowDown, "Down"), (Key::ArrowLeft, "Left"), (Key::ArrowRight, "Right"),
    (Key::Enter, "Enter"), (Key::Num1, "1"), (Key::Num2, "2"), (Key::Num3, "3"), (Key::Z, "Z"), (Key::X, "X"), (Key::C, "C"), (Key::G, "G"), (Key::T, "T"),
];

/// The project folders under `examples/`, by their path inside it.
pub fn list_examples(root: &Path) -> Vec<String> {
    let mut v = Vec::new();
    fn walk(dir: &Path, base: &Path, v: &mut Vec<String>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut ds: Vec<_> = rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        ds.sort();
        for d in ds {
            if d.join("stage.json").is_file() {
                v.push(d.strip_prefix(base).unwrap().to_string_lossy().to_string());
            } else {
                walk(&d, base, v);
            }
        }
    }
    walk(root, root, &mut v);
    v
}

impl App {
    pub fn new(lib: Library, root: PathBuf, project: Project, plan: Plan) -> App {
        let runner = Runner::new(project.stage.clone()).expect("Luau starts");
        let examples = list_examples(&root);
        let mut app = App {
            lib,
            root,
            project,
            current: 0,
            runner,
            canvas: CanvasState::default(),
            code: String::new(),
            code_state: CodeState::Synced,
            code_focus: false,
            undo: Vec::new(),
            redo: Vec::new(),
            last_change: -10.0,
            running: true,
            search: String::new(),
            left_tab: 0,
            message: String::new(),
            mouse: Default::default(),
            pads: crate::pad::Pads::new(),
            code_search: Default::default(),
            save_box: Default::default(),
            examples,
            import_path: String::new(),
            show_import: false,
            plan,
            frame: 0,
            shot_sent: false,
            new_thing: String::new(),
        };
        app.open_project_state();
        if let Some(owner) = app.plan.patch {
            if let Some(i) = app.project.patches.iter().position(|p| p.owner == owner) {
                app.current = i;
            }
        }
        app.canvas.selected = app.plan.select;
        app.refresh_code();
        app
    }

    /// After opening a project: a fresh runner with every patch on it.
    fn open_project_state(&mut self) {
        self.runner = Runner::new(self.project.stage.clone()).expect("Luau starts");
        self.current = 0;
        self.canvas = CanvasState::default();
        self.undo.clear();
        self.redo.clear();
        for i in 0..self.project.patches.len() {
            self.reload(i);
        }
        self.refresh_code();
        if !self.project.notes.is_empty() {
            self.message = self.project.notes.join(" · ");
        }
    }

    fn open(&mut self, name: &str) {
        match Project::load(&self.root.join(name), &self.lib) {
            Ok(p) => {
                self.project = p;
                self.open_project_state();
                self.message = format!("Opened {name}");
            }
            Err(e) => self.message = e,
        }
    }

    /// Put a patch's current boxes into the running game.
    fn reload(&mut self, idx: usize) {
        let Some(p) = self.project.patches.get(idx) else { return };
        let stage = self.project.stage.clone();
        let names = |id: u64| stage.name_of(id);
        match luau_out::compile_traced(p, &self.lib, &names) {
            Ok(code) => {
                let _ = self.runner.set_patch(p.owner, &code);
            }
            Err(e) => {
                self.runner.errors.insert(p.owner, e);
            }
        }
    }

    fn refresh_code(&mut self) {
        let Some(p) = self.project.patches.get(self.current) else {
            self.code.clear();
            return;
        };
        let stage = self.project.stage.clone();
        let names = |id: u64| stage.name_of(id);
        match luau_out::compile(p, &self.lib, &names) {
            Ok(c) => {
                self.code = c;
                self.code_state = CodeState::Synced;
            }
            Err(e) => self.code_state = CodeState::Error(e),
        }
    }

    fn push_undo(&mut self, before: Patch, now: f64) {
        // Many small changes in a row (dragging a number) are one step.
        if now - self.last_change > 0.6 || self.undo.last().is_none_or(|(i, _)| *i != self.current) {
            self.undo.push((self.current, before));
            if self.undo.len() > 200 {
                self.undo.remove(0);
            }
        }
        self.last_change = now;
        self.redo.clear();
    }

    fn changed(&mut self, before: Patch, now: f64, from_code: bool) {
        self.push_undo(before, now);
        self.reload(self.current);
        if !from_code {
            self.refresh_code();
        }
    }

    fn undo_redo(&mut self, back: bool) {
        let (from, to) = if back { (&mut self.undo, &mut self.redo) } else { (&mut self.redo, &mut self.undo) };
        if let Some((i, p)) = from.pop() {
            if let Some(cur) = self.project.patches.get_mut(i) {
                to.push((i, std::mem::replace(cur, p)));
                self.current = i;
                self.reload(i);
                self.refresh_code();
            }
        }
    }

    /// The box library's folder (boxes of one's own go in its `mine/`).
    fn lib_dir(&self) -> PathBuf {
        gabe_patch::Library::find_boxes_dir().unwrap_or_else(|| self.root.join("boxes"))
    }

    fn save(&mut self) {
        match self.project.save(&self.lib) {
            Ok(()) => self.message = format!("Saved to {}", self.project.dir.display()),
            Err(e) => self.message = format!("Not saved: {e}"),
        }
    }

    fn keys(&self, ctx: &egui::Context) -> HashSet<String> {
        let mut k = HashSet::new();
        if !self.plan.keys.is_empty() || self.plan.screenshot.is_some() {
            for (name, a, b) in &self.plan.keys {
                if (*a..*b).contains(&self.frame) {
                    k.insert(name.clone());
                }
            }
            return k;
        }
        if ctx.wants_keyboard_input() {
            return k;
        }
        ctx.input(|i| {
            for (key, name) in KEYS {
                if i.key_down(key) {
                    k.insert(name.to_string());
                }
            }
            if i.modifiers.shift {
                k.insert("Shift".into());
            }
        });
        k
    }

    fn live(&self) -> Live {
        let owner = self.project.patches.get(self.current).map(|p| p.owner).unwrap_or(0);
        Live {
            wires: self.runner.wires.iter().filter(|((o, _), _)| *o == owner).map(|((_, b), v)| (*b, v.clone())).collect(),
            ran: self.runner.ran.iter().filter(|((o, _), _)| *o == owner).map(|((_, b), t)| (*b, *t)).collect(),
            time: self.runner.time,
            error: self.runner.errors.get(&owner).cloned(),
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("◆ GabeLogic").strong().size(16.0).color(style::ACCENT));
            ui.separator();
            let title = if self.project.stage.name.is_empty() { "untitled".to_string() } else { self.project.stage.name.clone() };
            ui.menu_button(format!("📁 {title}"), |ui| {
                ui.set_min_width(260.0);
                ui.label(RichText::new("Examples").small().color(style::DIM));
                egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                    let mut group = String::new();
                    for e in self.examples.clone() {
                        let (g, n) = e.rsplit_once('/').map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or((String::new(), e.clone()));
                        if g != group {
                            ui.label(RichText::new(&g).strong());
                            group = g;
                        }
                        if ui.button(format!("   {n}")).clicked() {
                            self.open(&e);
                            ui.close_menu();
                        }
                    }
                });
                ui.separator();
                if ui.button("⬇  Import a Gabe Engine scene (.gabe)…").clicked() {
                    self.show_import = true;
                    ui.close_menu();
                }
            });
            if ui.button("💾 Save").on_hover_text("⌘/Ctrl+S: the stage and every patch as .luau files").clicked() {
                self.save();
            }
            ui.separator();
            // One tab per thing with logic.
            for i in 0..self.project.patches.len() {
                let p = &self.project.patches[i];
                let name = self.project.stage.name_of(p.owner).unwrap_or_else(|| p.name.clone());
                let err = self.runner.errors.contains_key(&p.owner);
                let text = RichText::new(format!("{}{}", if err { "⚠ " } else { "" }, name)).color(if err { style::ERROR } else { style::TEXT });
                if ui.selectable_label(self.current == i, text).clicked() && self.current != i {
                    self.current = i;
                    self.canvas = CanvasState::default();
                    self.refresh_code();
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("↷").on_hover_text("Redo (⌘/Ctrl+Shift+Z)").clicked() {
                    self.undo_redo(false);
                }
                if ui.button("↶").on_hover_text("Undo (⌘/Ctrl+Z)").clicked() {
                    self.undo_redo(true);
                }
                if ui.button("⟲ Start again").on_hover_text("Everything back where it began; every patch starts again").clicked() {
                    self.runner.reset();
                }
                let (icon, tip) = if self.running { ("⏸ Pause", "Patches run all the time; pause to look closely") } else { ("⏵ Run", "Run again") };
                if ui.button(icon).on_hover_text(tip).clicked() {
                    self.running = !self.running;
                }
                ui.label(RichText::new(format!("{:.1} s", self.runner.time)).monospace().color(style::DIM));
            });
        });
    }

    fn library(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.left_tab, 0, "Boxes");
            ui.selectable_value(&mut self.left_tab, 1, "Stage");
        });
        ui.separator();
        if self.left_tab == 1 {
            self.things(ui);
            return;
        }
        ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("🔍 find a box").desired_width(f32::INFINITY));
        ui.label(RichText::new("Drag a box onto the canvas, or double-click the canvas.").small().color(style::DIM));
        let mut add: Option<String> = None;
        let used: HashSet<String> = self.project.patches.get(self.current).map(|p| p.nodes.iter().map(|n| n.kind.clone()).collect()).unwrap_or_default();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let found = canvas::find_boxes(&self.lib, &self.search, None);
            let mut cats = self.lib.categories();
            cats.sort_by_key(|c| style::GROUP_ORDER.iter().position(|g| g == c).unwrap_or(99));
            for cat in cats {
                let in_cat: Vec<_> = found.iter().filter(|d| d.category == cat).collect();
                if in_cat.is_empty() {
                    continue;
                }
                let col = style::group_colour(&cat);
                let open = !self.search.is_empty() || matches!(cat.as_str(), "Events" | "Maths" | "Scene");
                egui::CollapsingHeader::new(RichText::new(format!("●  {cat}  ({})", in_cat.len())).color(col).strong()).id_salt(&cat).default_open(open).open(if self.search.is_empty() { None } else { Some(true) }).show(ui, |ui| {
                    for d in in_cat {
                        let id = egui::Id::new(("lib", &d.id));
                        let text = RichText::new(format!("{}  {}", style::role_glyph(&d.role), d.name)).color(if used.contains(&d.id) { Color32::WHITE } else { style::TEXT });
                        let r = ui.dnd_drag_source(id, BoxDrag(d.id.clone()), |ui| {
                            ui.add(egui::Label::new(text).sense(egui::Sense::click()).selectable(false));
                        });
                        let r = r.response.on_hover_text(format!("{}\n\n{} · {}", d.help, d.category, style::role_word(&d.role)));
                        if r.double_clicked() {
                            add = Some(d.id.clone());
                        }
                    }
                });
            }
        });
        if let Some(k) = add {
            self.add_box_middle(&k);
        }
    }

    fn add_box_middle(&mut self, kind: &str) {
        let now = self.runner.time;
        if let Some(p) = self.project.patches.get_mut(self.current) {
            let before = p.clone();
            let at = [(-self.canvas.offset.x + 400.0) / self.canvas.zoom, (-self.canvas.offset.y + 250.0) / self.canvas.zoom];
            let id = p.add(&self.lib, kind, at);
            self.canvas.selected = Some(id);
            self.changed(before, now, false);
        }
    }

    fn things(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Things on the stage. Each can have a patch: its logic.").small().color(style::DIM));
        let mut open_patch = None;
        let mut new_patch = None;
        egui::ScrollArea::vertical().max_height(ui.available_height() - 70.0).show(ui, |ui| {
            for t in &self.project.stage.things {
                ui.horizontal(|ui| {
                    let has = self.project.patches.iter().position(|p| p.owner == t.id);
                    let col = Color32::from_rgb((t.colour[0] * 255.0) as u8, (t.colour[1] * 255.0) as u8, (t.colour[2] * 255.0) as u8);
                    ui.label(RichText::new("■").color(col));
                    match has {
                        Some(i) => {
                            if ui.selectable_label(i == self.current, RichText::new(&t.name).strong()).clicked() {
                                open_patch = Some(i);
                            }
                        }
                        None => {
                            ui.label(&t.name);
                            if ui.small_button("＋ logic").clicked() {
                                new_patch = Some(t.id);
                            }
                        }
                    }
                    if t.player {
                        ui.label(RichText::new("player").small().color(style::DIM));
                    }
                });
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.new_thing).hint_text("new thing's name").desired_width(130.0));
            if ui.button("＋ Thing").clicked() && !self.new_thing.trim().is_empty() {
                let id = self.project.stage.next_id().max(self.runner.stage.next_id());
                let n = self.project.stage.things.len() as f32;
                let t = gabe_patch::Thing::new(id, self.new_thing.trim(), [n * 1.5 - 3.0, 0.5, 3.0]);
                self.project.stage.things.push(t.clone());
                self.runner.start_stage.things.push(t.clone());
                self.runner.stage.things.push(t);
                self.new_thing.clear();
            }
        });
        if let Some(i) = open_patch {
            self.current = i;
            self.canvas = CanvasState::default();
            self.refresh_code();
        }
        if let Some(owner) = new_patch {
            let name = self.project.stage.name_of(owner).unwrap_or_default();
            let mut p = Patch { name, owner, ..Default::default() };
            p.add(&self.lib, "on_start", [0.0, 0.0]);
            p.add(&self.lib, "every_frame", [0.0, 160.0]);
            self.project.patches.push(p);
            self.current = self.project.patches.len() - 1;
            self.canvas = CanvasState::default();
            self.reload(self.current);
            self.refresh_code();
        }
    }

    fn right(&mut self, ui: &mut egui::Ui, now: f64) {
        let stage = self.project.stage.clone();
        let mut inspected: Option<Patch> = None;
        if let (Some(sel), Some(p)) = (self.canvas.selected, self.project.patches.get_mut(self.current)) {
            if p.node(sel).is_some() {
                let lib = &self.lib;
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let before = p.clone();
                    if inspector::inspector(ui, p, sel, lib, &stage) {
                        inspected = Some(before);
                    }
                });
                ui.add_space(6.0);
            }
        }
        if let Some(before) = inspected {
            self.changed(before, now, false);
        }
        // "Save this box as…": a box of one's own, in boxes/mine.
        if let Some(sel) = self.canvas.selected.filter(|s| self.project.patches.get(self.current).is_some_and(|p| p.node(*s).is_some() || p.group(*s).is_some())) {
            let stage = self.project.stage.clone();
            let names = |id: u64| stage.name_of(id);
            let out = gabe_patch_ui::save_box::save_box_ui(ui, &mut self.save_box, &self.project.patches[self.current], sel, &self.lib, &names);
            if let Some(d) = out.made {
                let dir = self.lib_dir().join("mine");
                let path = dir.join(format!("{}.luau", d.id));
                match std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, gabe_patch::boxes::write_box(&d))) {
                    Ok(()) => {
                        self.message = format!("Saved: {} is under My boxes ({})", d.name, path.display());
                        self.lib.put(d);
                    }
                    Err(e) => self.message = format!("Not saved: {e}"),
                }
            }
            if let Some(e) = out.error {
                self.message = format!("Not saved: {e}");
            }
            ui.add_space(6.0);
        }
        ui.horizontal(|ui| {
            ui.label(RichText::new("{ }  Code (Luau)").strong());
            let (txt, col) = match &self.code_state {
                CodeState::Synced => ("✓ boxes and code match".to_string(), style::RAN),
                CodeState::Notes(n) => (format!("● {}", n.first().cloned().unwrap_or_default()), Color32::from_rgb(242, 193, 78)),
                CodeState::Error(e) => (format!("✗ {e}"), style::ERROR),
            };
            ui.label(RichText::new(txt).small().color(col)).on_hover_text("Change the code and the boxes follow; change the boxes and the code follows. Code that is no box becomes a Luau code box.");
        });
        let out = code_view::code_panel(ui, &mut self.code, "code", &mut self.code_search, self.canvas.selected);
        if let Some(id) = out.pick {
            self.canvas.reveal = Some(id);
        }
        let resp = out.response;
        if resp.changed() {
            let names = |id: u64| stage.name_of(id);
            if let Some(p) = self.project.patches.get(self.current).cloned() {
                match luau_in::read(&self.code, &self.lib, &names, Some(&p)) {
                    Ok(r) => {
                        let mut np = r.patch;
                        np.owner = p.owner;
                        if np.name.is_empty() {
                            np.name = p.name.clone();
                        }
                        self.code_state = if r.notes.is_empty() { CodeState::Synced } else { CodeState::Notes(r.notes) };
                        if np != p {
                            self.project.patches[self.current] = np;
                            if self.canvas.selected.is_some_and(|s| self.project.patches[self.current].node(s).is_none()) {
                                self.canvas.selected = None;
                            }
                            self.changed(p, now, true);
                        }
                    }
                    Err(e) => self.code_state = CodeState::Error(e),
                }
            }
        }
        // Leaving the code: it is written out again in the boxes' own form.
        if self.code_focus && !resp.has_focus() && matches!(self.code_state, CodeState::Synced | CodeState::Notes(_)) {
            self.refresh_code();
        }
        self.code_focus = resp.has_focus();
    }

    fn bottom(&mut self, ui: &mut egui::Ui) {
        ui.columns(2, |cols| {
            let texts: Vec<(String, String)> = self.runner.texts.iter().map(|t| (t.text.clone(), t.place.clone())).collect();
            let owner = self.project.patches.get(self.current).map(|p| p.owner);
            let with: Vec<u64> = self.project.patches.iter().map(|p| p.owner).collect();
            cols[0].label(RichText::new("🎮  Stage").strong());
            let (clicked, mouse) = stage_view::stage_view_mouse(&mut cols[0], &self.runner.stage, &texts, owner, &with);
            self.mouse = mouse;
            if let Some(id) = clicked {
                if let Some(i) = self.project.patches.iter().position(|p| p.owner == id) {
                    self.current = i;
                    self.canvas = CanvasState::default();
                    self.refresh_code();
                }
            }
            let ui = &mut cols[1];
            ui.horizontal(|ui| {
                ui.label(RichText::new("🖹  Console").strong());
                if ui.small_button("clear").clicked() {
                    self.runner.console.clear();
                }
                if !self.runner.vars.is_empty() {
                    let v: Vec<String> = self.runner.vars.iter().map(|(k, v)| format!("{k} = {v}")).collect();
                    ui.label(RichText::new(v.join("  ")).monospace().color(style::ACCENT));
                }
            });
            egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
                for (owner, e) in &self.runner.errors {
                    ui.colored_label(style::ERROR, format!("⚠ {}: {e}", self.project.stage.name_of(*owner).unwrap_or_default()));
                }
                for l in self.runner.console.iter().rev().take(200).collect::<Vec<_>>().into_iter().rev() {
                    ui.label(RichText::new(l).monospace().size(12.0));
                }
            });
        });
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Keyboard shortcuts.
        let (undo, redo, save) = ctx.input(|i| {
            let cmd = i.modifiers.command;
            (cmd && !i.modifiers.shift && i.key_pressed(Key::Z), cmd && i.modifiers.shift && i.key_pressed(Key::Z), cmd && i.key_pressed(Key::S))
        });
        if !ctx.wants_keyboard_input() {
            if undo {
                self.undo_redo(true);
            }
            if redo {
                self.undo_redo(false);
            }
        }
        if save {
            self.save();
        }
        // Run the game: a fixed step for screenshots, real time otherwise.
        let dt = if self.plan.screenshot.is_some() { 1.0 / 60.0 } else { ctx.input(|i| i.stable_dt as f64).min(0.1) };
        if self.running {
            let mut keys = self.keys(ctx);
            // The mouse over the stage and a gamepad, as in Gabe Engine:
            // their buttons are keys (MouseLeft, PadA...).
            let pad = if self.plan.keys.is_empty() && self.plan.screenshot.is_none() { self.pads.poll() } else { Default::default() };
            keys.extend(self.mouse.buttons.iter().chain(pad.held.iter()).map(|n| n.to_string()));
            self.runner.set_input(gabe_patch_run::GameInput {
                mouse: self.mouse.at.unwrap_or([0.5, 0.5]),
                mouse_over: self.mouse.at.is_some(),
                mouse_thing: self.mouse.thing,
                pad: pad.axes,
            });
            self.runner.step(dt, &keys);
        }
        self.frame += 1;
        let now = self.runner.time;

        egui::TopBottomPanel::top("top").frame(egui::Frame::side_top_panel(&ctx.style()).inner_margin(egui::Margin::symmetric(10.0, 6.0))).show(ctx, |ui| self.top_bar(ui));
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&self.message).small().color(style::DIM));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{} boxes in the library · Luau", self.lib.boxes.len())).small().color(style::DIM));
                });
            });
        });
        egui::TopBottomPanel::bottom("stage").resizable(true).default_height(250.0).min_height(120.0).show(ctx, |ui| self.bottom(ui));
        egui::SidePanel::left("library").resizable(true).default_width(240.0).show(ctx, |ui| self.library(ui));
        if !self.plan.hide_code {
            egui::SidePanel::right("right").resizable(true).default_width(470.0).show(ctx, |ui| self.right(ui, now));
        }
        egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
            let live = self.live();
            let stage = self.project.stage.clone();
            let names = |id: u64| stage.name_of(id);
            let rect = ui.max_rect();
            if let Some(p) = self.project.patches.get_mut(self.current) {
                let out = canvas::canvas(ui, &mut self.canvas, p, &self.lib, &names, &live);
                if let Some(m) = out.message {
                    self.message = m;
                }
                if out.changed {
                    let before = out.undo.unwrap_or_else(|| p.clone());
                    self.changed(before, now, false);
                }
                // The patch's name over the canvas, and its error if any.
                let painter = ui.painter_at(rect);
                let p = &self.project.patches[self.current];
                let owner = stage.name_of(p.owner).unwrap_or_default();
                painter.text(rect.left_top() + egui::vec2(14.0, 12.0), egui::Align2::LEFT_TOP, format!("{}  ·  runs as {owner}", if p.name.is_empty() { "patch" } else { &p.name }), egui::FontId::proportional(14.0), style::DIM);
                if let Some(e) = &live.error {
                    let r = egui::Rect::from_min_size(rect.left_top() + egui::vec2(12.0, 34.0), egui::vec2(rect.width() - 24.0, 26.0));
                    painter.rect_filled(r, 6.0, Color32::from_rgb(70, 28, 30));
                    painter.text(r.left_center() + egui::vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, format!("⚠ {}", e.lines().next().unwrap_or("")), egui::FontId::proportional(12.5), Color32::from_rgb(255, 190, 190));
                }
            } else {
                ui.centered_and_justified(|ui| {
                    ui.label(RichText::new("No patch yet: open an example (📁), or pick a thing in Stage and press ＋ logic.").color(style::DIM));
                });
            }
        });

        if self.show_import {
            let mut open = true;
            egui::Window::new("Import a Gabe Engine scene").open(&mut open).collapsible(false).show(ctx, |ui| {
                ui.label("Path of a .gabe file (its things become the stage, its Logic becomes patches):");
                ui.add(egui::TextEdit::singleline(&mut self.import_path).desired_width(420.0).hint_text("/path/to/scene.gabe"));
                if ui.button("Import").clicked() {
                    match std::fs::read_to_string(self.import_path.trim()).map_err(|e| e.to_string()).and_then(|t| gabe_patch::engine::import_scene(&t)) {
                        Ok((stage, mut patches)) => {
                            for p in &mut patches {
                                canvas::untangle(p, &self.lib);
                            }
                            let name = Path::new(self.import_path.trim()).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "scene".into());
                            self.project = Project { dir: self.root.join("imported").join(&name), stage: Stage { name: name.clone(), ..stage }, patches, notes: vec![] };
                            self.open_project_state();
                            self.message = format!("Imported {name}: {} patches. Save keeps it in examples/imported/{name}.", self.project.patches.len());
                            self.show_import = false;
                        }
                        Err(e) => self.message = format!("Could not import: {e}"),
                    }
                }
            });
            if !open {
                self.show_import = false;
            }
        }

        // Screenshots for the guide.
        if let Some(path) = self.plan.screenshot.clone() {
            if self.frame >= self.plan.frames && !self.shot_sent {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
                self.shot_sent = true;
            }
            let shot = ctx.input(|i| {
                i.raw.events.iter().find_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });
            if let Some(img) = shot {
                let mut raw = Vec::with_capacity(img.pixels.len() * 4);
                for p in &img.pixels {
                    raw.extend_from_slice(&p.to_array());
                }
                if let Some(buf) = image::RgbaImage::from_raw(img.size[0] as u32, img.size[1] as u32, raw) {
                    match buf.save(&path) {
                        Ok(()) => eprintln!("screenshot: {} ({}x{})", path.display(), img.size[0], img.size[1]),
                        Err(e) => eprintln!("screenshot failed: {e}"),
                    }
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        ctx.request_repaint();
    }
}
