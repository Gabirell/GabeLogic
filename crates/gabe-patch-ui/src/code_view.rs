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
    highlight_with(text, size, None)
}

/// Colour Luau text, the picked box's marker lit up brighter.
pub fn highlight_with(text: &str, size: f32, picked: Option<u64>) -> LayoutJob {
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
            let lit = picked.is_some_and(|p| marker_id(t) == Some(p));
            let bg = if lit { Color32::from_rgb(110, 84, 30) } else { Color32::from_rgb(48, 42, 30) };
            job.append(line, 0.0, TextFormat { font_id: mono.clone(), color: if lit { Color32::WHITE } else { marker }, background: bg, ..Default::default() });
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

/// The box a marker line names: `-- Set colour [6]` → 6.
fn marker_id(line: &str) -> Option<u64> {
    let t = line.trim();
    if !t.starts_with("--") || t.starts_with("--[[") || !t.ends_with(']') {
        return None;
    }
    t[t.rfind('[')? + 1..t.len() - 1].parse().ok()
}

/// The box whose lines hold this place in the code (byte offset): a value
/// box's own line (`local mix_colours_5 = …` → 5), the marker on that line,
/// else the nearest marker above; none in the layout comment or above the
/// first marker.
pub fn box_at(text: &str, at: usize) -> Option<u64> {
    let mut found = None;
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        if line.trim().starts_with("--[[ GabeLogic layout") {
            return if at < start { found } else { None };
        }
        if start > at {
            break;
        }
        if let Some(id) = marker_id(line) {
            found = Some(id);
        }
        if at < start + line.len() {
            if let Some(name) = line.trim().strip_prefix("local ") {
                let name: String = name.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                if let Some((_, id)) = gabe_patch::lex::split_local(&name) {
                    return Some(id);
                }
            }
        }
        start += line.len();
    }
    found
}

/// Where a box's lines start (byte offset): its marker, or for a value box
/// (no marker) its own `local …_<id>` line.
pub fn marker_at(text: &str, id: u64) -> Option<usize> {
    let mut start = 0;
    let mut local = None;
    for line in text.split_inclusive('\n') {
        if line.trim().starts_with("--[[ GabeLogic layout") {
            break;
        }
        if marker_id(line) == Some(id) {
            return Some(start);
        }
        if local.is_none() {
            if let Some(name) = line.trim().strip_prefix("local ") {
                let name: String = name.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                if gabe_patch::lex::split_local(&name).is_some_and(|(_, n)| n == id) {
                    local = Some(start);
                }
            }
        }
        start += line.len();
    }
    local
}

/// Every place the search text is found (byte ranges), not minding case.
pub fn find_all(text: &str, search: &str) -> Vec<(usize, usize)> {
    let s = search.trim().to_ascii_lowercase();
    if s.is_empty() {
        return Vec::new();
    }
    text.to_ascii_lowercase().match_indices(&s).map(|(a, m)| (a, a + m.len())).collect()
}

/// Give these byte ranges a background (splitting the coloured pieces).
fn mark(job: &mut LayoutJob, ranges: &[(usize, usize)], bg: Color32) {
    if ranges.is_empty() {
        return;
    }
    let mut out = Vec::new();
    for sec in std::mem::take(&mut job.sections) {
        let (a, b) = (sec.byte_range.start, sec.byte_range.end);
        let mut cuts: Vec<usize> = vec![a, b];
        for (x, y) in ranges {
            for c in [*x, *y] {
                if c > a && c < b {
                    cuts.push(c);
                }
            }
        }
        cuts.sort_unstable();
        cuts.dedup();
        for w in cuts.windows(2) {
            let mut piece = sec.clone();
            piece.byte_range = w[0]..w[1];
            if w[0] != a {
                piece.leading_space = 0.0;
            }
            if ranges.iter().any(|(x, y)| w[0] >= *x && w[1] <= *y) {
                piece.format.background = bg;
            }
            out.push(piece);
        }
    }
    job.sections = out;
}

/// Search in the code panel, and what the panel last showed.
#[derive(Clone, Debug, Default)]
pub struct CodeSearch {
    pub text: String,
    /// Which match is the current one.
    pub at: usize,
    go: bool,
    shown_pick: Option<u64>,
}

/// What the code panel did this frame.
pub struct CodeOut {
    pub response: egui::Response,
    /// A click in the code on a box's lines: pick that box.
    pub pick: Option<u64>,
    /// On screen: the search line, and the current match (for a host's UI
    /// checks).
    pub search_rect: egui::Rect,
    pub match_rect: Option<egui::Rect>,
    /// The part of the code that shows (the scroll area).
    pub view_rect: egui::Rect,
}

/// The editable code panel with a search line above it. Clicking a box's
/// lines picks it (`CodeOut::pick`); picking a box elsewhere scrolls the
/// code to its marker and lights it up.
pub fn code_panel(ui: &mut Ui, text: &mut String, id: &str, st: &mut CodeSearch, picked: Option<u64>) -> CodeOut {
    let found = find_all(text, &st.text);
    let mut search_rect = egui::Rect::NOTHING;
    ui.horizontal(|ui| {
        let r = ui.add(egui::TextEdit::singleline(&mut st.text).id_salt((id, "search")).hint_text("🔍 find in the code").desired_width(170.0));
        search_rect = r.rect;
        if r.changed() {
            st.at = 0;
            st.go = true;
        }
        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            st.at += 1;
            st.go = true;
            r.request_focus();
        }
        if !st.text.trim().is_empty() {
            if found.is_empty() {
                ui.label(egui::RichText::new("not found").small().color(Color32::from_rgb(230, 120, 110)));
            } else {
                ui.label(egui::RichText::new(format!("{} of {}", st.at % found.len() + 1, found.len())).small());
                if ui.small_button("⏶").on_hover_text("The one before").clicked() {
                    st.at = (st.at + found.len() - 1) % found.len();
                    st.go = true;
                }
                if ui.small_button("⏷").on_hover_text("The next one (Enter)").clicked() {
                    st.at += 1;
                    st.go = true;
                }
            }
        }
    });
    let current = (!found.is_empty()).then(|| found[st.at % found.len()]);
    // Where to scroll to: the match asked for, or a box just picked.
    let mut show: Option<usize> = None;
    // A jump asked for waits for a match: the matches were found before
    // this frame's typing was read.
    if st.go && current.is_some() {
        st.go = false;
        show = current.map(|c| c.0);
    }
    if picked != st.shown_pick {
        st.shown_pick = picked;
        show = show.or_else(|| picked.and_then(|p| marker_at(text, p)));
    }
    let others: Vec<(usize, usize)> = found.iter().copied().filter(|r| Some(*r) != current).collect();
    let mut layouter = |ui: &Ui, s: &str, wrap: f32| {
        let mut job = highlight_with(s, 12.5, picked);
        mark(&mut job, &others, Color32::from_rgb(40, 70, 80));
        if let Some(c) = current {
            mark(&mut job, &[c], Color32::from_rgb(30, 120, 140));
        }
        job.wrap.max_width = wrap;
        ui.fonts(|f| f.layout_job(job))
    };
    let out = egui::ScrollArea::both().id_salt(id).auto_shrink([false, false]).max_height(ui.available_height()).show(ui, |ui| {
        let o = egui::TextEdit::multiline(text).id_salt(id).code_editor().desired_width(f32::INFINITY).desired_rows(30).lock_focus(true).layouter(&mut layouter).frame(false).show(ui);
        let at = |b: usize| o.galley.pos_from_ccursor(egui::text::CCursor::new(text[..b.min(text.len())].chars().count())).translate(o.galley_pos.to_vec2());
        if let Some(b) = show {
            ui.scroll_to_rect(at(b).expand2(egui::vec2(0.0, 60.0)), Some(egui::Align::Center));
        }
        let m = current.map(|(a, b)| at(a).union(at(b)));
        (o, m)
    });
    let view_rect = out.inner_rect;
    let (o, match_rect) = out.inner;
    let mut pick = None;
    if o.response.clicked() {
        if let Some(c) = o.cursor_range {
            let chars = c.primary.ccursor.index;
            let byte = text.char_indices().nth(chars).map(|(b, _)| b).unwrap_or(text.len());
            pick = box_at(text, byte);
        }
    }
    CodeOut { response: o.response, pick, search_rect, match_rect, view_rect }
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

#[cfg(test)]
mod tests {
    use super::*;

    const CODE: &str = "-- Patch: x\nfunction update(self, dt)\n    -- Every frame [1]\n    -- Set colour [6]\n    local a = 1\n    gabe.log(a)\nend\n\n--[[ GabeLogic layout: where\n@1 every_frame 0 0\n@6 set_colour 0 0\n]]\n";

    #[test]
    fn a_place_in_the_code_names_its_box() {
        let at = |s: &str| CODE.find(s).unwrap();
        assert_eq!(box_at(CODE, at("-- Patch")), None);
        assert_eq!(box_at(CODE, at("Every frame")), Some(1));
        assert_eq!(box_at(CODE, at("Set colour")), Some(6));
        assert_eq!(box_at(CODE, at("gabe.log")), Some(6));
        // A value box's own line names it.
        let code = CODE.replace("local a = 1", "local mix_colours_5: any = 1");
        assert_eq!(box_at(&code, code.find("mix_colours_5").unwrap()), Some(5));
        assert_eq!(marker_at(&code, 5), Some(code.find("    local mix_colours_5").unwrap()));
        assert_eq!(box_at(CODE, at("@6 set_colour")), None);
        assert_eq!(marker_at(CODE, 6), Some(at("    -- Set colour")));
        assert_eq!(marker_at(CODE, 9), None);
    }

    #[test]
    fn search_finds_every_place_not_minding_case() {
        assert_eq!(find_all(CODE, "LOCAL").len(), 1);
        assert_eq!(find_all(CODE, "colour").len(), 2);
        assert_eq!(find_all(CODE, " log "), find_all(CODE, "log"), "spaces round it are ignored");
        assert!(find_all(CODE, "").is_empty());
        // Marking keeps every byte, in order.
        let mut job = highlight(CODE, 12.0);
        mark(&mut job, &find_all(CODE, "colour"), Color32::RED);
        let joined: String = job.sections.iter().map(|s| &job.text[s.byte_range.clone()]).collect();
        assert_eq!(joined, CODE);
        assert_eq!(job.sections.iter().filter(|s| s.format.background == Color32::RED).count(), 2);
    }
}
