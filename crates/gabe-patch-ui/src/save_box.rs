//! "Save this box as…": a box as it is set up on the canvas becomes a box
//! of one's own (under *My boxes*), for any patch. The host writes the file
//! (it knows where one's own boxes live) and reloads its library.

use egui::{RichText, Ui};
use gabe_patch::{BoxDef, Library, Patch};

use crate::style;

#[derive(Clone, Debug, Default)]
pub struct SaveBox {
    /// The name being typed (None: just the button).
    naming: Option<String>,
    /// The name line has been given the keyboard once.
    focused: bool,
}

/// What the button did this frame.
#[derive(Default)]
pub struct SaveOut {
    /// The box made, named: write it and reload the library.
    pub made: Option<BoxDef>,
    pub error: Option<String>,
    /// On screen: the button, or the name line while naming (for a host's
    /// UI checks).
    pub rect: Option<egui::Rect>,
}

/// The button, then the name line.
/// For a picked group: the whole group as one box (an action chain).
pub fn save_box_ui(ui: &mut Ui, st: &mut SaveBox, p: &Patch, sel: u64, lib: &Library, names: gabe_patch::luau_out::Names) -> SaveOut {
    let mut out = SaveOut::default();
    let group = p.group(sel);
    if p.node(sel).is_none() && group.is_none() {
        return out;
    }
    let title = p.node(sel).and_then(|n| n.title.clone()).or_else(|| group.map(|g| g.name.clone())).unwrap_or_default();
    match st.naming.clone() {
        None => {
            let b = if group.is_some() {
                ui.button("💾 Save this group as a box…").on_hover_text("The whole group as one box of your own, under My boxes, to place in any patch as often as you like. Wires coming into the group become the box's inputs, event wires going out its outputs. The group needs one event wire starting it (a chain of things to do).")
            } else {
                ui.button("💾 Save this box as…").on_hover_text("A box of your own, as this one is set up now (its values become its starting values, its note its help), under My boxes, for any patch. A Luau code box's code becomes the box's own code.")
            };
            out.rect = Some(b.rect);
            if b.clicked() {
                st.naming = Some(title.clone());
                st.focused = false;
            }
        }
        Some(mut name) => {
            ui.label(RichText::new("Its name").small());
            let t = ui.add(egui::TextEdit::singleline(&mut name).id_salt(("save_box_name", sel)).hint_text("a name, like Go green").desired_width(f32::INFINITY));
            // Ask for the keyboard until it is here (a click elsewhere a frame
            // ago may still be settling).
            if !st.focused {
                if t.has_focus() {
                    st.focused = true;
                } else {
                    t.request_focus();
                }
            }
            out.rect = Some(t.rect);
            ui.label(RichText::new("It goes under My boxes, saved as a .luau file you can edit.").small().color(style::DIM));
            let mut go = (t.has_focus() || t.lost_focus()) && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !name.trim().is_empty();
            let mut cancel = false;
            ui.horizontal(|ui| {
                go |= ui.add_enabled(!name.trim().is_empty(), egui::Button::new("💾 Save")).clicked();
                cancel = ui.button("Cancel").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape));
            });
            st.naming = if cancel || go { None } else { Some(name.clone()) };
            if go {
                let made = match p.node(sel) {
                    Some(node) => gabe_patch::boxes::make_own(lib, node, &name),
                    None => gabe_patch::boxes::make_own_group(lib, p, sel, &name, names),
                };
                match made {
                    Ok(d) => out.made = Some(d),
                    Err(e) => out.error = Some(e),
                }
            }
        }
    }
    out
}
