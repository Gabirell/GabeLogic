//! The look: a dark, quiet canvas (after Quartz Composer 4), a colour for
//! each group of boxes, and a colour and a shape for each port type, so
//! what fits where can be seen before trying.

use egui::{Color32, Pos2, Rounding, Shape, Stroke, Vec2};
use gabe_patch::{Role, Type};

pub const CANVAS: Color32 = Color32::from_rgb(22, 24, 29);
pub const GRID: Color32 = Color32::from_rgb(38, 41, 48);
pub const BOX: Color32 = Color32::from_rgba_premultiplied(40, 43, 51, 245);
pub const BOX_EDGE: Color32 = Color32::from_rgb(62, 66, 77);
pub const TEXT: Color32 = Color32::from_rgb(226, 228, 233);
pub const DIM: Color32 = Color32::from_rgb(140, 145, 156);
pub const ACCENT: Color32 = Color32::from_rgb(92, 160, 255);
pub const RAN: Color32 = Color32::from_rgb(120, 230, 160);
pub const ERROR: Color32 = Color32::from_rgb(240, 90, 90);
pub const ROUND: f32 = 9.0;

pub fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Each group (category) of boxes has its own colour: the band at the top
/// of its boxes and its list in the library.
pub fn group_colour(category: &str) -> Color32 {
    match category {
        "Events" => Color32::from_rgb(232, 131, 58),
        "Movement" => Color32::from_rgb(63, 182, 168),
        "Animation" => Color32::from_rgb(70, 160, 200),
        "Scene" => Color32::from_rgb(142, 124, 240),
        "Logic" => Color32::from_rgb(224, 90, 140),
        "Values" => Color32::from_rgb(76, 154, 255),
        "Numbers" => Color32::from_rgb(110, 140, 255),
        "Maths" => Color32::from_rgb(88, 194, 125),
        "Screen" => Color32::from_rgb(242, 193, 78),
        "Sound" => Color32::from_rgb(91, 192, 235),
        "Text" => Color32::from_rgb(240, 122, 200),
        "Vectors" => Color32::from_rgb(130, 220, 140),
        "Colours" => Color32::from_rgb(250, 210, 90),
        "Code" => Color32::from_rgb(154, 160, 166),
        other => {
            // Any new group still gets a colour of its own, always the same.
            let h = other.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
            let pal = [[200, 120, 255], [255, 140, 110], [120, 210, 255], [180, 230, 100], [255, 180, 220], [140, 200, 180]];
            rgb(pal[(h as usize) % pal.len()])
        }
    }
}

/// A short word for what kind of box it is, Quartz Composer style.
pub fn role_word(r: &Role) -> &'static str {
    match r {
        Role::Event { .. } => "event",
        Role::Action => "does",
        Role::Value => "gives",
    }
}

/// The symbol in a box's header for its role.
pub fn role_glyph(r: &Role) -> &'static str {
    match r {
        Role::Event { .. } => "⚡",
        Role::Action => "▶",
        Role::Value => "◆",
    }
}

pub fn type_colour(t: Type) -> Color32 {
    rgb(t.colour())
}

/// A port's dot. Each type has its own shape: event ▶, number ●, bool ◆,
/// text ■, thing ⬢, vector ◉, colour (three dots), any ○.
pub fn port_dot(shapes: &mut Vec<Shape>, c: Pos2, t: Type, r: f32, filled: bool, dim: bool) {
    let mut col = type_colour(t);
    if dim {
        col = col.gamma_multiply(0.25);
    }
    let fill = if filled { col } else { Color32::from_rgb(30, 32, 38) };
    let st = Stroke::new(1.6_f32, col);
    match t {
        Type::Event => {
            let p = vec![c + Vec2::new(-r * 0.8, -r), c + Vec2::new(r * 1.1, 0.0), c + Vec2::new(-r * 0.8, r)];
            shapes.push(Shape::convex_polygon(p, fill, st));
        }
        Type::Number => {
            shapes.push(Shape::circle_filled(c, r, fill));
            shapes.push(Shape::circle_stroke(c, r, st));
        }
        Type::Bool => {
            let p = vec![c + Vec2::new(0.0, -r * 1.2), c + Vec2::new(r * 1.2, 0.0), c + Vec2::new(0.0, r * 1.2), c + Vec2::new(-r * 1.2, 0.0)];
            shapes.push(Shape::convex_polygon(p, fill, st));
        }
        Type::Text => {
            let sq = egui::Rect::from_center_size(c, Vec2::splat(r * 1.9));
            shapes.push(Shape::rect_filled(sq, Rounding::same(2.0), fill));
            shapes.push(Shape::rect_stroke(sq, Rounding::same(2.0), st));
        }
        Type::Thing => {
            let p = (0..6).map(|i| {
                let a = std::f32::consts::PI / 3.0 * i as f32;
                c + Vec2::new(a.cos(), a.sin()) * r * 1.15
            });
            shapes.push(Shape::convex_polygon(p.collect(), fill, st));
        }
        Type::Vector => {
            shapes.push(Shape::circle_stroke(c, r * 1.1, st));
            shapes.push(Shape::circle_filled(c, r * 0.5, col));
        }
        Type::Colour => {
            for (i, cc) in [[240, 80, 80], [90, 210, 110], [90, 140, 255]].iter().enumerate() {
                let a = std::f32::consts::TAU / 3.0 * i as f32 - 1.57;
                let mut k = rgb(*cc);
                if dim {
                    k = k.gamma_multiply(0.25);
                }
                shapes.push(Shape::circle_filled(c + Vec2::new(a.cos(), a.sin()) * r * 0.6, r * 0.55, k));
            }
        }
        Type::Any => shapes.push(Shape::circle_stroke(c, r, st)),
        Type::List => {
            // Three stacked bars: several things in a row.
            for k in [-1.0, 0.0, 1.0] {
                let bar = egui::Rect::from_center_size(c + Vec2::new(0.0, k * r * 0.75), Vec2::new(r * 2.0, r * 0.5));
                shapes.push(Shape::rect_filled(bar, Rounding::same(1.0), if filled || k == 0.0 { col } else { fill }));
                shapes.push(Shape::rect_stroke(bar, Rounding::same(1.0), Stroke::new(1.0_f32, col)));
            }
        }
    }
}

/// Symbol fonts on this computer, used where egui's own fonts have no
/// glyph (◆ ✎ → ✓ ↶ ...). The first ones found are added as fallbacks.
const SYMBOL_FONTS: [&str; 7] = [
    "/System/Library/Fonts/Apple Symbols.ttf",
    "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
    "C:\\Windows\\Fonts\\seguisym.ttf",
    "C:\\Windows\\Fonts\\seguiemj.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/noto/NotoSansSymbols-Regular.ttf",
];

fn fonts(ctx: &egui::Context) {
    let mut defs = egui::FontDefinitions::default();
    for (i, path) in SYMBOL_FONTS.iter().enumerate() {
        if let Ok(bytes) = std::fs::read(path) {
            let name = format!("symbols{i}");
            defs.font_data.insert(name.clone(), egui::FontData::from_owned(bytes));
            for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                defs.families.entry(fam).or_default().push(name.clone());
            }
        }
    }
    ctx.set_fonts(defs);
}

/// The order groups are listed in (others follow, as found).
pub const GROUP_ORDER: [&str; 17] = ["Events", "Logic", "Time", "Memory", "Movement", "Scene", "Animation", "Screen", "Sound", "Values", "Numbers", "Maths", "Text", "Lists", "Vectors", "Colours", "Code"];

/// The whole editor's look (panels, buttons), dark and rounded.
pub fn apply(ctx: &egui::Context) {
    fonts(ctx);
    let mut v = egui::Visuals::dark();
    v.panel_fill = Color32::from_rgb(28, 30, 36);
    v.window_fill = Color32::from_rgb(34, 37, 44);
    v.extreme_bg_color = Color32::from_rgb(18, 19, 23);
    v.faint_bg_color = Color32::from_rgb(33, 35, 42);
    v.window_rounding = Rounding::same(10.0);
    v.menu_rounding = Rounding::same(8.0);
    v.selection.bg_fill = Color32::from_rgb(52, 98, 170);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    v.hyperlink_color = ACCENT;
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
        w.rounding = Rounding::same(6.0);
    }
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(44, 47, 56);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(56, 60, 72);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(64, 70, 86);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(46, 49, 58));
    ctx.set_visuals(v);
    let mut s = (*ctx.style()).clone();
    s.spacing.item_spacing = Vec2::new(8.0, 6.0);
    s.spacing.button_padding = Vec2::new(10.0, 4.0);
    s.spacing.window_margin = egui::Margin::same(10.0);
    ctx.set_style(s);
}
