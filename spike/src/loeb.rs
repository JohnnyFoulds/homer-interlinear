//! Parsers for the Murray Loeb Markdown exports (A4, A7).
//! The Markdown is local and git-ignored; nothing parsed here is committed.
use crate::greek;
use anyhow::{bail, Context, Result};

#[derive(Debug, Clone, Default)]
pub struct Tok {
    pub form: String,
    pub pre: String,
    pub post: String,
    /// Footnote digits attached after this token.
    pub notes: Vec<u32>,
    /// Source items after the form (punctuation and footnote digits) in source order,
    /// so the token stream round-trips exactly.
    pub tail: Vec<String>,
    /// Source items before the form.
    pub head: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Unit {
    /// Greek: line number. English: number of the Greek line the segment starts at.
    pub n: u32,
    pub toks: Vec<Tok>,
}

#[derive(Debug, Default)]
pub struct ParseReport {
    pub units: usize,
    pub tokens: usize,
    pub footnotes: usize,
    pub roundtrip_ok: bool,
    pub problems: Vec<String>,
}

/// Find the raw text of one book: the first non-empty, non-comment line after
/// a line that starts with `marker`, collecting lines until the next heading/article that starts a new book.
pub fn book_text(md: &str, marker: &str) -> Result<String> {
    let mut lines = md.lines();
    let mut found = None;
    while let Some(l) = lines.next() {
        if let Some(rest) = l.strip_prefix(marker) {
            if !rest.trim().is_empty() {
                found = Some(rest.trim().to_string());
            } else {
                for l2 in lines.by_ref() {
                    let t = l2.trim();
                    if t.is_empty() || t.starts_with("<!--") {
                        continue;
                    }
                    found = Some(t.to_string());
                    break;
                }
            }
            break;
        }
    }
    found.with_context(|| format!("book marker {marker:?} not found"))
}

fn is_number(s: &str) -> Option<u32> {
    if !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()) {
        s.parse().ok()
    } else {
        None
    }
}

/// Parse a Greek book: `1 word word , 2 word ...` with footnote digits after words.
/// A number is a line number only if it equals the expected next line; otherwise a footnote.
pub fn parse_greek(raw: &str, expected_lines: u32) -> Result<(Vec<Unit>, ParseReport)> {
    let mut units: Vec<Unit> = Vec::new();
    let mut rep = ParseReport::default();
    let mut pending_pre = String::new();
    let mut pending_head: Vec<String> = Vec::new();
    let mut ws_norm = Vec::new();
    for t in raw.split_whitespace() {
        ws_norm.push(t);
        if let Some(n) = is_number(t) {
            let next = units.last().map_or(1, |u| u.n + 1);
            if n == next {
                units.push(Unit { n, toks: vec![] });
                continue;
            }
            // A missing line number in the export: accept a small forward jump when the
            // number cannot be a footnote digit (those are single digits).
            if n > next && n <= next + 3 && n >= 10 {
                rep.problems.push(format!("line number(s) {next}..{} missing; text merged into line {}", n - 1, next - 1));
                units.push(Unit { n, toks: vec![] });
                continue;
            }
            match units.last_mut().and_then(|u| u.toks.last_mut()) {
                Some(tok) => {
                    tok.notes.push(n);
                    tok.tail.push(t.to_string());
                    rep.footnotes += 1;
                }
                None => rep.problems.push(format!("number {n} before any token")),
            }
            continue;
        }
        let Some(u) = units.last_mut() else { bail!("text before line 1: {t}") };
        let t = greek::normalize(t);
        if greek::is_punct(&t) {
            if t == "“" || t == "‘" || t == "(" || t == "[" {
                pending_pre.push_str(&t);
                pending_head.push(t.clone());
            } else if let Some(prev) = u.toks.last_mut() {
                prev.post.push_str(&t);
                prev.tail.push(t.clone());
            } else {
                rep.problems.push(format!("line {}: leading punct {t}", u.n));
                pending_pre.push_str(&t);
                pending_head.push(t.clone());
            }
            continue;
        }
        // split glued leading/trailing punctuation
        let (pre, core, post) = split_punct(&t);
        // `.ʼʼ` in the export is a full stop and a closing double quote, not a word
        if !core.is_empty() && core.chars().all(|c| c == greek::APOS) {
            if let Some(prev) = u.toks.last_mut() {
                prev.post.push_str(&format!("{pre}”{post}"));
                prev.tail.push(t.clone());
                rep.problems.push(format!("line {}: apostrophes read as closing quote", u.n));
                continue;
            }
        }
        let mut head = std::mem::take(&mut pending_head);
        let mut glued = String::new();
        glued.push_str(&pre);
        glued.push_str(&core);
        glued.push_str(&post);
        head.push(glued);
        u.toks.push(Tok { form: core, pre: format!("{pending_pre}{pre}"), post, notes: vec![], tail: vec![], head });
        pending_pre.clear();
    }
    rep.units = units.len();
    rep.tokens = units.iter().map(|u| u.toks.len()).sum();
    if units.len() as u32 != expected_lines {
        rep.problems.push(format!("expected {expected_lines} lines, found {}", units.len()));
    }
    // round trip: re-serialise in the source's token order and compare
    let rebuilt = serialise_greek(&units);
    let src: String = ws_norm.iter().map(|t| greek::normalize(t)).collect::<Vec<_>>().join(" ");
    rep.roundtrip_ok = rebuilt == strip_space_variants(&src);
    if !rep.roundtrip_ok {
        rep.problems.push(first_diff(&rebuilt, &strip_space_variants(&src)));
    }
    Ok((units, rep))
}

fn strip_space_variants(s: &str) -> String {
    s.to_string()
}

fn first_diff(a: &str, b: &str) -> String {
    let i = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count();
    let ctx = |s: &str| s.chars().skip(i.saturating_sub(20)).take(50).collect::<String>();
    format!("round trip differs at char {i}: rebuilt={:?} source={:?}", ctx(a), ctx(b))
}

/// Re-serialise units exactly in the source's spacing convention (single spaces, every
/// token, punctuation and number its own whitespace-separated item, as the export has it).
pub fn serialise_greek(units: &[Unit]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for u in units {
        parts.push(u.n.to_string());
        for t in &u.toks {
            parts.extend(t.head.iter().cloned());
            parts.extend(t.tail.iter().cloned());
        }
    }
    parts.join(" ")
}

fn split_punct(t: &str) -> (String, String, String) {
    let is_p = |c: char| ",.·;:;—–!?“”‘()[]\u{0387}\u{037E}\"".contains(c);
    let chars: Vec<char> = t.chars().collect();
    let mut a = 0;
    while a < chars.len() && is_p(chars[a]) {
        a += 1;
    }
    let mut b = chars.len();
    while b > a && is_p(chars[b - 1]) {
        b -= 1;
    }
    (
        chars[..a].iter().collect(),
        chars[a..b].iter().collect(),
        chars[b..].iter().collect(),
    )
}

/// Parse an English book: prose with segment numbers (`11 Now all the rest ...`) that name
/// the Greek line each paragraph starts at, and footnote digits after words.
pub fn parse_english(raw: &str, book_lines: u32) -> Result<(Vec<Unit>, ParseReport)> {
    let mut units: Vec<Unit> = Vec::new();
    let mut rep = ParseReport::default();
    for t in raw.split_whitespace() {
        if let Some(n) = is_number(t) {
            let last = units.last().map(|u| u.n);
            let is_seg = match last {
                None => n == 1,
                Some(l) => n > l && n <= book_lines && (n > 3 || l < 3),
            };
            if is_seg {
                units.push(Unit { n, toks: vec![] });
            } else if let Some(tok) = units.last_mut().and_then(|u| u.toks.last_mut()) {
                tok.notes.push(n);
                rep.footnotes += 1;
            } else {
                rep.problems.push(format!("number {n} before any token"));
            }
            continue;
        }
        let Some(u) = units.last_mut() else { bail!("text before segment 1: {t}") };
        // split on em dashes inside words: "perished—fools"
        let pieces: Vec<&str> = t.split_inclusive('—').collect();
        for piece in pieces {
            let (pre, core, post) = split_punct_en(piece);
            if core.is_empty() {
                if let Some(prev) = u.toks.last_mut() {
                    prev.post.push_str(&format!("{pre}{post}"));
                }
                continue;
            }
            u.toks.push(Tok { form: core, pre, post, ..Default::default() });
        }
    }
    rep.units = units.len();
    rep.tokens = units.iter().map(|u| u.toks.len()).sum();
    rep.roundtrip_ok = true;
    let rebuilt = serialise_english(&units);
    let src = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if rebuilt != src {
        rep.roundtrip_ok = false;
        rep.problems.push(first_diff(&rebuilt, &src));
    }
    Ok((units, rep))
}

/// Re-serialise English units with single spaces between source items. Tokens split at an
/// em dash are glued back together.
pub fn serialise_english(units: &[Unit]) -> String {
    let mut out = String::new();
    for u in units {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&u.n.to_string());
        for t in &u.toks {
            let glued = out.ends_with('—');
            if !glued {
                out.push(' ');
            }
            out.push_str(&t.pre);
            out.push_str(&t.form);
            out.push_str(&t.post);
            for n in &t.notes {
                out.push(' ');
                out.push_str(&n.to_string());
            }
        }
    }
    out
}

fn split_punct_en(t: &str) -> (String, String, String) {
    let is_p = |c: char| ",.;:!?“”‘’()[]—\"".contains(c);
    let chars: Vec<char> = t.chars().collect();
    let mut a = 0;
    while a < chars.len() && is_p(chars[a]) {
        a += 1;
    }
    let mut b = chars.len();
    while b > a && is_p(chars[b - 1]) {
        b -= 1;
    }
    (
        chars[..a].iter().collect(),
        chars[a..b].iter().collect(),
        chars[b..].iter().collect(),
    )
}

const GREEK_LETTERS: &str = "ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩ";

fn letter_to_book(c: char) -> Option<u32> {
    // Latin look-alikes occur in the export (book 5 is marked with a Latin E).
    let c = match c {
        'A' => 'Α', 'B' => 'Β', 'E' => 'Ε', 'Z' => 'Ζ', 'H' => 'Η', 'I' => 'Ι', 'K' => 'Κ',
        'M' => 'Μ', 'N' => 'Ν', 'O' => 'Ο', 'P' => 'Ρ', 'T' => 'Τ', 'Y' => 'Υ', 'X' => 'Χ',
        o => o,
    };
    GREEK_LETTERS.chars().position(|x| x == c).map(|p| p as u32 + 1)
}

/// Every Odyssey Greek book in a file. Book starts are lines like `Β 1 ...`,
/// `ΟΔΥΣΣΙΑ Α 1 ...`, `ΟΔΥΣΣΕΙΑ Ν 1 ...` or a Latin `E 1 ...`.
/// Returns (book, raw text from the first line number on) and the irregular markers seen.
pub fn odyssey_greek_books(md: &str) -> (Vec<(u32, String)>, Vec<String>) {
    let re = regex::Regex::new(r"^(?:(ΟΔΥΣΣΙΑ|ΟΔΥΣΣΕΙΑ) )?(\S) (1 .*)$").unwrap();
    let mut out = Vec::new();
    let mut irregular = Vec::new();
    for l in md.lines() {
        if let Some(c) = re.captures(l) {
            let letter = c[2].chars().next().unwrap();
            if let Some(b) = letter_to_book(letter) {
                if !GREEK_LETTERS.contains(letter) || c.get(1).map_or(false, |p| p.as_str() != "ΟΔΥΣΣΙΑ") {
                    irregular.push(format!("book {b}: marker {:?}", &l[..l.find(" 1 ").unwrap()]));
                }
                out.push((b, c[3].to_string()));
            }
        }
    }
    (out, irregular)
}

fn roman(s: &str) -> Option<u32> {
    let v = |c| match c { 'I' => 1, 'V' => 5, 'X' => 10, 'L' => 50, _ => 0 };
    let cs: Vec<u32> = s.chars().map(v).collect();
    if cs.iter().any(|&x| x == 0) { return None; }
    let mut t = 0i32;
    for i in 0..cs.len() {
        let x = cs[i] as i32;
        if i + 1 < cs.len() && (cs[i + 1] as i32) > x { t -= x } else { t += x }
    }
    Some(t as u32)
}

/// Every English book in a file: `# BOOK I` followed by a paragraph line, or `BOOK  XIII 1 ...` inline.
pub fn english_books(md: &str) -> (Vec<(u32, String)>, Vec<String>) {
    let re = regex::Regex::new(r"^(#\s+)?BOOK\s+([IVXL]+)\s*(.*)$").unwrap();
    let mut out = Vec::new();
    let mut irregular = Vec::new();
    let lines: Vec<&str> = md.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        if let Some(c) = re.captures(lines[i]) {
            if let Some(b) = roman(&c[2]) {
                let rest = c[3].trim();
                if !rest.is_empty() {
                    irregular.push(format!("book {b}: text inline after heading"));
                    out.push((b, rest.to_string()));
                } else {
                    let mut j = i + 1;
                    while j < lines.len() && (lines[j].trim().is_empty() || lines[j].starts_with("<!--")) {
                        j += 1;
                    }
                    if j < lines.len() {
                        out.push((b, lines[j].trim().to_string()));
                    }
                }
            }
        }
        i += 1;
    }
    (out, irregular)
}
