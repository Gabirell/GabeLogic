//! The picked box: its name (rename it), icon, note, help, and each input
//! as a control that suits its type.

use egui::{Color32, RichText, Ui};
use gabe_patch::{Library, Patch, Stage, Type};

use crate::canvas::{value_text, ICONS};
use crate::style;

/// Draw the inspector for box `id`. Returns whether the patch changed.
pub fn inspector(ui: &mut Ui, p: &mut Patch, id: u64, lib: &Library, stage: &Stage) -> bool {
    let Some(n) = p.node(id).cloned() else { return false };
    let Some(d) = lib.get(&n.kind).cloned() else {
        ui.colored_label(style::ERROR, format!("This box is a `{}`, which the library does not have.", n.kind));
        return false;
    };
    let names = |i: u64| stage.name_of(i);
    let mut changed = false;
    let col = style::group_colour(&d.category);
    ui.horizontal(|ui| {
        ui.label(RichText::new(style::role_glyph(&d.role)).color(col).size(18.0));
        ui.vertical(|ui| {
            ui.label(RichText::new(n.shown_name(&d.name)).strong().size(15.0));
            ui.label(RichText::new(format!("{} · {} · box {}", d.category, style::role_word(&d.role), n.id)).small().color(style::DIM));
        });
    });
    if !d.help.is_empty() {
        ui.label(RichText::new(&d.help).color(Color32::from_rgb(190, 194, 204)));
    }
    ui.add_space(4.0);
    egui::Grid::new(("looks", id)).num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
        ui.label("Name");
        let mut t = n.title.clone().unwrap_or_default();
        if ui.add(egui::TextEdit::singleline(&mut t).id_salt(("box_name", id)).hint_text(&d.name).desired_width(170.0)).changed() {
            p.node_mut(id).unwrap().title = Some(t.clone()).filter(|s| !s.trim().is_empty());
            changed = true;
        }
        ui.end_row();
        ui.label("Icon");
        ui.horizontal(|ui| {
            let mut t = n.icon.clone().unwrap_or_default();
            if ui.add(egui::TextEdit::singleline(&mut t).id_salt(("box_icon", id)).hint_text("emoji or word").desired_width(90.0)).changed() {
                p.node_mut(id).unwrap().icon = Some(t.clone()).filter(|s| !s.trim().is_empty());
                changed = true;
            }
            ui.menu_button("☺", |ui| {
                egui::Grid::new("icon grid").show(ui, |ui| {
                    for (k, ic) in ICONS.iter().enumerate() {
                        if ui.button(RichText::new(*ic).size(18.0)).clicked() {
                            p.node_mut(id).unwrap().icon = Some(ic.to_string());
                            changed = true;
                            ui.close_menu();
                        }
                        if k % 6 == 5 {
                            ui.end_row();
                        }
                    }
                });
            });
        });
        ui.end_row();
        ui.label("Note");
        let mut t = n.note.clone().unwrap_or_default();
        if ui.add(egui::TextEdit::multiline(&mut t).id_salt(("box_note", id)).hint_text("for people reading").desired_rows(1).desired_width(170.0)).changed() {
            p.node_mut(id).unwrap().note = Some(t.clone()).filter(|s| !s.trim().is_empty());
            changed = true;
        }
        ui.end_row();
    });
    let inputs: Vec<_> = d.inputs.iter().filter(|q| q.ty != Type::Event).cloned().collect();
    if !inputs.is_empty() {
        ui.separator();
        ui.label(RichText::new("Inputs").strong());
    }
    egui::Grid::new(("inputs", id)).num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
        for port in inputs {
            let tc = style::type_colour(port.ty);
            ui.label(RichText::new(if port.label.is_empty() { &port.id } else { &port.label }).color(tc)).on_hover_text(format!("{} input", port.ty.word()));
            if let Some(w) = p.wire_into(id, &port.id).cloned() {
                let from = p.node(w.from).map(|f| f.shown_name(lib.get(&f.kind).map(|d| d.name.as_str()).unwrap_or("?")).to_string()).unwrap_or_default();
                ui.label(RichText::new(format!("← {from}")).color(style::DIM));
                ui.end_row();
                continue;
            }
            let cur = n.values.get(&port.id).cloned().unwrap_or_else(|| port.value.clone());
            let mut v = cur.clone();
            let code_port = d.code.contains(&format!("{{lua:{}}}", port.id));
            match port.ty {
                // A word from a list (which reaction): a menu saying what
                // each means.
                _ if !port.choices.is_empty() => {
                    let shown = port.choices.iter().find(|c| c.0 == v).map(|c| c.1.clone()).unwrap_or_else(|| v.clone());
                    egui::ComboBox::from_id_salt(("choice", id, &port.id)).selected_text(shown).width(190.0).show_ui(ui, |ui| {
                        for (word, says) in &port.choices {
                            ui.selectable_value(&mut v, word.clone(), says).on_hover_text(word);
                        }
                    });
                }
                Type::Number => {
                    let mut x: f64 = v.trim().parse().unwrap_or(0.0);
                    let speed = (x.abs() * 0.01).max(0.01);
                    if ui.add(egui::DragValue::new(&mut x).speed(speed).max_decimals(3)).changed() {
                        v = trim_num(x);
                    }
                }
                Type::Bool => {
                    let mut b = matches!(v.trim(), "true" | "yes" | "1");
                    if ui.checkbox(&mut b, "").changed() {
                        v = b.to_string();
                    }
                }
                Type::Thing => {
                    egui::ComboBox::from_id_salt(("thing", id, &port.id)).selected_text(value_text(&port, &v, &names)).width(170.0).show_ui(ui, |ui| {
                        ui.selectable_value(&mut v, "self".to_string(), "this thing (self)");
                        for t in &stage.things {
                            ui.selectable_value(&mut v, format!("#{}", t.id), &t.name);
                        }
                    });
                }
                Type::Vector | Type::Colour => {
                    let mut xs: Vec<f64> = v.split([',', ' ']).filter(|s| !s.is_empty()).filter_map(|s| s.parse().ok()).collect();
                    xs.resize(3, 0.0);
                    let mut ch = false;
                    ui.horizontal(|ui| {
                        if port.ty == Type::Colour {
                            let mut c = [xs[0] as f32, xs[1] as f32, xs[2] as f32];
                            if ui.color_edit_button_rgb(&mut c).changed() {
                                xs = c.iter().map(|x| *x as f64).collect();
                                ch = true;
                            }
                        }
                        for x in xs.iter_mut() {
                            ch |= ui.add(egui::DragValue::new(x).speed(0.01).max_decimals(2)).changed();
                        }
                    });
                    if ch {
                        v = xs.iter().map(|x| trim_num(*x)).collect::<Vec<_>>().join(", ");
                    }
                }
                _ => {
                    if code_port || v.contains('\n') {
                        ui.add(egui::TextEdit::multiline(&mut v).id_salt(("box_value", id, &port.id)).code_editor().desired_rows(4).desired_width(220.0));
                    } else {
                        ui.add(egui::TextEdit::singleline(&mut v).id_salt(("box_value", id, &port.id)).desired_width(170.0));
                    }
                }
            }
            if v != cur {
                p.node_mut(id).unwrap().values.insert(port.id.clone(), v);
                changed = true;
            }
            ui.end_row();
        }
    });
    ui.add_space(4.0);
    ui.label(RichText::new(format!("From {}", d.source.rsplit("boxes/").next().unwrap_or(&d.source))).small().color(style::DIM)).on_hover_text("The box's own file: open it to read or change what the box does.");
    changed
}

fn trim_num(x: f64) -> String {
    let s = format!("{x:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s == "-0" { "0".into() } else { s }
}
