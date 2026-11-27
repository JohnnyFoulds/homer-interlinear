//! Greek text utilities: normalisation, accent folding, Beta Code.
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

/// The one apostrophe we use everywhere (MODIFIER LETTER APOSTROPHE).
pub const APOS: char = '\u{02BC}';

/// NFC plus apostrophe unification. Treebank elision marks (combining
/// U+0313 / U+0315 after the last letter, or a final U+1FBD / U+2019) become U+02BC.
pub fn normalize(s: &str) -> String {
    let d: String = s.nfd().collect();
    let chars: Vec<char> = d.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        let last = i + 1 == chars.len();
        match c {
            '\u{2019}' | '\'' | '\u{1FBD}' | '\u{1FBF}' | '\u{02BC}' => out.push(APOS),
            // combining comma above at the very end = elision mark in the treebank
            // final combining comma = treebank elision mark, unless it is a smooth breathing
            // on a vowel (οὐ): elision follows a consonant or an accent mark
            '\u{0313}' | '\u{0315}' if last && i > 0 && is_elision_host(chars[i - 1]) => out.push(APOS),
            _ => out.push(c),
        }
    }
    out.nfc().collect()
}

fn is_elision_host(prev: char) -> bool {
    is_combining_mark(prev) && prev != '\u{0313}' && prev != '\u{0314}'
        || (prev.is_alphabetic() && !"αεηιουωρΑΕΗΙΟΥΩΡ".contains(prev))
}

/// Accent-, breathing-, case- and elision-insensitive key for comparisons.
pub fn fold(s: &str) -> String {
    s.nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(|c| c.to_lowercase())
        .map(|c| if c == 'ς' { 'σ' } else { c })
        .filter(|c| c.is_alphabetic() && *c != APOS)
        .collect()
}

/// True if the token is Greek punctuation only.
pub fn is_punct(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| ",.·;:;—–!?“”‘’()[]\u{0387}\u{037E}".contains(c))
}

/// Levenshtein distance on chars.
pub fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0; b.len() + 1];
    for i in 1..=a.len() {
        cur[0] = i;
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

/// Beta Code (Perseus TLG style, lower case with `*` for capitals) to NFC Unicode.
/// Homograph digits are stripped.
pub fn beta_to_unicode(beta: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = beta.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '*' {
            // capital: diacritics come before the letter
            i += 1;
            let mut marks = String::new();
            while i < chars.len() && is_beta_mark(chars[i]) {
                marks.push(chars[i]);
                i += 1;
            }
            if i < chars.len() {
                if let Some(l) = beta_letter(chars[i].to_ascii_lowercase()) {
                    out.extend(l.to_uppercase());
                } else {
                    out.push(chars[i]);
                }
                i += 1;
            }
            for m in marks.chars() {
                if let Some(cm) = beta_combining(m) {
                    out.push(cm);
                }
            }
            continue;
        }
        if c.is_ascii_digit() {
            i += 1;
            continue;
        }
        if let Some(cm) = beta_combining(c) {
            out.push(cm);
        } else if c == 's' {
            let next_is_letter = chars.get(i + 1).map_or(false, |n| n.is_ascii_alphabetic());
            out.push(if next_is_letter { 'σ' } else { 'ς' });
        } else if let Some(l) = beta_letter(c.to_ascii_lowercase()) {
            out.push(l);
        } else if c == '\'' {
            out.push(APOS);
        } else if c == '-' || c == '_' || c == '^' {
            // hyphen in prefixes; vowel length marks (_ ^) are dropped
        } else {
            out.push(c);
        }
        i += 1;
    }
    // canonical ordering of combining marks then compose
    out.nfd().collect::<String>().nfc().collect()
}

fn is_beta_mark(c: char) -> bool {
    matches!(c, ')' | '(' | '/' | '\\' | '=' | '+' | '|')
}

fn beta_combining(c: char) -> Option<char> {
    Some(match c {
        ')' => '\u{0313}',
        '(' => '\u{0314}',
        '/' => '\u{0301}',
        '\\' => '\u{0300}',
        '=' => '\u{0342}',
        '+' => '\u{0308}',
        '|' => '\u{0345}',
        _ => return None,
    })
}

fn beta_letter(c: char) -> Option<char> {
    Some(match c {
        'a' => 'α', 'b' => 'β', 'g' => 'γ', 'd' => 'δ', 'e' => 'ε', 'z' => 'ζ',
        'h' => 'η', 'q' => 'θ', 'i' => 'ι', 'k' => 'κ', 'l' => 'λ', 'm' => 'μ',
        'n' => 'ν', 'c' => 'ξ', 'o' => 'ο', 'p' => 'π', 'r' => 'ρ', 's' => 'σ',
        't' => 'τ', 'u' => 'υ', 'f' => 'φ', 'x' => 'χ', 'y' => 'ψ', 'w' => 'ω',
        'v' => 'ϝ',
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn beta() {
        assert_eq!(beta_to_unicode("a)gaphto/s"), "ἀγαπητός");
        assert_eq!(beta_to_unicode("*)odusseu/s"), "Ὀδυσσεύς");
        assert_eq!(beta_to_unicode("mh=nis"), "μῆνις");
        assert_eq!(beta_to_unicode("qea/1"), "θεά");
        assert_eq!(beta_to_unicode("w)|dh/"), "ᾠδή");
    }
    #[test]
    fn folding() {
        assert_eq!(fold("Ἄνδρα"), "ανδρα");
        assert_eq!(fold(&normalize("ἄλγἐ")), fold("ἄλγεʼ"));
        assert_eq!(normalize("μυρί̓"), "μυρίʼ");
        assert_eq!(normalize("οὐ"), "οὐ");
        assert_eq!(normalize("δ̓"), "δʼ");
    }
}
