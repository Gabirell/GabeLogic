//! GabeLogic's editor parts as egui widgets, written for the same egui as
//! Gabe Engine (0.29) so the engine's Logic tab can host them:
//!
//! - [`canvas`]: boxes and wires, live values on the wires, boxes lighting
//!   up as they run, renaming, icons and notes;
//! - [`code_view`]: the patch as Luau, coloured, editable;
//! - [`inspector`]: the picked box's title, icon, note and values;
//! - [`stage_view`]: the stage from above, with what is on the screen;
//! - [`style`]: colours, the look of each group of boxes and each port type.

pub mod canvas;
pub mod code_view;
pub mod inspector;
pub mod save_box;
pub mod stage_view;
pub mod style;

/// What a patch did on the last frames, for drawing it alive.
#[derive(Default, Clone)]
pub struct Live {
    /// What each value box gave: box id → shown text.
    pub wires: std::collections::HashMap<u64, String>,
    /// When each box last ran: box id → time.
    pub ran: std::collections::HashMap<u64, f64>,
    pub time: f64,
    /// The patch's error, if it has one.
    pub error: Option<String>,
}

#[cfg(test)]
mod tests {
    use gabe_patch::{Library, Patch};

    #[test]
    fn untangle_leaves_no_box_on_another() {
        let lib = Library::standard();
        let mut p = Patch::default();
        for i in 0..6 {
            p.add(&lib, "show_text", [10.0 * i as f32, 5.0 * i as f32]);
        }
        assert!(crate::canvas::untangle(&mut p, &lib));
        let rects: Vec<egui::Rect> = p.nodes.iter().map(|n| egui::Rect::from_min_size(egui::pos2(n.pos[0], n.pos[1]), crate::canvas::box_size(n, lib.get(&n.kind).unwrap()))).collect();
        for i in 0..rects.len() {
            for j in i + 1..rects.len() {
                assert!(!rects[i].intersects(rects[j]), "{i} and {j} overlap");
            }
        }
        assert!(!crate::canvas::untangle(&mut p, &lib), "a second pass moves nothing");
    }
}
