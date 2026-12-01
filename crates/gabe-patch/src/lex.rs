//! Small text helpers for reading Luau line by line: names, block depth,
//! balanced expressions, string literals. Enough for the code GabeLogic
//! writes and for hand edits to it; anything these cannot follow is kept
//! as a *Luau code* box rather than lost.

/// `"Distance to"` → `"distance_to"`: how a box's name appears in its
/// `local` names.
pub fn slug(name: &str) -> String {
    let mut s = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            s.push(c.to_ascii_lowercase());
        } else if !s.ends_with('_') && !s.is_empty() {
            s.push('_');
        }
    }
    while s.ends_with('_') {
        s.pop();
    }
    if s.is_empty() || s.starts_with(|c: char| c.is_ascii_digit()) {
        s.insert_str(0, "box_");
    }
    s
}

/// The line with string contents and comments blanked out (same length is
/// not kept), so keywords and brackets inside them are not counted.
pub fn code_only(line: &str) -> String {
    let b: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == '-' && i + 1 < b.len() && b[i + 1] == '-' {
            // A comment: `--[[ ... ]]` may end on this line, else the rest goes.
            if i + 3 < b.len() && b[i + 2] == '[' && (b[i + 3] == '[' || b[i + 3] == '=') {
                let rest: String = b[i..].iter().collect();
                if let Some(end) = rest.find("]]") {
                    i += rest[..end + 2].chars().count();
                    out.push(' ');
                    continue;
                }
            }
            break;
        }
        if c == '"' || c == '\'' {
            let q = c;
            i += 1;
            while i < b.len() && b[i] != q {
                if b[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            i += 1;
            out.push_str("\"\"");
            continue;
        }
        if c == '[' && i + 1 < b.len() && b[i + 1] == '[' {
            let rest: String = b[i..].iter().collect();
            if let Some(end) = rest.find("]]") {
                i += rest[..end + 2].chars().count();
                out.push_str("\"\"");
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

fn words(code: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut w = String::new();
    for c in code.chars() {
        if c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == ':' {
            w.push(c);
        } else if !w.is_empty() {
            v.push(std::mem::take(&mut w));
        }
    }
    if !w.is_empty() {
        v.push(w);
    }
    v
}

/// How much deeper in blocks the code is after this line: `if`,
/// `function`, `do`, `repeat` open; `end`, `until` close (`while ... do`
/// and `for ... do` open once, by their `do`).
///
/// Luau's `if c then a else b` *expression* has no `end`: an `if` opens a
/// block only where a statement starts (the line's start, or after `then`,
/// `else`, `do`, `end`, `;` or `)`), not after `=`, `(`, `,` or `return`.
pub fn block_delta(line: &str) -> i32 {
    let code = code_only(line);
    let mut d = 0;
    // Tokens: words, and single punctuation characters.
    let mut toks: Vec<String> = Vec::new();
    let mut w = String::new();
    for c in code.chars() {
        if c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == ':' {
            w.push(c);
        } else {
            if !w.is_empty() {
                toks.push(std::mem::take(&mut w));
            }
            if !c.is_whitespace() {
                toks.push(c.to_string());
            }
        }
    }
    if !w.is_empty() {
        toks.push(w);
    }
    for (i, t) in toks.iter().enumerate() {
        match t.as_str() {
            "if" => {
                let before = if i == 0 { None } else { Some(toks[i - 1].as_str()) };
                if matches!(before, None | Some("then" | "else" | "do" | "end" | ";" | ")" | "}" | "]")) {
                    d += 1;
                }
            }
            "function" | "do" | "repeat" => d += 1,
            "end" | "until" => d -= 1,
            _ => {}
        }
    }
    d
}

/// Whether a line closes a block first (`end`, `else`, `elseif`, `until`):
/// for indenting.
pub fn starts_closing(line: &str) -> bool {
    let w = words(&code_only(line));
    matches!(w.first().map(|s| s.as_str()), Some("end" | "else" | "elseif" | "until"))
}

/// Indent nested blocks by four spaces each.
pub fn indent(code: &str, start: i32) -> String {
    let mut depth = start;
    let mut out = Vec::new();
    // Inside a long comment (`--[[ ... ]]`, the layout): kept as written,
    // never counted (a box called `repeat` is no block).
    let mut in_comment = false;
    for raw in code.lines() {
        let line = raw.trim();
        if in_comment {
            out.push(line.to_string());
            if line.contains("]]") {
                in_comment = false;
            }
            continue;
        }
        if line.starts_with("--[[") && !line.contains("]]") {
            out.push(format!("{}{}", "    ".repeat(depth.max(0) as usize), line));
            in_comment = true;
            continue;
        }
        if line.is_empty() {
            out.push(String::new());
            continue;
        }
        let closes = starts_closing(line);
        let mid = {
            let w = words(&code_only(line));
            matches!(w.first().map(|s| s.as_str()), Some("else" | "elseif"))
        };
        let shown = if closes { depth - 1 } else { depth };
        out.push(format!("{}{}", "    ".repeat(shown.max(0) as usize), line));
        depth += block_delta(line);
        let _ = mid;
    }
    out.join("\n")
}

/// Brackets balanced and every string closed: a whole expression or a whole
/// run of statements, not half of one.
pub fn balanced(s: &str) -> bool {
    let mut depth: i32 = 0;
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == '-' && i + 1 < b.len() && b[i + 1] == '-' {
            // Skip a comment to the end of its line (or its `]]`).
            let rest: String = b[i..].iter().collect();
            if rest.starts_with("--[[") {
                match rest.find("]]") {
                    Some(e) => i += rest[..e + 2].chars().count(),
                    None => return false,
                }
            } else {
                while i < b.len() && b[i] != '\n' {
                    i += 1;
                }
            }
            continue;
        }
        if c == '"' || c == '\'' {
            let q = c;
            i += 1;
            while i < b.len() && b[i] != q {
                if b[i] == '\n' {
                    return false;
                }
                if b[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            if i >= b.len() {
                return false;
            }
            i += 1;
            continue;
        }
        if c == '[' && i + 1 < b.len() && b[i + 1] == '[' {
            let rest: String = b[i..].iter().collect();
            match rest.find("]]") {
                Some(e) => {
                    i += rest[..e + 2].chars().count();
                    continue;
                }
                None => return false,
            }
        }
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
        i += 1;
    }
    depth == 0
}

/// A run of statements whose blocks all close inside it.
pub fn whole_block(s: &str) -> bool {
    balanced(s) && s.lines().map(block_delta).sum::<i32>() == 0 && {
        // and never goes below zero on the way
        let mut d = 0;
        s.lines().all(|l| {
            d += block_delta(l);
            d >= 0
        })
    }
}

/// A Luau string literal (`"..."` or `'...'`, with escapes) → its text.
pub fn read_string(s: &str) -> Option<String> {
    let s = s.trim();
    let q = s.chars().next()?;
    if (q != '"' && q != '\'') || s.len() < 2 || !s.ends_with(q) {
        return None;
    }
    let inner: Vec<char> = s[1..s.len() - 1].chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < inner.len() {
        let c = inner[i];
        if c == q {
            return None; // the string ends before the last quote
        }
        if c == '\\' && i + 1 < inner.len() {
            i += 1;
            match inner[i] {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                '0' => out.push('\0'),
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                '\'' => out.push('\''),
                'u' => {
                    // \u{hex}
                    let rest: String = inner[i + 1..].iter().collect();
                    if let (true, Some(end)) = (rest.starts_with('{'), rest.find('}')) {
                        if let Some(ch) = u32::from_str_radix(&rest[1..end], 16).ok().and_then(char::from_u32) {
                            out.push(ch);
                        }
                        i += end + 1;
                    }
                }
                other => {
                    out.push('\\');
                    out.push(other);
                }
            }
        } else {
            out.push(c);
        }
        i += 1;
    }
    Some(out)
}

/// Text as a Luau string literal.
pub fn write_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\0' => out.push_str("\\0"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Lines trimmed, empty ones dropped: two texts that differ only in spacing
/// and indentation compare equal.
pub fn normalize(s: &str) -> String {
    s.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}

/// `name_12` → `("name", 12)`.
pub fn split_local(name: &str) -> Option<(&str, u64)> {
    let (stem, n) = name.rsplit_once('_')?;
    if stem.is_empty() || !stem.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    Some((stem, n.parse().ok()?))
}

/// Whether `s` is one plain name (`distance_to_3`).
pub fn is_name(s: &str) -> bool {
    let s = s.trim();
    !s.is_empty() && s.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_comment_is_never_indented_or_counted() {
        let code = "function update(self)\nx()\nend\n--[[ layout\n@1 repeat 0 0\n@2 if 0 0\n]]\ny()";
        assert_eq!(indent(code, 0), "function update(self)\n    x()\nend\n--[[ layout\n@1 repeat 0 0\n@2 if 0 0\n]]\ny()");
    }

    #[test]
    fn slugs() {
        assert_eq!(slug("Distance to"), "distance_to");
        assert_eq!(slug("Is it near?"), "is_it_near");
        assert_eq!(slug("3 things"), "box_3_things");
    }

    #[test]
    fn blocks() {
        assert_eq!(block_delta("if a then"), 1);
        assert_eq!(block_delta("elseif b then"), 0);
        assert_eq!(block_delta("for i = 1, 3 do"), 1);
        assert_eq!(block_delta("end"), -1);
        assert_eq!(block_delta("gabe.log(\"if then end\") -- if"), 0);
        assert_eq!(block_delta("gabe.after(self, 2, function()"), 1);
        assert_eq!(block_delta("end)"), -1);
        assert_eq!(block_delta("local v = (if a then 1 else 2)"), 0);
        assert_eq!(block_delta("gabe.log(if a then \"x\" else \"y\")"), 0);
        assert_eq!(block_delta("return if a then 1 else 2"), 0);
        assert!(whole_block("if a then\nb()\nend"));
        assert!(!whole_block("b()\nend\nif c then"));
    }

    #[test]
    fn strings() {
        assert_eq!(read_string(r#""a\"b\n""#).unwrap(), "a\"b\n");
        assert_eq!(read_string(&write_string("Hi \"you\"\n")).unwrap(), "Hi \"you\"\n");
        assert!(read_string(r#""a" .. "b""#).is_none());
        assert!(balanced(r#"gabe.log("(")"#));
        assert!(!balanced("gabe.log(("));
    }
}
