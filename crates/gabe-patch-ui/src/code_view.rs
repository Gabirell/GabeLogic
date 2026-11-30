//! The patch as Luau: coloured, editable. Box markers stand out, so each
//! box's lines are easy to find; the layout comment at the end is faded.

use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId, Ui};

const KEYWORDS: [&str; 22] = ["and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in", "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while", "continue"];

fn fmt(c: Color32, mono: &FontId) -> TextFormat {
    TextFormat { font_id: mono.clone(), color: c, ..Default::default() }
}

/// Colour Luau text.
pub fn highlight(text: &str, size: f32) -> LayoutJob {
    let mono = FontId::monospace(size);
    let plain = Color32::from_rgb(214, 217, 224);
    let comment = Color32::from_rgb(118, 126, 140);
    let marker = Color32::from_rgb(255, 196, 110);
    let string = Color32::from_rgb(240, 150, 200);
    let number = Color32::from_rgb(130, 200, 255);
    let keyword = Color32::from_rgb(190, 150, 255);
    let api = Color32::from_rgb(110, 220, 190);
    let local = Color32::from_rgb(150, 210, 255);
    let mut job = LayoutJob::default();
    let mut in_layout = false;
    for line in text.split_inclusive('\n') {
        let t = line.trim();
        if t.starts_with("--[[ GabeLogic layout") {
            in_layout = true;
        }
        if in_layout {
            job.append(line, 0.0, fmt(Color32::from_rgb(80, 86, 98), &mono));
            if t.starts_with("]]") {
                in_layout = false;
            }
            continue;
        }
        // A box marker: `-- Name [12]`.
        if t.starts_with("--") && !t.starts_with("--[[") && t.ends_with(']') && t.contains('[') {
            job.append(line, 0.0, TextFormat { font_id: mono.clone(), color: marker, background: Color32::from_rgb(48, 42, 30), ..Default::default() });
            continue;
        }
        let cs: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < cs.len() {
            let c = cs[i];
            let start = i;
            let (col, end) = if c == '-' && cs.get(i + 1) == Some(&'-') {
                // A comment: an inline `--[[...]]`, or the rest of the line.
                let rest: String = cs[i..].iter().collect();
                if rest.starts_with("--[[") {
                    match rest.find("]]") {
                        Some(e) => (comment, i + rest[..e + 2].chars().count()),
                        None => (comment, cs.len()),
                    }
                } else {
                    (comment, cs.len())
                }
            } else if c == '"' || c == '\'' {
                let mut j = i + 1;
                while j < cs.len() && cs[j] != c && cs[j] != '\n' {
                    if cs[j] == '\\' {
                        j += 1;
                    }
                    j += 1;
                }
                (string, (j + 1).min(cs.len()))
            } else if c.is_ascii_digit() {
                let mut j = i;
                while j < cs.len() && (cs[j].is_ascii_alphanumeric() || cs[j] == '.') {
                    j += 1;
                }
                (number, j)
            } else if c.is_alphabetic() || c == '_' {
                let mut j = i;
                while j < cs.len() && (cs[j].is_alphanumeric() || cs[j] == '_' || cs[j] == '.') {
                    j += 1;
                }
                let w: String = cs[i..j].iter().collect();
                let col = if KEYWORDS.contains(&w.as_str()) {
                    keyword
                } else if w.starts_with("gabe.") || w.starts_with("math.") || w.starts_with("self.") {
                    api
                } else if gabe_patch::lex::split_local(&w).is_some() {
                    local
                } else {
                    plain
                };
                (col, j)
            } else {
                (plain, i + 1)
            };
            let piece: String = cs[start..end].iter().collect();
            job.append(&piece, 0.0, fmt(col, &mono));
            i = end;
        }
    }
    job
}

/// The editable code panel. Returns whether the text changed.
pub fn code_editor(ui: &mut Ui, text: &mut String, id: &str) -> egui::Response {
    let mut layouter = |ui: &Ui, s: &str, wrap: f32| {
        let mut job = highlight(s, 12.5);
        job.wrap.max_width = wrap;
        ui.fonts(|f| f.layout_job(job))
    };
    egui::ScrollArea::both().id_salt(id).auto_shrink([false, false]).show(ui, |ui| {
        ui.add(egui::TextEdit::multiline(text).id_salt(id).code_editor().desired_width(f32::INFINITY).desired_rows(30).lock_focus(true).layouter(&mut layouter).frame(false))
    })
    .inner
}
