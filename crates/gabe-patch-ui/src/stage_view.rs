//! The stage seen from above: each thing where it is (x across, z up the
//! view), turned the way it faces, and the texts on the game screen.

use egui::{pos2, vec2, Align2, Color32, FontId, Rect, Rounding, Sense, Stroke, Ui};
use gabe_patch::Stage;

use crate::style;

/// Draw the stage. Returns the thing clicked, if any.
pub fn stage_view(ui: &mut Ui, stage: &Stage, texts: &[(String, String)], picked: Option<u64>, with_logic: &[u64]) -> Option<u64> {
    stage_view_mouse(ui, stage, texts, picked, with_logic).0
}

/// The game's mouse over the stage: where it is (across 0..1 from the
/// left, up 0..1 from the bottom), the thing under it, and its buttons
/// held (MouseLeft, MouseRight, MouseMiddle), as Gabe Engine's game sees
/// its mouse.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StageMouse {
    pub at: Option<[f32; 2]>,
    pub thing: Option<u64>,
    pub buttons: Vec<&'static str>,
}

/// As [`stage_view`], also giving the mouse over the stage.
pub fn stage_view_mouse(ui: &mut Ui, stage: &Stage, texts: &[(String, String)], picked: Option<u64>, with_logic: &[u64]) -> (Option<u64>, StageMouse) {
    let (rect, resp) = ui.allocate_exact_size(ui.available_size(), Sense::click());
    let hover = resp.hover_pos();
    let mut mouse = StageMouse::default();
    if let Some(h) = hover {
        mouse.at = Some([((h.x - rect.left()) / rect.width()).clamp(0.0, 1.0), (1.0 - (h.y - rect.top()) / rect.height()).clamp(0.0, 1.0)]);
        ui.input(|i| {
            for (b, name) in [(egui::PointerButton::Primary, "MouseLeft"), (egui::PointerButton::Secondary, "MouseRight"), (egui::PointerButton::Middle, "MouseMiddle")] {
                if i.pointer.button_down(b) {
                    mouse.buttons.push(name);
                }
            }
        });
    }
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, Rounding::same(6.0), Color32::from_rgb(19, 21, 25));
    // Fit what is on the stage.
    let mut lo = [f32::MAX, f32::MAX];
    let mut hi = [f32::MIN, f32::MIN];
    for t in &stage.things {
        lo = [lo[0].min(t.pos[0] - t.size[0]), lo[1].min(t.pos[2] - t.size[2])];
        hi = [hi[0].max(t.pos[0] + t.size[0]), hi[1].max(t.pos[2] + t.size[2])];
    }
    if stage.things.is_empty() {
        lo = [-5.0, -5.0];
        hi = [5.0, 5.0];
    }
    let pad = 2.0;
    let (w, h) = (hi[0] - lo[0] + pad * 2.0, hi[1] - lo[1] + pad * 2.0);
    let scale = (rect.width() / w).min(rect.height() / h).clamp(4.0, 80.0);
    let mid = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    let to = |x: f32, z: f32| rect.center() + vec2((x - mid[0]) * scale, -(z - mid[1]) * scale);
    // A metre grid.
    let grid = Color32::from_rgb(32, 35, 41);
    let (gx0, gx1) = ((mid[0] - rect.width() / scale).floor() as i32, (mid[0] + rect.width() / scale).ceil() as i32);
    let (gz0, gz1) = ((mid[1] - rect.height() / scale).floor() as i32, (mid[1] + rect.height() / scale).ceil() as i32);
    if scale > 8.0 {
        for x in gx0..=gx1 {
            painter.line_segment([to(x as f32, gz0 as f32), to(x as f32, gz1 as f32)], Stroke::new(1.0_f32, grid));
        }
        for z in gz0..=gz1 {
            painter.line_segment([to(gx0 as f32, z as f32), to(gx1 as f32, z as f32)], Stroke::new(1.0_f32, grid));
        }
    }
    let mut clicked = None;
    let ptr = resp.interact_pointer_pos();
    for t in &stage.things {
        let c = to(t.pos[0], t.pos[2]);
        let half = vec2(t.size[0], t.size[2]) * scale / 2.0;
        let col = Color32::from_rgb((t.colour[0].clamp(0.0, 1.0) * 255.0) as u8, (t.colour[1].clamp(0.0, 1.0) * 255.0) as u8, (t.colour[2].clamp(0.0, 1.0) * 255.0) as u8);
        let fill = if t.visible { col } else { col.gamma_multiply(0.12) };
        let edge = if picked == Some(t.id) { Stroke::new(2.0_f32, style::ACCENT) } else if with_logic.contains(&t.id) { Stroke::new(1.2_f32, Color32::from_rgb(232, 131, 58)) } else { Stroke::new(1.0_f32, Color32::from_black_alpha(120)) };
        let round = matches!(t.shape.as_str(), "Sphere" | "Capsule" | "Cylinder");
        let r = Rect::from_center_size(c, (half * 2.0).max(vec2(6.0, 6.0)));
        if round {
            painter.circle(c, r.width().min(r.height()) / 2.0, fill, edge);
        } else {
            // Turned by its yaw: draw as a four-cornered shape.
            let a = t.yaw.to_radians();
            let (s, co) = (a.sin(), a.cos());
            let corner = |dx: f32, dz: f32| c + vec2(dx * co + dz * s, -(-dx * s + dz * co));
            let pts = vec![corner(-half.x, -half.y), corner(half.x, -half.y), corner(half.x, half.y), corner(-half.x, half.y)];
            painter.add(egui::Shape::convex_polygon(pts, fill, edge));
        }
        // Which way it faces.
        let a = t.yaw.to_radians();
        let tip = c + vec2(a.sin(), -a.cos()) * (half.length().max(8.0) + 6.0);
        painter.line_segment([c, tip], Stroke::new(1.5_f32, Color32::from_white_alpha(160)));
        if t.player {
            painter.circle_stroke(c, half.length().max(6.0) + 5.0, Stroke::new(1.0_f32, style::ACCENT.gamma_multiply(0.6)));
        }
        painter.text(c + vec2(0.0, half.y.max(6.0) + 9.0), Align2::CENTER_TOP, &t.name, FontId::proportional(11.0), if t.visible { style::TEXT } else { style::DIM });
        if let Some(q) = ptr {
            if resp.clicked() && q.distance(c) < half.length().max(10.0) {
                clicked = Some(t.id);
            }
        }
        // The last one drawn under the mouse is the one on top.
        if hover.is_some_and(|h| h.distance(c) < half.length().max(10.0)) {
            mouse.thing = Some(t.id);
        }
    }
    // Texts on the game screen.
    for (text, place) in texts {
        let at = match place.as_str() {
            "top" => pos2(rect.center().x, rect.min.y + 18.0),
            "bottom" => pos2(rect.center().x, rect.max.y - 22.0),
            _ => rect.center(),
        };
        let g = painter.layout_no_wrap(text.clone(), FontId::proportional(18.0), Color32::WHITE);
        let r = Rect::from_center_size(at, g.size() + vec2(16.0, 8.0));
        painter.rect_filled(r, Rounding::same(6.0), Color32::from_black_alpha(150));
        painter.galley(r.center() - g.size() / 2.0, g, Color32::WHITE);
    }
    painter.text(rect.left_bottom() + vec2(8.0, -6.0), Align2::LEFT_BOTTOM, "W A S D moves the Player · click a thing for its patch (and, in the game, clicks it)", FontId::proportional(10.5), style::DIM);
    (clicked, mouse)
}
