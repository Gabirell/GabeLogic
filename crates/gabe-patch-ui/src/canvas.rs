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
//! - Sub-patches: Shift-click boxes (or Shift-drag round them), then
//!   Ctrl/⌘+G or right-click → *Make one box of these*. The group shows as
//!   one box whose ports are the wires crossing its edge (wire to them as
//!   to any box); double-click it to open it and edit its boxes in place,
//!   Esc to close it; right-click → *Take apart* gives the boxes back. The
//!   code is the same grouped or not.

use egui::{pos2, vec2, Align2, Color32, FontId, Id, Key, PointerButton, Pos2, Rect, Rounding, Sense, Shape, Stroke, Ui, Vec2};
use std::collections::BTreeSet;

use gabe_patch::{BoxDef, EdgePort, Group, Library, Node, Patch, PortDef, Role, Type};

use crate::{style, Live};

const W: f32 = 200.0;
const HEAD: f32 = 30.0;
const ROW: f32 = 22.0;
const ICON: f32 = 46.0;
const PAD: f32 = 8.0;
// 3.5 (was 5.0; Gabriel, 2026-11-30: "a little smaller, more aesthetic"); the grab area is unchanged.
const DOT: f32 = 3.5;
const INSET: f32 = 9.0;
/// A closed group's width (its ports carry their box's name too).
const GW: f32 = 280.0;
/// How near the pointer must be to a dot to grab it.
const GRAB: f32 = 13.0;

/// Icons offered for a box (any text can be typed instead).
pub const ICONS: [&str; 24] = ["🚪", "💡", "⭐", "🪙", "🔑", "❤", "⚠", "🔁", "⏱", "👁", "🏃", "💬", "🎯", "🔥", "❄", "✓", "✗", "🎵", "🔊", "📦", "🧱", "⚙", "🌊", "🎲"];

#[derive(Clone, Debug, Default)]
enum Drag {
    #[default]
    None,
    Pan,
    /// A closed group being moved.
    Group { id: u64, grab: Vec2 },
    /// Shift-drag on the canvas: a band picking the boxes inside it.
    Band { from: Pos2 },
    Node { id: u64, grab: Vec2 },
    /// A comment frame moved by its title bar, with the boxes inside it.
    Frame { id: u64, grab: Vec2, boxes: Vec<u64> },
    /// A comment frame resized by its corner.
    FrameSize { id: u64 },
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
    /// More boxes picked with the one in `selected` (Shift-click, Shift-drag).
    pub multi: BTreeSet<u64>,
    /// The group open for editing (its boxes shown in place).
    pub open: Option<u64>,
    /// The comment frame a right-click was on.
    menu_frame: Option<u64>,
    /// Bring this box into view and pick it (a click on its code).
    pub reveal: Option<u64>,
    /// Where the last two clicks on the canvas were: a double-click counts
    /// only when both were here, at the same spot (egui counts any two
    /// clicks within 0.3 s, anywhere on screen).
    clicks: [Option<Pos2>; 2],
}

impl Default for CanvasState {
    fn default() -> Self {
        CanvasState { offset: vec2(60.0, 60.0), zoom: 1.0, selected: None, drag: Drag::None, drag_before: None, finder: None, edit: None, menu_world: [0.0, 0.0], fit: true, fit_frames: 0, multi: BTreeSet::new(), open: None, menu_frame: None, reveal: None, clicks: [None, None] }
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
    /// Where each box and closed group was drawn, on screen (for a host's
    /// UI checks to click them).
    pub drawn: Vec<(u64, Rect)>,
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
    /// Copy boxes and groups (a group with all inside it), with the wires
    /// between them.
    DuplicateMany(Vec<u64>),
    Add { kind: String, at: [f32; 2], wire: Option<(u64, String, bool, Type)> },
    ClearWires(u64),
    /// Make one box of these (a sub-patch).
    Group(Vec<u64>),
    TakeApart(u64),
    /// Delete a group with its boxes.
    RemoveGroup(u64),
    /// Delete several boxes.
    RemoveMany(Vec<u64>),
    /// A comment frame round these boxes.
    FrameAround(Vec<u64>),
    /// A comment frame at this place on the canvas.
    AddFrame([f32; 2]),
    RemoveFrame(u64),
    FrameColour(u64, [u8; 3]),
}

/// Where on a comment frame the pointer is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum FrameHit {
    Bar,
    Corner,
    Body,
}

/// A comment frame's title bar height at zoom 1.
const FRAME_BAR: f32 = 28.0;

/// The real box and port behind a port shown on the canvas: a closed
/// group's port is one of its boxes'.
fn resolve(p: &Patch, id: u64, port: &str) -> (u64, String) {
    if p.group(id).is_some() {
        if let Some(e) = EdgePort::from_key(port) {
            return (e.member, e.port);
        }
    }
    (id, port.to_string())
}

/// The open groups: the one open and every group it is inside.
fn open_path(p: &Patch, open: Option<u64>) -> Vec<u64> {
    open.map(|o| std::iter::once(o).chain(p.ancestors(o)).collect()).unwrap_or_default()
}

/// What a box (or group) shows as: itself, or the outermost group round it
/// that is not open (groups inside groups).
fn visible(p: &Patch, path: &[u64], id: u64) -> u64 {
    let mut v = id;
    for a in p.ancestors(id) {
        if !path.contains(&a) {
            v = a;
        }
    }
    v
}

/// Where a box's port shows: on its closed group's edge when it is hidden
/// inside one.
fn shown(p: &Patch, path: &[u64], id: u64, port: &str) -> (u64, String) {
    match visible(p, path, id) {
        v if v != id => (v, EdgePort { member: id, port: port.to_string() }.key()),
        _ => (id, port.to_string()),
    }
}

/// A closed group's box: its edge ports, each named after its box and port.
fn group_geo(p: &Patch, g: &Group, lib: &Library, origin: Pos2, z: f32) -> Geo {
    let (ins, outs) = p.edge_ports(g.id);
    let def = |e: &EdgePort, out: bool| -> PortDef {
        let n = p.node(e.member);
        let d = n.and_then(|n| lib.get(&n.kind));
        let port = d.and_then(|d| if out { d.output(&e.port) } else { d.input(&e.port) });
        let who = match (n, d) {
            (Some(n), Some(d)) => n.shown_name(&d.name).to_string(),
            _ => format!("box {}", e.member),
        };
        let label = match port.map(|q| q.label.clone()).filter(|l| !l.is_empty()) {
            Some(l) => format!("{} · {l}", short(&who, 12)),
            None => short(&who, 18),
        };
        PortDef { id: e.key(), label, ty: port.map(|q| q.ty).unwrap_or(Type::Any), value: String::new(), choices: Vec::new() }
    };
    let ins: Vec<PortDef> = ins.iter().map(|e| def(e, false)).collect();
    let outs: Vec<PortDef> = outs.iter().map(|e| def(e, true)).collect();
    let x0 = origin + vec2(g.pos[0], g.pos[1]) * z;
    let rows = ins.len().max(outs.len()).max(1) as f32;
    let icon_h = if g.icon.as_deref().is_some_and(|s| !s.trim().is_empty()) { ICON } else { 0.0 };
    let h = HEAD + icon_h + rows * ROW + PAD + 14.0;
    let rect = Rect::from_min_size(x0, vec2(GW, h) * z);
    let row_y = |i: usize| x0.y + (HEAD + icon_h + (i as f32 + 0.5) * ROW) * z;
    Geo {
        rect,
        ins: ins.into_iter().enumerate().map(|(i, d)| (pos2(x0.x + INSET * z, row_y(i)), d)).collect(),
        outs: outs.into_iter().enumerate().map(|(i, d)| (pos2(rect.max.x - INSET * z, row_y(i)), d)).collect(),
        icon: (icon_h > 0.0).then(|| Rect::from_min_size(x0 + vec2(0.0, HEAD) * z, vec2(GW, ICON) * z)),
    }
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
        for f in &p.frames {
            bb = bb.union(Rect::from_min_size(pos2(f.pos[0], f.pos[1]), vec2(f.size[0], f.size[1])));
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

    // Comment frames, behind everything else: a tinted area, a title bar
    // (drag it: the frame and the boxes inside move), a corner to resize.
    let frames: Vec<(u64, Rect)> = p.frames.iter().map(|f| (f.id, Rect::from_min_size(origin + vec2(f.pos[0], f.pos[1]) * z, vec2(f.size[0], f.size[1]) * z))).collect();
    let fbar = FRAME_BAR * z;
    let corner = 16.0 * z.max(0.7);
    let frame_hit = |q: Pos2| -> Option<(u64, FrameHit)> {
        for (id, r) in frames.iter().rev() {
            if !r.expand(3.0).contains(q) {
                continue;
            }
            if Rect::from_min_max(r.max - vec2(corner, corner), r.max + vec2(3.0, 3.0)).contains(q) {
                return Some((*id, FrameHit::Corner));
            }
            if q.y <= r.min.y + fbar {
                return Some((*id, FrameHit::Bar));
            }
            return Some((*id, FrameHit::Body));
        }
        None
    };
    for f in &p.frames {
        let Some((_, r)) = frames.iter().find(|(id, _)| *id == f.id) else { continue };
        let c = Color32::from_rgb(f.colour[0], f.colour[1], f.colour[2]);
        let round = 10.0 * z;
        // Mixed into the canvas colour here, not see-through: the same shade
        // whichever renderer draws it (glow and wgpu blend differently).
        painter.rect(*r, Rounding::same(round), blend(c, style::CANVAS, 0.07), Stroke::new(1.2_f32, blend(c, style::CANVAS, 0.55)));
        let bar = Rect::from_min_size(r.min, vec2(r.width(), fbar));
        painter.rect_filled(bar, Rounding { nw: round, ne: round, sw: 0.0, se: 0.0 }, blend(c, style::CANVAS, 0.22));
        let (title, tc) = if f.title.trim().is_empty() { ("Frame (double-click to name it)".to_string(), style::DIM) } else { (f.title.clone(), blend(c, Color32::WHITE, 0.55)) };
        painter.with_clip_rect(bar.shrink(4.0)).text(bar.left_center() + vec2(10.0 * z, 0.0), Align2::LEFT_CENTER, title, FontId::proportional(14.0 * z.clamp(0.7, 1.3)), tc);
        for k in [0.35_f32, 0.65] {
            painter.line_segment([r.max - vec2(corner * k, 3.0 * z), r.max - vec2(3.0 * z, corner * k)], Stroke::new(1.2_f32, c.gamma_multiply(0.8)));
        }
    }

    // Boxes in drawing order: the picked one last (on top).
    let mut order: Vec<usize> = (0..p.nodes.len()).collect();
    if let Some(s) = st.selected {
        order.sort_by_key(|&i| p.nodes[i].id == s);
    }
    // Sub-patches: a closed group's boxes hide behind its own box.
    st.open = st.open.filter(|g| p.group(*g).is_some());
    let open = st.open;
    let path = open_path(p, open);
    let hidden: BTreeSet<u64> = p.nodes.iter().map(|n| n.id).filter(|id| visible(p, &path, *id) != *id).collect();
    let geos: Vec<(usize, u64, Geo)> = order.iter().filter(|&&i| !hidden.contains(&p.nodes[i].id)).filter_map(|&i| lib.get(&p.nodes[i].kind).map(|d| (i, p.nodes[i].id, geo(&p.nodes[i], d, origin, z)))).collect();
    let ggeos: Vec<(u64, Geo)> = p.groups.iter().filter(|g| !path.contains(&g.id) && visible(p, &path, g.id) == g.id).map(|g| (g.id, group_geo(p, g, lib, origin, z))).collect();
    let geo_of = |id: u64| geos.iter().find(|(_, nid, _)| *nid == id).map(|(_, _, g)| g).or_else(|| ggeos.iter().find(|(gid, _)| *gid == id).map(|(_, g)| g));
    // A box picked from its code: pick it (or the closed group it is in)
    // and bring it into view.
    if let Some(id) = st.reveal.take().filter(|id| p.node(*id).is_some() || p.group(*id).is_some()) {
        let shown_id = visible(p, &path, id);
        if let Some(g) = geo_of(shown_id) {
            if !rect.shrink(40.0).contains_rect(g.rect) {
                st.offset += rect.center() - g.rect.center();
                ui.ctx().request_repaint();
            }
        }
        st.selected = Some(shown_id);
        st.multi.clear();
    }

    // What is under the pointer: a port first, then a box.
    let port_at = |q: Pos2| -> Option<(u64, String, bool, Type, Pos2)> {
        let mut best: Option<(f32, (u64, String, bool, Type, Pos2))> = None;
        for (id, g) in geos.iter().map(|(_, id, g)| (id, g)).chain(ggeos.iter().map(|(id, g)| (id, g))) {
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
    let node_at = |q: Pos2| -> Option<u64> { ggeos.iter().rev().find(|(_, g)| g.rect.contains(q)).map(|(id, _)| *id).or_else(|| geos.iter().rev().find(|(_, _, g)| g.rect.contains(q)).map(|(_, id, _)| *id)) };
    let shift = ui.input(|i| i.modifiers.shift);

    let mut acts: Vec<Act> = Vec::new();

    // A click or drag on the canvas takes the keyboard from a text field
    // (the code, a name), so Delete, ⌘J and the rest act on the boxes.
    // (egui counts any focused widget as typing, so the canvas lets go of
    // the focus rather than taking it.)
    if resp.clicked() || resp.secondary_clicked() || resp.drag_started() {
        ui.memory_mut(|m| {
            if let Some(f) = m.focused() {
                m.surrender_focus(f);
            }
        });
    }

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
        if let Some((sid, sport, is_out, ty, _)) = port_at(press) {
            // A closed group's port is one of its boxes'.
            let (id, port) = resolve(p, sid, &sport);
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
            st.drag_before = Some(p.clone());
            if let Some(g) = p.group(id) {
                st.drag = Drag::Group { id, grab: (press - origin) / z - vec2(g.pos[0], g.pos[1]) };
            } else {
                let n = p.node(id).unwrap();
                st.drag = Drag::Node { id, grab: (press - origin) / z - vec2(n.pos[0], n.pos[1]) };
            }
            if !st.multi.contains(&id) {
                st.multi.clear();
            }
            st.selected = Some(id);
        } else if let Some((fid, hit)) = frame_hit(press).filter(|(_, h)| *h != FrameHit::Body) {
            st.drag_before = Some(p.clone());
            if hit == FrameHit::Corner {
                st.drag = Drag::FrameSize { id: fid };
            } else if let (Some(f), Some((_, r))) = (p.frame(fid), frames.iter().find(|(id, _)| *id == fid)) {
                // The boxes (and closed groups) whose middle is inside go with it.
                let boxes = geos.iter().filter(|(_, _, g)| r.contains(g.rect.center())).map(|(_, id, _)| *id).chain(ggeos.iter().filter(|(_, g)| r.contains(g.rect.center())).map(|(id, _)| *id)).collect();
                st.drag = Drag::Frame { id: fid, grab: (press - origin) / z - vec2(f.pos[0], f.pos[1]), boxes };
            }
            st.selected = None;
            st.multi.clear();
        } else if shift {
            st.drag = Drag::Band { from: press };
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
                    let old = n.pos;
                    n.pos = [s(w.x), s(w.y)];
                    // The other picked boxes go with it.
                    let d = [n.pos[0] - old[0], n.pos[1] - old[1]];
                    for m in st.multi.iter().filter(|m| **m != id) {
                        if let Some(o) = p.node_mut(*m) {
                            o.pos = [o.pos[0] + d[0], o.pos[1] + d[1]];
                        }
                    }
                }
            }
            Drag::Frame { id, grab, boxes } => {
                let snap = !ui.input(|i| i.modifiers.alt);
                let s = |v: f32| if snap { (v / 12.0).round() * 12.0 } else { v };
                if let (Some(q), Some(f)) = (ptr, p.frame_mut(id)) {
                    let w = (q - origin) / z - grab;
                    let old = f.pos;
                    f.pos = [s(w.x), s(w.y)];
                    let d = [f.pos[0] - old[0], f.pos[1] - old[1]];
                    for b in boxes {
                        if let Some(n) = p.node_mut(b) {
                            n.pos = [n.pos[0] + d[0], n.pos[1] + d[1]];
                        } else if let Some(g) = p.group_mut(b) {
                            g.pos = [g.pos[0] + d[0], g.pos[1] + d[1]];
                        }
                    }
                }
            }
            Drag::FrameSize { id } => {
                let snap = !ui.input(|i| i.modifiers.alt);
                let s = |v: f32| if snap { (v / 12.0).round() * 12.0 } else { v };
                if let (Some(q), Some(f)) = (ptr, p.frame_mut(id)) {
                    let w = (q - origin) / z;
                    f.size = [s(w.x - f.pos[0]).max(gabe_patch::patch::FRAME_MIN[0]), s(w.y - f.pos[1]).max(gabe_patch::patch::FRAME_MIN[1])];
                }
            }
            Drag::Group { id, grab } => {
                if let (Some(q), Some(g)) = (ptr, p.group_mut(id)) {
                    let w = (q - origin) / z - grab;
                    let snap = !ui.input(|i| i.modifiers.alt);
                    let s = |v: f32| if snap { (v / 12.0).round() * 12.0 } else { v };
                    g.pos = [s(w.x), s(w.y)];
                }
            }
            _ => {}
        }
    }
    let wire_in_hand = match &st.drag {
        Drag::Wire { node, port, out, ty } => Some((*node, port.clone(), *out, *ty)),
        _ => None,
    };
    let band = match (&st.drag, ptr) {
        (Drag::Band { from }, Some(q)) => Some(Rect::from_two_pos(*from, q)),
        _ => None,
    };
    if resp.drag_stopped() {
        match std::mem::take(&mut st.drag) {
            Drag::Band { from } => {
                if let Some(q) = ptr {
                    let r = Rect::from_two_pos(from, q);
                    for (id, g) in geos.iter().map(|(_, id, g)| (id, g)).chain(ggeos.iter().map(|(id, g)| (id, g))) {
                        if r.intersects(g.rect) {
                            st.multi.insert(*id);
                        }
                    }
                    if st.selected.is_none() {
                        st.selected = st.multi.iter().next().copied();
                    }
                }
            }
            Drag::Node { .. } | Drag::Group { .. } | Drag::Frame { .. } | Drag::FrameSize { .. } => {
                if let Some(b) = st.drag_before.take() {
                    if b != *p {
                        out.changed = true;
                        out.undo = Some(b);
                    }
                }
            }
            Drag::Wire { node, port, out: from_out, ty } => {
                let target = ptr.and_then(port_at).map(|(i, q, o, t, c)| {
                    let (i, q) = resolve(p, i, &q);
                    (i, q, o, t, c)
                });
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
        st.clicks = [st.clicks[1], ptr];
        let hit = ptr.and_then(node_at);
        if shift {
            // Shift-click: add a box to the picked ones, or take it out.
            if let Some(id) = hit.filter(|id| p.node(*id).is_some() || p.group(*id).is_some()) {
                if let Some(s0) = st.selected.filter(|s0| p.node(*s0).is_some() || p.group(*s0).is_some()) {
                    st.multi.insert(s0);
                }
                if !st.multi.insert(id) {
                    st.multi.remove(&id);
                }
                st.selected = Some(id);
            }
        } else {
            st.selected = hit;
            st.multi.clear();
        }
        st.finder = None;
    }
    // A quick second Shift-click is picking, not a double-click; and both
    // clicks must have been here, at the same spot.
    let same_spot = matches!(st.clicks, [Some(a), Some(b)] if a.distance(b) < 8.0);
    if resp.double_clicked() && !shift && same_spot {
        if let Some(q) = ptr {
            if let Some(g) = node_at(q).filter(|id| p.group(*id).is_some()) {
                // Open the group: its boxes in place, the rest as before.
                st.open = Some(g);
                st.selected = None;
                st.multi.clear();
            } else if let Some(id) = node_at(q) {
                st.edit = Some((id, EditWhat::Title, p.node(id).and_then(|n| n.title.clone()).unwrap_or_default()));
            } else if let Some((fid, FrameHit::Bar)) = frame_hit(q) {
                st.edit = Some((fid, EditWhat::Title, p.frame(fid).map(|f| f.title.clone()).unwrap_or_default()));
            } else {
                st.finder = Some(Finder { at_screen: q, at_world: to_world(q), search: String::new(), wire: None, chosen: 0 });
            }
        }
    }
    if resp.secondary_clicked() {
        if let Some(q) = ptr {
            st.menu_world = to_world(q);
            st.selected = node_at(q);
            st.menu_frame = if st.selected.is_none() { frame_hit(q).map(|(f, _)| f) } else { None };
        }
    }
    let menu_node = st.selected;
    let menu_frame = st.menu_frame.and_then(|f| p.frame(f)).cloned();
    let menu_world = st.menu_world;
    let picked: Vec<u64> = st.multi.iter().copied().chain(st.selected).filter(|i| p.node(*i).is_some() || p.group(*i).is_some()).collect::<BTreeSet<u64>>().into_iter().collect();
    let open_name = open.and_then(|g| p.group(g)).map(|g| (g.id, g.name.clone()));
    resp.context_menu(|ui| {
        ui.set_min_width(190.0);
        if let (None, Some(f)) = (menu_node, &menu_frame) {
            ui.label(egui::RichText::new(format!("▭ {}", if f.title.is_empty() { "Frame" } else { &f.title })).strong());
            ui.label(egui::RichText::new("A note for people: the code is the same without it").small().color(style::DIM));
            ui.separator();
            if ui.button("✎  Name it…   (double-click its title)").clicked() {
                st.edit = Some((f.id, EditWhat::Title, f.title.clone()));
                ui.close_menu();
            }
            ui.horizontal(|ui| {
                for (name, c) in gabe_patch::patch::FRAME_COLOURS {
                    let (r, resp) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
                    ui.painter().rect(r, Rounding::same(4.0), Color32::from_rgb(c[0], c[1], c[2]), Stroke::new(if f.colour == c { 2.0_f32 } else { 0.0 }, Color32::WHITE));
                    if resp.on_hover_text(name).clicked() {
                        acts.push(Act::FrameColour(f.id, c));
                        ui.close_menu();
                    }
                }
            });
            ui.separator();
            if ui.button("🗑  Delete the frame (the boxes stay)").clicked() {
                acts.push(Act::RemoveFrame(f.id));
                ui.close_menu();
            }
            return;
        }
        if let Some(g) = menu_node.and_then(|id| p.group(id)).cloned() {
            ui.label(egui::RichText::new(format!("▣ {}", g.name)).strong());
            ui.label(egui::RichText::new(format!("{} boxes inside", p.leaves(g.id).len())).small().color(style::DIM));
            ui.separator();
            if ui.button("▣  Open it (double-click, Enter)").clicked() {
                st.open = Some(g.id);
                ui.close_menu();
            }
            if ui.button("✎  Rename…").clicked() {
                st.edit = Some((g.id, EditWhat::Title, g.name.clone()));
                ui.close_menu();
            }
            if ui.button("☺  Icon or text in the middle…").clicked() {
                st.edit = Some((g.id, EditWhat::Icon, g.icon.clone().unwrap_or_default()));
                ui.close_menu();
            }
            if ui.button("🗒  Note…").clicked() {
                st.edit = Some((g.id, EditWhat::Note, g.note.clone().unwrap_or_default()));
                ui.close_menu();
            }
            ui.separator();
            if ui.button("⧉  Copy it, with everything inside   ⌘D").clicked() {
                acts.push(Act::DuplicateMany(vec![g.id]));
                ui.close_menu();
            }
            if ui.button("⇲  Take apart (keep the boxes)").clicked() {
                acts.push(Act::TakeApart(g.id));
                ui.close_menu();
            }
            if ui.button("🗑  Delete it with its boxes").clicked() {
                acts.push(Act::RemoveGroup(g.id));
                ui.close_menu();
            }
            return;
        }
        if !picked.is_empty() && menu_node.is_some_and(|m| picked.contains(&m)) {
            if ui.button(format!("▭  Put a frame round {}   ⌘J", if picked.len() == 1 { "it".to_string() } else { format!("these ({})", picked.len()) })).clicked() {
                acts.push(Act::FrameAround(picked.clone()));
                ui.close_menu();
            }
        }
        if picked.len() >= 2 && menu_node.is_some_and(|m| picked.contains(&m)) {
            if ui.button(format!("▣  Make one box of these ({})   ⌘G", picked.len())).clicked() {
                acts.push(Act::Group(picked.clone()));
                ui.close_menu();
            }
            if ui.button(format!("🗑  Delete these ({})", picked.len())).clicked() {
                acts.push(Act::RemoveMany(picked.clone()));
                ui.close_menu();
            }
            ui.separator();
        }
        if let Some((gid, name)) = &open_name {
            if ui.button(format!("▣  Close the group \"{name}\"   Esc")).clicked() {
                st.open = st.open.and_then(|o| p.group_of(o).map(|g| g.id));
                let _ = gid;
                ui.close_menu();
            }
            ui.separator();
        }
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
                if ui.button("▭  Add a frame here (a note for people)").clicked() {
                    acts.push(Act::AddFrame(menu_world));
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
        let (del, dup, space, fit, group, esc) = ui.input(|i| (i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace), i.modifiers.command && i.key_pressed(Key::D), i.key_pressed(Key::Space), i.key_pressed(Key::F), i.modifiers.command && i.key_pressed(Key::G), i.key_pressed(Key::Escape)));
        // ⌘J: a frame round the picked boxes (Blender's "join in new frame").
        if ui.input(|i| i.modifiers.command && i.key_pressed(Key::J)) && !picked.is_empty() {
            acts.push(Act::FrameAround(picked.clone()));
        }
        if del && picked.len() >= 2 {
            acts.push(Act::RemoveMany(picked.clone()));
        } else if let Some(id) = st.selected {
            if del {
                acts.push(if p.group(id).is_some() { Act::RemoveGroup(id) } else { Act::Remove(id) });
            }
            if dup && !picked.is_empty() && (picked.len() >= 2 || p.group(id).is_some()) {
                acts.push(Act::DuplicateMany(picked.clone()));
            } else if dup && p.node(id).is_some() {
                acts.push(Act::Duplicate(id));
            }
        }
        if group && picked.len() >= 2 {
            acts.push(Act::Group(picked.clone()));
        }
        // Enter opens the picked group (Esc closes it). Not Tab: egui
        // moves the keyboard between fields with Tab.
        if ui.input(|i| i.key_pressed(Key::Enter)) {
            if let Some(g) = st.selected.filter(|g| p.group(*g).is_some() && !path.contains(g)) {
                st.open = Some(g);
                st.selected = None;
                st.multi.clear();
            }
        }
        if esc && st.open.is_some() {
            // One level out: the group it is inside stays open.
            st.open = st.open.and_then(|o| p.group_of(o).map(|g| g.id));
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
        // A wire inside a closed group is not seen; one crossing its edge
        // ends on the group's port.
        let (fa, fo) = shown(p, &path, w.from, &w.output);
        let (tb, ti) = shown(p, &path, w.to, &w.input);
        if fa == tb && p.group(fa).is_some() {
            continue;
        }
        let (Some(a), Some(b)) = (geo_of(fa), geo_of(tb)) else { continue };
        let Some((pa, pdef)) = a.outs.iter().find(|(_, d)| d.id == fo) else { continue };
        let Some((pb, _)) = b.ins.iter().find(|(_, d)| d.id == ti) else { continue };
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
        let (snode, sport) = shown(p, &path, *node, port);
        if let Some(g) = geo_of(snode) {
            let list = if *from_out { &g.outs } else { &g.ins };
            if let Some((c, _)) = list.iter().find(|(_, d)| d.id == sport) {
                let pts = if *from_out { bezier(*c, q, z) } else { bezier(q, *c, z) };
                shapes.push(Shape::CubicBezier(egui::epaint::CubicBezierShape::from_points_stroke(pts, false, Color32::TRANSPARENT, Stroke::new(2.4 * z.max(0.6), style::type_colour(*ty)))));
            }
        }
    }
    // The open groups: a frame round each one's boxes, its name on top
    // (a group open inside another: frames inside frames).
    for (depth, gid) in path.iter().enumerate() {
        let Some(g) = p.group(*gid) else { continue };
        let mut bb = Rect::NOTHING;
        for (id, gm) in geos.iter().map(|(_, id, g)| (id, g)).chain(ggeos.iter().map(|(id, g)| (id, g))) {
            if p.ancestors(*id).contains(gid) {
                bb = bb.union(gm.rect);
            }
        }
        if bb.is_positive() {
            // Each level further out by the same few pixels at any zoom, so
            // the titles never sit on one another.
            let fr = bb.expand(18.0 * z + 24.0 * depth as f32);
            painter.rect(fr, Rounding::same(12.0 * z), Color32::from_rgba_unmultiplied(120, 140, 200, 14), Stroke::new(1.5_f32, Color32::from_rgb(120, 140, 200)));
            let name = if depth == 0 { format!("▣ {}   (Esc closes it)", g.name) } else { format!("▣ {}", g.name) };
            let galley = painter.layout_no_wrap(name, FontId::proportional(12.0), Color32::from_rgb(170, 185, 235));
            let at = fr.left_top() + vec2(10.0, -galley.size().y - 3.0);
            painter.rect_filled(Rect::from_min_size(at - vec2(4.0, 1.0), galley.size() + vec2(8.0, 2.0)), Rounding::same(4.0), style::CANVAS);
            painter.galley(at, galley, Color32::from_rgb(170, 185, 235));
        }
    }
    painter.extend(shapes);
    if let Some(b) = band {
        painter.rect(b, Rounding::same(3.0), Color32::from_rgba_unmultiplied(120, 160, 255, 25), Stroke::new(1.0_f32, Color32::from_rgb(120, 160, 255)));
    }

    // Boxes.
    out.drawn = geos.iter().map(|(_, id, g)| (*id, g.rect)).chain(ggeos.iter().map(|(id, g)| (*id, g.rect))).chain(frames.iter().map(|(id, r)| (*id, Rect::from_min_size(r.min, vec2(r.width(), fbar))))).collect();
    let hovered_node = ptr.and_then(node_at);
    for (i, _, g) in &geos {
        let Some(n) = p.nodes.get(*i) else { continue };
        let Some(d) = lib.get(&n.kind) else { continue };
        draw_box(&painter, n, d, g, z, st.selected == Some(n.id) || st.multi.contains(&n.id), hovered_node == Some(n.id), live, names, p, wire_in_hand.as_ref());
    }
    for (gid, g) in &ggeos {
        if let Some(grp) = p.group(*gid) {
            draw_group(&painter, grp, &p.leaves(*gid), g, z, st.selected == Some(*gid), hovered_node == Some(*gid), live, wire_in_hand.as_ref());
        }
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
                Act::Group(ids) => match p.make_group(&ids, "Group") {
                    Ok(g) => {
                        st.selected = Some(g);
                        st.multi.clear();
                        // The name box starts empty (empty keeps "Group").
                        st.edit = Some((g, EditWhat::Title, String::new()));
                    }
                    Err(e) => out.message = Some(e),
                },
                Act::TakeApart(g) => {
                    let parent = p.group_of(g).map(|x| x.id);
                    if let Some(gr) = p.take_apart(g) {
                        st.multi = gr.members.into_iter().collect();
                        st.selected = st.multi.iter().next().copied();
                    }
                    if path.contains(&g) {
                        st.open = parent;
                    }
                }
                Act::RemoveGroup(g) => {
                    let parent = p.group_of(g).map(|x| x.id);
                    let boxes = p.leaves(g);
                    p.take_apart(g);
                    for m in boxes {
                        p.remove(m);
                    }
                    st.selected = None;
                    if path.contains(&g) {
                        st.open = parent.filter(|x| p.group(*x).is_some());
                    }
                }
                Act::FrameAround(ids) => {
                    let mut bb = Rect::NOTHING;
                    for id in &ids {
                        if let Some(g) = geo_of(*id) {
                            bb = bb.union(Rect::from_min_max(((g.rect.min - origin) / z).to_pos2(), ((g.rect.max - origin) / z).to_pos2()));
                        }
                    }
                    if bb.is_positive() {
                        let m = 24.0;
                        let f = p.add_frame("", [bb.min.x - m, bb.min.y - m - FRAME_BAR], [bb.width() + m * 2.0, bb.height() + m * 2.0 + FRAME_BAR], gabe_patch::patch::FRAME_COLOURS[0].1);
                        st.selected = None;
                        st.multi.clear();
                        st.edit = Some((f, EditWhat::Title, String::new()));
                    }
                }
                Act::AddFrame(at) => {
                    let f = p.add_frame("", at, [360.0, 220.0], gabe_patch::patch::FRAME_COLOURS[0].1);
                    st.edit = Some((f, EditWhat::Title, String::new()));
                }
                Act::RemoveFrame(f) => p.remove_frame(f),
                Act::FrameColour(f, c) => {
                    if let Some(fr) = p.frame_mut(f) {
                        fr.colour = c;
                    }
                }
                Act::RemoveMany(ids) => {
                    // A picked group goes with everything inside it.
                    let mut boxes: Vec<u64> = Vec::new();
                    for id in &ids {
                        if p.group(*id).is_some() {
                            boxes.extend(p.leaves(*id));
                        } else {
                            boxes.push(*id);
                        }
                    }
                    let groups: Vec<u64> = ids.iter().copied().filter(|i| p.group(*i).is_some()).collect();
                    for id in groups {
                        p.take_apart(id);
                    }
                    for id in boxes {
                        p.remove(id);
                    }
                    if st.open.is_some_and(|o| p.group(o).is_none()) {
                        st.open = None;
                    }
                    st.selected = None;
                    st.multi.clear();
                }
                Act::DuplicateMany(ids) => {
                    let new = p.duplicate(&ids, [36.0, 36.0]);
                    st.multi = new.iter().copied().collect();
                    st.selected = new.first().copied();
                }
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
    // At most half the header's height, so the header's fill and the
    // outline round the same way (2026-12-03).
    let big = (style::ROUND * 1.9).min(HEAD * 0.5) * z;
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
            // After its name, lined up where there is room, and ending
            // before an output's name on the same row (2026-12-03: a chip
            // ran under "then").
            let label_end = c.x + 10.0 * z + if port.label.is_empty() { 0.0 } else { painter.layout_no_wrap(short(&port.label, 14), small_font.clone(), style::DIM).size().x } + 6.0 * z;
            let left = label_end.max(r.center().x - 30.0 * z);
            let row = g.ins.iter().position(|(q, _)| q == c).unwrap_or(0);
            let right = match g.outs.get(row) {
                Some((oc, o)) if !o.label.is_empty() && (o.ty == Type::Event || g.outs.len() > 1) => oc.x - 10.0 * z - painter.layout_no_wrap(short(&o.label, 14), small_font.clone(), style::DIM).size().x - 6.0 * z,
                Some((oc, _)) => oc.x - 8.0 * z,
                None => r.right() - 8.0 * z,
            };
            let chip = Rect::from_min_size(pos2(left, c.y - 8.0 * z), vec2(w.min(right - left).max(14.0 * z), 16.0 * z));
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

/// A closed group's box: a stacked look (it holds boxes), its name, how
/// many boxes, its icon, and its edge ports; it glows while any of its
/// boxes runs.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_arguments)]
fn draw_group(painter: &egui::Painter, grp: &Group, leaves: &[u64], g: &Geo, z: f32, picked: bool, hovered: bool, live: &Live, wire: Option<&(u64, String, bool, Type)>) {
    let r = g.rect;
    let col = Color32::from_rgb(120, 140, 200);
    let round = Rounding::same(style::ROUND * 1.3 * z);
    // Two cards behind: it stands for several boxes.
    for k in [2.0, 1.0] {
        painter.rect(r.translate(vec2(5.0, 5.0) * k * z), round, style::BOX, Stroke::new(1.0_f32, style::BOX_EDGE));
    }
    painter.rect_filled(r, round, style::BOX);
    let head = Rect::from_min_size(r.min, vec2(r.width(), HEAD * z));
    painter.rect_filled(head, Rounding { nw: round.nw, ne: round.ne, sw: 0.0, se: 0.0 }, blend(col, style::BOX, 0.35));
    painter.line_segment([pos2(head.min.x + 4.0 * z, head.max.y), pos2(head.max.x - 4.0 * z, head.max.y)], Stroke::new(2.0 * z, col));
    let fs = 13.0 * z;
    painter.text(head.left_center() + vec2(10.0 * z, 0.0), Align2::LEFT_CENTER, "▣", FontId::proportional(fs), col);
    painter.text(head.left_center() + vec2(28.0 * z, 0.0), Align2::LEFT_CENTER, short(&grp.name, 22), FontId::proportional(fs), style::TEXT);
    if let (Some(ir), Some(icon)) = (g.icon, grp.icon.as_deref()) {
        painter.rect_filled(ir.shrink2(vec2(8.0 * z, 5.0 * z)), Rounding::same(6.0 * z), Color32::from_black_alpha(40));
        let size = if icon.chars().count() <= 2 { 28.0 } else { 17.0 };
        painter.text(ir.center(), Align2::CENTER_CENTER, short(icon, 16), FontId::proportional(size * z), style::TEXT);
    }
    let small_font = FontId::proportional(11.5 * z);
    let mut shapes = Vec::new();
    // A row with a port on both sides gives each label half the width.
    let both = |i: usize| i < g.ins.len() && i < g.outs.len();
    for (i, (c, port)) in g.ins.iter().enumerate() {
        let dim = wire.is_some_and(|(_, _, out, ty)| !*out || !ty.fits(port.ty));
        style::port_dot(&mut shapes, *c, port.ty, DOT * z, true, dim);
        painter.text(*c + vec2(10.0 * z, 0.0), Align2::LEFT_CENTER, short(&port.label, if both(i) { 18 } else { 38 }), small_font.clone(), style::DIM);
    }
    for (i, (c, port)) in g.outs.iter().enumerate() {
        let dim = wire.is_some_and(|(_, _, out, ty)| *out || !port.ty.fits(*ty));
        style::port_dot(&mut shapes, *c, port.ty, DOT * z, true, dim);
        painter.text(*c - vec2(10.0 * z, 0.0), Align2::RIGHT_CENTER, short(&port.label, if both(i) { 18 } else { 38 }), small_font.clone(), style::DIM);
    }
    painter.extend(shapes);
    painter.text(pos2(r.center().x, r.max.y - 9.0 * z), Align2::CENTER_CENTER, format!("{} boxes · double-click or Enter to open", leaves.len()), FontId::proportional(10.5 * z), style::DIM);
    let since = leaves.iter().filter_map(|m| live.ran.get(m)).map(|t| live.time - t).fold(9.0, f64::min);
    let (w, c) = if picked {
        (2.2, style::ACCENT)
    } else if since < 0.35 {
        (2.2, style::RAN.gamma_multiply((1.0 - since / 0.35) as f32 * 0.8 + 0.2))
    } else if hovered {
        (1.6, Color32::from_rgb(140, 155, 210))
    } else {
        (1.4, col)
    };
    painter.rect_stroke(r, round, Stroke::new(w * z.max(0.7), c));
    if let Some(note) = grp.note.as_deref().filter(|s| !s.trim().is_empty()) {
        let galley = painter.layout(note.to_string(), FontId::proportional(11.5 * z), Color32::from_rgb(200, 190, 140), r.width() - 8.0 * z);
        let at = pos2(r.min.x + 4.0 * z, r.max.y + 14.0 * z);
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
    let group = p.group(*id).is_some();
    let frame = p.frame(*id).is_some();
    let title = match what {
        EditWhat::Title if frame => "Name the frame",
        EditWhat::Title if group => "Name the group",
        EditWhat::Title => "Rename the box",
        EditWhat::Icon => "Icon or text in the middle",
        EditWhat::Note => "A note under the box",
    };
    let mut done = None;
    egui::Window::new(title).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, vec2(0.0, -80.0)).show(ui.ctx(), |ui| {
        let te = if *what == EditWhat::Note { ui.add(egui::TextEdit::multiline(text).desired_rows(3).desired_width(320.0)) } else { ui.add(egui::TextEdit::singleline(text).desired_width(320.0)) };
        te.request_focus();
        ui.label(egui::RichText::new(match what {
            EditWhat::Title if frame => "What this part of the patch is for (\"Opens the door\", \"Score\"). For people: the code ignores it.",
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
            if let Some(f) = p.frame_mut(*id) {
                if *what == EditWhat::Title {
                    f.title = v.unwrap_or_default();
                }
            } else if let Some(g) = p.group_mut(*id) {
                match what {
                    EditWhat::Title => g.name = v.unwrap_or_else(|| "Group".into()),
                    EditWhat::Icon => g.icon = v,
                    EditWhat::Note => g.note = v,
                }
            } else if let Some(n) = p.node_mut(*id) {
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
