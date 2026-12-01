//! The canvas: boxes and wires, always live.
//!
//! - Drag the background (or with the middle button) to look around;
//!   scroll to zoom where the pointer is.
//! - Drag a box by its body. Click to pick it (the inspector shows it).
//! - Drag from a port's dot to another to wire them. While a wire is in
//!   hand, the ports it fits light up and the rest fade. Let it go on empty
//!   canvas to pick a box that fits it, already wired.
//! - Drag a wired input's dot to take its wire off (and put it elsewhere).
//! - Double-click the canvas (or Space, or right-click → Add a box) for the
//!   box finder. Right-click a box to rename it, give it an icon or a note,
//!   copy it or delete it. Delete / Backspace deletes the picked box;
//!   Ctrl/⌘+D makes a copy.
//! - Values show on their wires as they flow; a box glows green as it
//!   runs; a white dot runs along an event wire when it fires.

use egui::{pos2, vec2, Align2, Color32, FontId, Id, Key, PointerButton, Pos2, Rect, Rounding, Sense, Shape, Stroke, Ui, Vec2};
use gabe_patch::{BoxDef, Library, Node, Patch, PortDef, Role, Type};

use crate::{style, Live};

const W: f32 = 200.0;
const HEAD: f32 = 30.0;
const ROW: f32 = 22.0;
const ICON: f32 = 46.0;
const PAD: f32 = 8.0;
// 3.5 (was 5.0; Gabriel, 2026-11-30: "a little smaller, more aesthetic"); the grab area is unchanged.
const DOT: f32 = 3.5;
const INSET: f32 = 9.0;
/// How near the pointer must be to a dot to grab it.
const GRAB: f32 = 13.0;

/// Icons offered for a box (any text can be typed instead).
pub const ICONS: [&str; 24] = ["🚪", "💡", "⭐", "🪙", "🔑", "❤", "⚠", "🔁", "⏱", "👁", "🏃", "💬", "🎯", "🔥", "❄", "✓", "✗", "🎵", "🔊", "📦", "🧱", "⚙", "🌊", "🎲"];

#[derive(Clone, Debug, Default)]
enum Drag {
    #[default]
    None,
    Pan,
    Node { id: u64, grab: Vec2 },
    Wire { node: u64, port: String, out: bool, ty: Type },
}

/// A box from the library being dragged onto the canvas (its id).
#[derive(Clone, Debug)]
pub struct BoxDrag(pub String);

/// The box finder (double-click, Space, or a wire let go on empty canvas).
#[derive(Clone, Debug)]
pub struct Finder {
    pub at_screen: Pos2,
    pub at_world: [f32; 2],
    pub search: String,
    /// A wire in hand: (box, port, from an output?, type).
    pub wire: Option<(u64, String, bool, Type)>,
    pub chosen: usize,
}

/// Editing a box's title, icon or note in a small window.
#[derive(Clone, Debug, PartialEq)]
pub enum EditWhat {
    Title,
    Icon,
    Note,
}

pub struct CanvasState {
    pub offset: Vec2,
    pub zoom: f32,
    pub selected: Option<u64>,
    drag: Drag,
    drag_before: Option<Patch>,
    pub finder: Option<Finder>,
    pub edit: Option<(u64, EditWhat, String)>,
    menu_world: [f32; 2],
    /// Fit the whole patch in view (on the next frames: the panels around
    /// the canvas take a few frames to find their size).
    pub fit: bool,
    fit_frames: u8,
}

impl Default for CanvasState {
    fn default() -> Self {
        CanvasState { offset: vec2(60.0, 60.0), zoom: 1.0, selected: None, drag: Drag::None, drag_before: None, finder: None, edit: None, menu_world: [0.0, 0.0], fit: true, fit_frames: 0 }
    }
}

/// What the canvas did this frame.
#[derive(Default)]
pub struct Out {
    /// The patch changed (boxes, wires, values or places).
    pub changed: bool,
    /// The patch as it was before the change, for Undo.
    pub undo: Option<Patch>,
    /// A plain message for the status line (a wire that does not fit...).
    pub message: Option<String>,
}

struct Geo {
    rect: Rect,
    ins: Vec<(Pos2, PortDef)>,
    outs: Vec<(Pos2, PortDef)>,
    icon: Option<Rect>,
}

fn geo(n: &Node, d: &BoxDef, origin: Pos2, z: f32) -> Geo {
    let x0 = origin + vec2(n.pos[0], n.pos[1]) * z;
    let rows = d.inputs.len().max(d.outputs.len()) as f32;
    let icon_h = if n.icon.as_deref().is_some_and(|s| !s.trim().is_empty()) { ICON } else { 0.0 };
    let h = HEAD + icon_h + rows * ROW + PAD;
    let rect = Rect::from_min_size(x0, vec2(W, h) * z);
    let row_y = |i: usize| x0.y + (HEAD + icon_h + (i as f32 + 0.5) * ROW) * z;
    let ins = d.inputs.iter().enumerate().map(|(i, p)| (pos2(x0.x + INSET * z, row_y(i)), p.clone())).collect();
    let outs = d.outputs.iter().enumerate().map(|(i, p)| (pos2(rect.max.x - INSET * z, row_y(i)), p.clone())).collect();
    let icon = (icon_h > 0.0).then(|| Rect::from_min_size(x0 + vec2(0.0, HEAD) * z, vec2(W, ICON) * z));
    Geo { rect, ins, outs, icon }
}

/// What a typed value looks like in its chip: things by name.
pub fn value_text(p: &PortDef, v: &str, names: &dyn Fn(u64) -> Option<String>) -> String {
    match p.ty {
        Type::Thing => match v.trim() {
            "" => "pick…".into(),
            "self" | "this" => "this thing".into(),
            t => t.strip_prefix('#').and_then(|n| n.parse().ok()).and_then(names).unwrap_or_else(|| t.to_string()),
        },
        Type::Text => {
            let one = v.lines().next().unwrap_or("");
            if v.lines().count() > 1 { format!("{one}…") } else { one.to_string() }
        }
        _ => v.to_string(),
    }
}

fn short(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(n.saturating_sub(1)).collect::<String>())
    }
}

fn bezier(a: Pos2, b: Pos2, z: f32) -> [Pos2; 4] {
    let dx = ((b.x - a.x).abs() * 0.5).max(50.0 * z);
    [a, a + vec2(dx, 0.0), b - vec2(dx, 0.0), b]
}

fn bez_at(p: &[Pos2; 4], t: f32) -> Pos2 {
    let u = 1.0 - t;
    let k = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    pos2(p.iter().zip(k).map(|(q, k)| q.x * k).sum(), p.iter().zip(k).map(|(q, k)| q.y * k).sum())
}

enum Act {
    Connect(u64, String, u64, String),
    /// Take a wire off an input (from that box only, for event inputs that
    /// take many).
    Unwire(u64, String, Option<u64>),
    Remove(u64),
    Duplicate(u64),
    Add { kind: String, at: [f32; 2], wire: Option<(u64, String, bool, Type)> },
    ClearWires(u64),
}

/// Draw and run the canvas for one patch.
pub fn canvas(ui: &mut Ui, st: &mut CanvasState, p: &mut Patch, lib: &Library, names: &dyn Fn(u64) -> Option<String>, live: &Live) -> Out {
    let mut out = Out::default();
    let (rect, resp) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    let ptr = ui.input(|i| i.pointer.hover_pos());
    let hovered_canvas = ptr.is_some_and(|q| rect.contains(q));

    // Fit everything in view (on opening a patch).
    if st.fit {
        st.fit = false;
        st.fit_frames = 4;
    }
    if st.fit_frames > 0 && !p.nodes.is_empty() {
        st.fit_frames -= 1;
        let mut bb = Rect::NOTHING;
        for n in &p.nodes {
            if let Some(d) = lib.get(&n.kind) {
                bb = bb.union(geo(n, d, Pos2::ZERO, 1.0).rect);
            }
        }
        let margin = 50.0;
        let z = ((rect.width() - margin * 2.0) / bb.width().max(1.0)).min((rect.height() - margin * 2.0) / bb.height().max(1.0)).clamp(0.35, 1.25);
        st.zoom = z;
        st.offset = (rect.size() - bb.size() * z) * 0.5 - bb.min.to_vec2() * z;
    }

    // Zoom about the pointer.
    if hovered_canvas {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y + (i.zoom_delta() - 1.0) * 200.0);
        if scroll != 0.0 {
            let old = st.zoom;
            st.zoom = (st.zoom * (1.0 + scroll * 0.0015)).clamp(0.25, 2.5);
            if let Some(q) = ptr {
                let before = (q - rect.min - st.offset) / old;
                st.offset = q - rect.min - before * st.zoom;
            }
        }
    }
    let z = st.zoom;
    let origin = rect.min + st.offset;
    let to_world = |q: Pos2| -> [f32; 2] {
        let v = (q - origin) / z;
        [v.x, v.y]
    };

    // Background: a quiet dot grid.
    painter.rect_filled(rect, Rounding::ZERO, style::CANVAS);
    let step = 24.0 * z;
    if step > 6.0 {
        let mut shapes = Vec::new();
        let x0 = rect.min.x + (st.offset.x % step);
        let y0 = rect.min.y + (st.offset.y % step);
        let mut y = y0;
        while y < rect.max.y {
            let mut x = x0;
            while x < rect.max.x {
                shapes.push(Shape::circle_filled(pos2(x, y), 1.0, style::GRID));
                x += step;
            }
            y += step;
        }
        painter.extend(shapes);
    }

    // Boxes in drawing order: the picked one last (on top).
    let mut order: Vec<usize> = (0..p.nodes.len()).collect();
    if let Some(s) = st.selected {
        order.sort_by_key(|&i| p.nodes[i].id == s);
    }
    let geos: Vec<(usize, u64, Geo)> = order.iter().filter_map(|&i| lib.get(&p.nodes[i].kind).map(|d| (i, p.nodes[i].id, geo(&p.nodes[i], d, origin, z)))).collect();
    let geo_of = |id: u64| geos.iter().find(|(_, nid, _)| *nid == id).map(|(_, _, g)| g);

    // What is under the pointer: a port first, then a box.
    let port_at = |q: Pos2| -> Option<(u64, String, bool, Type, Pos2)> {
        let mut best: Option<(f32, (u64, String, bool, Type, Pos2))> = None;
        for (_, id, g) in &geos {
            let id = *id;
            for (out_side, ports) in [(false, &g.ins), (true, &g.outs)] {
                for (c, port) in ports.iter() {
                    let d = c.distance(q);
                    if d < GRAB * z.max(0.7) && best.as_ref().is_none_or(|b| d < b.0) {
                        best = Some((d, (id, port.id.clone(), out_side, port.ty, *c)));
                    }
                }
            }
        }
        best.map(|b| b.1)
    };
    let node_at = |q: Pos2| -> Option<u64> { geos.iter().rev().find(|(_, _, g)| g.rect.contains(q)).map(|(_, id, _)| *id) };

    let mut acts: Vec<Act> = Vec::new();

    // A box dragged in from the library lands where it is let go.
    if let Some(b) = resp.dnd_release_payload::<BoxDrag>() {
        if let Some(q) = ptr {
            let w = to_world(q);
            acts.push(Act::Add { kind: b.0.clone(), at: [w[0] - 20.0, w[1] - 12.0], wire: None });
        }
    }

    // Dragging.
    if resp.drag_started_by(PointerButton::Primary) {
        let press = ui.input(|i| i.pointer.press_origin()).unwrap_or_default();
        if let Some((id, port, is_out, ty, _)) = port_at(press) {
            if !is_out {
                // Picking up the end of a wire already there (the latest one
                // into an event input), else starting a wire from the input.
                if let Some(w) = p.wires.iter().rev().find(|w| w.to == id && w.input == port).cloned() {
                    acts.push(Act::Unwire(id, port.clone(), Some(w.from)));
                    let fty = lib.get(&p.node(w.from).map(|n| n.kind.clone()).unwrap_or_default()).and_then(|d| d.output(&w.output)).map(|o| o.ty).unwrap_or(ty);
                    st.drag = Drag::Wire { node: w.from, port: w.output, out: true, ty: fty };
                } else {
                    st.drag = Drag::Wire { node: id, port, out: false, ty };
                }
            } else {
                st.drag = Drag::Wire { node: id, port, out: is_out, ty };
            }
        } else if let Some(id) = node_at(press) {
            let n = p.node(id).unwrap();
            st.drag_before = Some(p.clone());
            st.drag = Drag::Node { id, grab: (press - origin) / z - vec2(n.pos[0], n.pos[1]) };
            st.selected = Some(id);
        } else {
            st.drag = Drag::Pan;
        }
    }
    if resp.drag_started_by(PointerButton::Middle) {
        st.drag = Drag::Pan;
    }
    if resp.dragged() {
        match st.drag.clone() {
            Drag::Pan => st.offset += resp.drag_delta(),
            Drag::Node { id, grab } => {
                if let (Some(q), Some(n)) = (ptr, p.node_mut(id)) {
                    let w = (q - origin) / z - grab;
                    // Snap to the grid when Shift is held up.
                    let snap = !ui.input(|i| i.modifiers.alt);
                    let s = |v: f32| if snap { (v / 12.0).round() * 12.0 } else { v };
                    n.pos = [s(w.x), s(w.y)];
                }
            }
            _ => {}
        }
    }
    let wire_in_hand = match &st.drag {
        Drag::Wire { node, port, out, ty } => Some((*node, port.clone(), *out, *ty)),
        _ => None,
    };
    if resp.drag_stopped() {
        match std::mem::take(&mut st.drag) {
            Drag::Node { .. } => {
                if let Some(b) = st.drag_before.take() {
                    if b != *p {
                        out.changed = true;
                        out.undo = Some(b);
                    }
                }
            }
            Drag::Wire { node, port, out: from_out, ty } => {
                let target = ptr.and_then(port_at);
                match target {
                    Some((id2, port2, out2, _, _)) if out2 != from_out => {
                        if from_out {
                            acts.push(Act::Connect(node, port, id2, port2));
                        } else {
                            acts.push(Act::Connect(id2, port2, node, port));
                        }
                    }
                    Some(_) => {}
                    None => {
                        if let Some(q) = ptr.filter(|q| rect.contains(*q)) {
                            st.finder = Some(Finder { at_screen: q, at_world: to_world(q), search: String::new(), wire: Some((node, port, from_out, ty)), chosen: 0 });
                        }
                    }
                }
            }
            _ => {}
        }
    }

    // Clicks.
    if resp.clicked() {
        st.selected = ptr.and_then(node_at);
        st.finder = None;
    }
    if resp.double_clicked() {
        if let Some(q) = ptr {
            if let Some(id) = node_at(q) {
                st.edit = Some((id, EditWhat::Title, p.node(id).and_then(|n| n.title.clone()).unwrap_or_default()));
            } else {
                st.finder = Some(Finder { at_screen: q, at_world: to_world(q), search: String::new(), wire: None, chosen: 0 });
            }
        }
    }
    if resp.secondary_clicked() {
        if let Some(q) = ptr {
            st.menu_world = to_world(q);
            st.selected = node_at(q);
        }
    }
    let menu_node = st.selected;
    let menu_world = st.menu_world;
    resp.context_menu(|ui| {
        ui.set_min_width(190.0);
        match menu_node.and_then(|id| p.node(id).map(|n| (id, n.clone()))) {
            Some((id, n)) => {
                let def_name = lib.get(&n.kind).map(|d| d.name.clone()).unwrap_or_default();
                ui.label(egui::RichText::new(n.shown_name(&def_name)).strong());
                ui.separator();
                if ui.button("✎  Rename…").clicked() {
                    st.edit = Some((id, EditWhat::Title, n.title.clone().unwrap_or_default()));
                    ui.close_menu();
                }
                ui.menu_button("☺  Icon or text in the middle", |ui| {
                    egui::Grid::new("icons").show(ui, |ui| {
                        for (k, ic) in ICONS.iter().enumerate() {
                            if ui.button(egui::RichText::new(*ic).size(18.0)).clicked() {
                                if let Some(m) = p.node_mut(id) {
                                    m.icon = Some(ic.to_string());
                                }
                                out.changed = true;
                                ui.close_menu();
                            }
                            if k % 6 == 5 {
                                ui.end_row();
                            }
                        }
                    });
                    if ui.button("Type a word or symbol…").clicked() {
                        st.edit = Some((id, EditWhat::Icon, n.icon.clone().unwrap_or_default()));
                        ui.close_menu();
                    }
                    if n.icon.is_some() && ui.button("No icon").clicked() {
                        if let Some(m) = p.node_mut(id) {
                            m.icon = None;
                        }
                        out.changed = true;
                        ui.close_menu();
                    }
                });
                if ui.button("🗒  Note…").clicked() {
                    st.edit = Some((id, EditWhat::Note, n.note.clone().unwrap_or_default()));
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("⧉  Copy (Ctrl+D)").clicked() {
                    acts.push(Act::Duplicate(id));
                    ui.close_menu();
                }
                if ui.button("✂  Take its wires off").clicked() {
                    acts.push(Act::ClearWires(id));
                    ui.close_menu();
                }
                if ui.button("🗑  Delete").clicked() {
                    acts.push(Act::Remove(id));
                    ui.close_menu();
                }
            }
            None => {
                if ui.button("＋  Add a box…").clicked() {
                    st.finder = Some(Finder { at_screen: ui.min_rect().min, at_world: menu_world, search: String::new(), wire: None, chosen: 0 });
                    ui.close_menu();
                }
                if ui.button("⤢  Show everything").clicked() {
                    st.fit = true;
                    ui.close_menu();
                }
            }
        }
    });

    // Keys (not while typing in a text box).
    let typing = ui.ctx().wants_keyboard_input();
    if hovered_canvas && !typing && st.finder.is_none() && st.edit.is_none() {
        let (del, dup, space, fit) = ui.input(|i| (i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace), i.modifiers.command && i.key_pressed(Key::D), i.key_pressed(Key::Space), i.key_pressed(Key::F)));
        if let Some(id) = st.selected {
            if del {
                acts.push(Act::Remove(id));
            }
            if dup {
                acts.push(Act::Duplicate(id));
            }
        }
        if space {
            if let Some(q) = ptr {
                st.finder = Some(Finder { at_screen: q, at_world: to_world(q), search: String::new(), wire: None, chosen: 0 });
            }
        }
        if fit {
            st.fit = true;
        }
    }

    // Wires.
    let mut shapes: Vec<Shape> = Vec::new();
    let mut pills: Vec<(Pos2, String, Color32)> = Vec::new();
    for w in &p.wires {
        let (Some(a), Some(b)) = (geo_of(w.from), geo_of(w.to)) else { continue };
        let Some((pa, pdef)) = a.outs.iter().find(|(_, d)| d.id == w.output) else { continue };
        let Some((pb, _)) = b.ins.iter().find(|(_, d)| d.id == w.input) else { continue };
        let col = style::type_colour(pdef.ty);
        let pts = bezier(*pa, *pb, z);
        let hot = live.ran.get(&w.from).is_some_and(|t| live.time - t < 0.4);
        let width = if pdef.ty == Type::Event { 2.6 } else { 2.0 } * z.max(0.6);
        shapes.push(Shape::CubicBezier(egui::epaint::CubicBezierShape::from_points_stroke(pts, false, Color32::TRANSPARENT, Stroke::new(width + 3.0 * z, Color32::from_black_alpha(90)))));
        shapes.push(Shape::CubicBezier(egui::epaint::CubicBezierShape::from_points_stroke(pts, false, Color32::TRANSPARENT, Stroke::new(width, if hot { col } else { col.gamma_multiply(0.75) }))));
        if pdef.ty == Type::Event && hot {
            let t = ((live.time - live.ran[&w.from]) / 0.4).clamp(0.0, 1.0) as f32;
            shapes.push(Shape::circle_filled(bez_at(&pts, t), 4.0 * z.max(0.6), Color32::WHITE));
        }
        if pdef.ty != Type::Event {
            if let Some(v) = live.wires.get(&w.from) {
                pills.push((bez_at(&pts, 0.5), short(v, 18), col));
            }
        }
    }
    if let (Some((node, port, from_out, ty)), Some(q)) = (&wire_in_hand, ptr) {
        if let Some(g) = geo_of(*node) {
            let list = if *from_out { &g.outs } else { &g.ins };
            if let Some((c, _)) = list.iter().find(|(_, d)| d.id == *port) {
                let pts = if *from_out { bezier(*c, q, z) } else { bezier(q, *c, z) };
                shapes.push(Shape::CubicBezier(egui::epaint::CubicBezierShape::from_points_stroke(pts, false, Color32::TRANSPARENT, Stroke::new(2.4 * z.max(0.6), style::type_colour(*ty)))));
            }
        }
    }
    painter.extend(shapes);

    // Boxes.
    let hovered_node = ptr.and_then(node_at);
    for (i, _, g) in &geos {
        let Some(n) = p.nodes.get(*i) else { continue };
        let Some(d) = lib.get(&n.kind) else { continue };
        draw_box(&painter, n, d, g, z, st.selected == Some(n.id), hovered_node == Some(n.id), live, names, p, wire_in_hand.as_ref());
    }

    // Values on the wires, above everything.
    for (at, text, col) in pills {
        let font = FontId::monospace(11.0 * z.clamp(0.8, 1.2));
        let galley = painter.layout_no_wrap(text, font, style::TEXT);
        let r = Rect::from_center_size(at, galley.size() + vec2(12.0, 5.0));
        painter.rect(r, Rounding::same(r.height() / 2.0), Color32::from_rgb(24, 26, 31), Stroke::new(1.2_f32, col));
        painter.galley(r.center() - galley.size() / 2.0, galley, style::TEXT);
    }

    // A tooltip with the box's help, and the original name of a renamed box.
    if let (Some(id), Some(q)) = (hovered_node, ptr) {
        if st.drag.is_none_drag() {
            if let (Some(n), Some(g)) = (p.node(id), geo_of(id)) {
                if let Some(d) = lib.get(&n.kind) {
                    if q.y < g.rect.min.y + HEAD * z {
                        let tip = format!("{}{}\n{}", d.name, if n.title.is_some() { " (renamed)" } else { "" }, d.help);
                        resp.clone().on_hover_text_at_pointer(tip);
                    }
                }
            }
        }
    }

    // The box finder.
    finder(ui, st, p, lib, &mut acts);
    // Title / icon / note editing.
    edit_window(ui, st, p, &mut out);

    // Do what was asked, keeping the patch before it for Undo.
    if !acts.is_empty() {
        let before = p.clone();
        for a in acts {
            match a {
                Act::Connect(f, o, t, i) => {
                    if let Err(e) = p.connect(lib, f, &o, t, &i) {
                        out.message = Some(e);
                    }
                }
                Act::Unwire(t, i, from) => p.wires.retain(|w| !(w.to == t && w.input == i && from.is_none_or(|f| w.from == f))),
                Act::Remove(id) => {
                    p.remove(id);
                    if st.selected == Some(id) {
                        st.selected = None;
                    }
                }
                Act::ClearWires(id) => p.wires.retain(|w| w.from != id && w.to != id),
                Act::Duplicate(id) => {
                    if let Some(n) = p.node(id).cloned() {
                        let nid = p.add(lib, &n.kind, [n.pos[0] + 24.0, n.pos[1] + 24.0]);
                        let m = p.node_mut(nid).unwrap();
                        m.values = n.values;
                        m.title = n.title;
                        m.icon = n.icon;
                        m.note = n.note;
                        st.selected = Some(nid);
                    }
                }
                Act::Add { kind, at, wire } => {
                    let nid = p.add(lib, &kind, at);
                    st.selected = Some(nid);
                    if let (Some((node, port, from_out, ty)), Some(d)) = (wire, lib.get(&kind)) {
                        if from_out {
                            if let Some(inp) = d.inputs.iter().find(|q| ty.fits(q.ty)) {
                                let _ = p.connect(lib, node, &port, nid, &inp.id.clone());
                            }
                        } else if let Some(o) = d.outputs.iter().find(|q| q.ty.fits(ty)) {
                            let _ = p.connect(lib, nid, &o.id.clone(), node, &port);
                        }
                    }
                }
            }
        }
        if *p != before {
            out.changed = true;
            out.undo.get_or_insert(before);
        }
    }
    out
}

trait IsNone {
    fn is_none_drag(&self) -> bool;
}
impl IsNone for Drag {
    fn is_none_drag(&self) -> bool {
        matches!(self, Drag::None)
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_box(painter: &egui::Painter, n: &Node, d: &BoxDef, g: &Geo, z: f32, picked: bool, hovered: bool, live: &Live, names: &dyn Fn(u64) -> Option<String>, p: &Patch, wire: Option<&(u64, String, bool, Type)>) {
    let r = g.rect;
    let col = style::group_colour(&d.category);
    // Each role has its own outline: events a rounded hat, values a rounded
    // right side, actions plain.
    let big = style::ROUND * 1.9 * z;
    let small = style::ROUND * z;
    let round = match d.role {
        Role::Event { .. } => Rounding { nw: big, ne: big, sw: small, se: small },
        Role::Value => Rounding { nw: small, ne: big, sw: small, se: big },
        Role::Action => Rounding::same(small),
    };
    // Shadow, body.
    painter.rect_filled(r.translate(vec2(0.0, 4.0 * z)).expand(2.0 * z), round, Color32::from_black_alpha(70));
    painter.rect_filled(r, round, style::BOX);
    // Header in the group's colour.
    let head = Rect::from_min_size(r.min, vec2(r.width(), HEAD * z));
    let head_round = Rounding { nw: round.nw, ne: round.ne, sw: 0.0, se: 0.0 };
    painter.rect_filled(head, head_round, blend(col, style::BOX, 0.30));
    painter.line_segment([pos2(head.min.x + small * 0.5, head.max.y), pos2(head.max.x - small * 0.5, head.max.y)], Stroke::new(2.0 * z, col));
    let fs = 13.0 * z;
    painter.text(head.left_center() + vec2(10.0 * z, 0.0), Align2::LEFT_CENTER, style::role_glyph(&d.role), FontId::proportional(fs * 0.95), col);
    let title = n.shown_name(&d.name);
    let mark = if n.title.is_some() { " ✎" } else { "" };
    painter.text(head.left_center() + vec2(28.0 * z, 0.0), Align2::LEFT_CENTER, format!("{}{mark}", short(title, 22)), FontId::proportional(fs), style::TEXT);
    // Icon or text in the middle.
    if let (Some(ir), Some(icon)) = (g.icon, n.icon.as_deref()) {
        painter.rect_filled(ir.shrink2(vec2(8.0 * z, 5.0 * z)), Rounding::same(6.0 * z), Color32::from_black_alpha(40));
        let size = if icon.chars().count() <= 2 { 28.0 } else { 17.0 };
        painter.text(ir.center(), Align2::CENTER_CENTER, short(icon, 16), FontId::proportional(size * z), style::TEXT);
    }
    // Ports, labels, typed values.
    let small_font = FontId::proportional(11.5 * z);
    let mut shapes = Vec::new();
    for (c, port) in &g.ins {
        let wired = p.wire_into(n.id, &port.id).is_some() || (port.ty == Type::Event && p.wires.iter().any(|w| w.to == n.id && w.input == port.id));
        let dim = wire.is_some_and(|(_, _, out, ty)| !*out || !ty.fits(port.ty));
        style::port_dot(&mut shapes, *c, port.ty, DOT * z, wired, dim);
        if !port.label.is_empty() {
            painter.text(*c + vec2(10.0 * z, 0.0), Align2::LEFT_CENTER, short(&port.label, 14), small_font.clone(), style::DIM);
        }
        if port.ty != Type::Event && !wired {
            let v = n.values.get(&port.id).cloned().unwrap_or_else(|| port.value.clone());
            let text = short(&value_text(port, &v, names), 13);
            let galley = painter.layout_no_wrap(text, FontId::monospace(11.0 * z), style::TEXT);
            let w = galley.size().x + 10.0 * z;
            let chip = Rect::from_min_size(pos2(r.center().x - 4.0 * z, c.y - 8.0 * z), vec2(w.min(r.width() * 0.5 - 6.0 * z), 16.0 * z));
            painter.rect(chip, Rounding::same(4.0 * z), Color32::from_rgb(28, 30, 36), Stroke::new(1.0_f32, style::type_colour(port.ty).gamma_multiply(0.45)));
            painter.with_clip_rect(chip).galley(chip.min + vec2(5.0 * z, (chip.height() - galley.size().y) / 2.0), galley, style::TEXT);
        }
    }
    for (c, port) in &g.outs {
        let wired = p.wires.iter().any(|w| w.from == n.id && w.output == port.id);
        let dim = wire.is_some_and(|(_, _, out, ty)| *out || !port.ty.fits(*ty));
        style::port_dot(&mut shapes, *c, port.ty, DOT * z, wired, dim);
        // A value box's one output needs no label (the box's name says it).
        if !port.label.is_empty() && (port.ty == Type::Event || g.outs.len() > 1) {
            painter.text(*c - vec2(10.0 * z, 0.0), Align2::RIGHT_CENTER, short(&port.label, 14), small_font.clone(), style::DIM);
        }
    }
    painter.extend(shapes);
    // Outline: picked, running, error, hovered.
    let since = live.ran.get(&n.id).map(|t| live.time - t).unwrap_or(9.0);
    let (w, c) = if picked {
        (2.2, style::ACCENT)
    } else if since < 0.35 {
        (2.2, style::RAN.gamma_multiply((1.0 - since / 0.35) as f32 * 0.8 + 0.2))
    } else if hovered {
        (1.4, Color32::from_rgb(95, 100, 115))
    } else {
        (1.0, style::BOX_EDGE)
    };
    painter.rect_stroke(r, round, Stroke::new(w * z.max(0.7), c));
    // A note under the box.
    if let Some(note) = n.note.as_deref().filter(|s| !s.trim().is_empty()) {
        let galley = painter.layout(note.to_string(), FontId::proportional(11.5 * z), Color32::from_rgb(200, 190, 140), r.width() - 8.0 * z);
        let at = pos2(r.min.x + 4.0 * z, r.max.y + 6.0 * z);
        painter.rect_filled(Rect::from_min_size(at - vec2(4.0, 3.0) * z, galley.size() + vec2(8.0, 6.0) * z), Rounding::same(4.0 * z), Color32::from_rgba_unmultiplied(70, 64, 40, 150));
        painter.galley(at, galley, Color32::WHITE);
    }
}

fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 * t + y as f32 * (1.0 - t)) as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// Boxes that match the search (and fit the wire in hand), best first.
pub fn find_boxes<'a>(lib: &'a Library, search: &str, wire: Option<&(u64, String, bool, Type)>) -> Vec<&'a BoxDef> {
    let s = search.trim().to_lowercase();
    let mut v: Vec<(i32, &BoxDef)> = lib
        .boxes
        .iter()
        .filter(|d| match wire {
            Some((_, _, true, ty)) => d.inputs.iter().any(|q| ty.fits(q.ty)),
            Some((_, _, false, ty)) => d.outputs.iter().any(|q| q.ty.fits(*ty)),
            None => true,
        })
        .filter_map(|d| {
            let name = d.name.to_lowercase();
            let score = if s.is_empty() {
                1
            } else if name.starts_with(&s) {
                4
            } else if name.contains(&s) {
                3
            } else if d.category.to_lowercase().contains(&s) {
                2
            } else if d.help.to_lowercase().contains(&s) {
                1
            } else {
                return None;
            };
            Some((score, d))
        })
        .collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.category.cmp(&b.1.category)).then(a.1.name.cmp(&b.1.name)));
    v.into_iter().map(|x| x.1).collect()
}

fn finder(ui: &mut Ui, st: &mut CanvasState, _p: &Patch, lib: &Library, acts: &mut Vec<Act>) {
    let Some(f) = st.finder.as_mut() else { return };
    let mut close = false;
    egui::Area::new(Id::new("box finder")).fixed_pos(f.at_screen).order(egui::Order::Foreground).show(ui.ctx(), |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.set_width(300.0);
            let hint = if f.wire.is_some() { "A box for this wire…" } else { "Find a box (near, sound, wave…)" };
            let te = ui.add(egui::TextEdit::singleline(&mut f.search).hint_text(hint).desired_width(f32::INFINITY));
            te.request_focus();
            let found = find_boxes(lib, &f.search, f.wire.as_ref());
            let (down, up, enter, esc) = ui.input(|i| (i.key_pressed(Key::ArrowDown), i.key_pressed(Key::ArrowUp), i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
            if down {
                f.chosen = (f.chosen + 1).min(found.len().saturating_sub(1));
            }
            if up {
                f.chosen = f.chosen.saturating_sub(1);
            }
            if te.changed() {
                f.chosen = 0;
            }
            egui::ScrollArea::vertical().max_height(340.0).show(ui, |ui| {
                for (k, d) in found.iter().take(60).enumerate() {
                    let col = style::group_colour(&d.category);
                    let text = egui::RichText::new(format!("{}  {}", style::role_glyph(&d.role), d.name)).color(if k == f.chosen { Color32::WHITE } else { style::TEXT });
                    let r = ui.horizontal(|ui| {
                        let (dot, _) = ui.allocate_exact_size(vec2(4.0, 18.0), Sense::hover());
                        ui.painter().rect_filled(dot, Rounding::same(2.0), col);
                        let b = ui.selectable_label(k == f.chosen, text);
                        ui.label(egui::RichText::new(&d.category).small().color(style::DIM));
                        b
                    });
                    let b = r.inner.on_hover_text(&d.help);
                    if k == f.chosen && (down || up) {
                        b.scroll_to_me(None);
                    }
                    if b.clicked() || (enter && k == f.chosen) {
                        acts.push(Act::Add { kind: d.id.clone(), at: f.at_world, wire: f.wire.clone() });
                        close = true;
                    }
                }
                if found.is_empty() {
                    ui.label(egui::RichText::new("No box fits. Try other words, or a Luau code box.").color(style::DIM));
                }
            });
            if esc {
                close = true;
            }
        });
    });
    if close {
        st.finder = None;
    }
}

fn edit_window(ui: &mut Ui, st: &mut CanvasState, p: &mut Patch, out: &mut Out) {
    let Some((id, what, text)) = st.edit.as_mut() else { return };
    let title = match what {
        EditWhat::Title => "Rename the box",
        EditWhat::Icon => "Icon or text in the middle",
        EditWhat::Note => "A note under the box",
    };
    let mut done = None;
    egui::Window::new(title).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, vec2(0.0, -80.0)).show(ui.ctx(), |ui| {
        let te = if *what == EditWhat::Note { ui.add(egui::TextEdit::multiline(text).desired_rows(3).desired_width(320.0)) } else { ui.add(egui::TextEdit::singleline(text).desired_width(320.0)) };
        te.request_focus();
        ui.label(egui::RichText::new(match what {
            EditWhat::Title => "Shown on the box and in its code marker. Empty: its own name again.",
            EditWhat::Icon => "An emoji or a short word, shown big in the box.",
            EditWhat::Note => "For people reading the patch; the code ignores it.",
        }).small().color(style::DIM));
        ui.horizontal(|ui| {
            if ui.button("OK").clicked() || (*what != EditWhat::Note && ui.input(|i| i.key_pressed(Key::Enter))) {
                done = Some(true);
            }
            if ui.button("Cancel").clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                done = Some(false);
            }
        });
    });
    if let Some(ok) = done {
        if ok {
            let before = p.clone();
            let v = Some(text.trim().to_string()).filter(|s| !s.is_empty());
            if let Some(n) = p.node_mut(*id) {
                match what {
                    EditWhat::Title => n.title = v,
                    EditWhat::Icon => n.icon = v,
                    EditWhat::Note => n.note = v,
                }
            }
            if *p != before {
                out.changed = true;
                out.undo = Some(before);
            }
        }
        st.edit = None;
    }
}

/// A box's size on the canvas at zoom 1 (its note included).
pub fn box_size(n: &Node, d: &BoxDef) -> Vec2 {
    let g = geo(n, d, Pos2::ZERO, 1.0);
    let note = if n.note.as_deref().is_some_and(|s| !s.trim().is_empty()) { 26.0 } else { 0.0 };
    g.rect.size() + vec2(0.0, note)
}

/// Move boxes apart so none sits on another (for patches made elsewhere,
/// such as Gabe Engine's, whose boxes are smaller). Boxes keep their order:
/// a box overlapping one above or to its left moves down or right.
/// Returns whether anything moved.
pub fn untangle(p: &mut Patch, lib: &Library) -> bool {
    const GAP: f32 = 18.0;
    let mut moved = false;
    for _round in 0..50 {
        let mut any = false;
        let mut order: Vec<usize> = (0..p.nodes.len()).collect();
        order.sort_by(|&a, &b| p.nodes[a].pos[1].total_cmp(&p.nodes[b].pos[1]).then(p.nodes[a].pos[0].total_cmp(&p.nodes[b].pos[0])));
        for (k, &i) in order.iter().enumerate() {
            for &j in &order[k + 1..] {
                let (Some(di), Some(dj)) = (lib.get(&p.nodes[i].kind), lib.get(&p.nodes[j].kind)) else { continue };
                let si = box_size(&p.nodes[i], di);
                let sj = box_size(&p.nodes[j], dj);
                let a = Rect::from_min_size(pos2(p.nodes[i].pos[0], p.nodes[i].pos[1]), si).expand(GAP / 2.0);
                let b = Rect::from_min_size(pos2(p.nodes[j].pos[0], p.nodes[j].pos[1]), sj).expand(GAP / 2.0);
                if a.intersects(b) {
                    // Push down (the usual way chains grow), or right when that is less.
                    let down = a.max.y - b.min.y;
                    let right = a.max.x - b.min.x;
                    if right < down * 0.5 && right > 0.0 {
                        p.nodes[j].pos[0] += right + 1.0;
                    } else {
                        p.nodes[j].pos[1] += down + 1.0;
                    }
                    any = true;
                }
            }
        }
        moved |= any;
        if !any {
            break;
        }
    }
    moved
}
