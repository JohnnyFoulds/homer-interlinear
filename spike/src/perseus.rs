//! Perseus importers: TEI text, AGDT treebank, LSJ and Autenrieth (all CC BY-SA).
use crate::greek;
use anyhow::Result;
use quick_xml::events::Event;
use quick_xml::reader::Reader;
use std::collections::BTreeMap;

/// One TEI verse line.
#[derive(Debug, Clone)]
pub struct TeiLine {
    pub book: u32,
    pub line: u32,
    pub text: String,
    /// A `<milestone unit="para"/>` starts this line.
    pub para: bool,
}

fn attr(e: &quick_xml::events::BytesStart, name: &[u8]) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| a.key.as_ref() == name)
        .map(|a| a.unescape_value().map(|v| v.into_owned()).unwrap_or_default())
}

/// Read every `<l>` of a Perseus TEI poem, books given by `<div subtype="book" n=..>`.
pub fn read_tei(path: &str) -> Result<Vec<TeiLine>> {
    let mut r = Reader::from_file(path)?;
    let mut buf = Vec::new();
    let mut out = Vec::new();
    let mut book = 0u32;
    let mut cur: Option<TeiLine> = None;
    let mut skip_depth = 0; // inside <note> etc.
    loop {
        match r.read_event_into(&mut buf)? {
            Event::Start(e) => match e.name().as_ref() {
                b"div" => {
                    if attr(&e, b"subtype").map_or(false, |v| v.eq_ignore_ascii_case("book")) {
                        book = attr(&e, b"n").and_then(|n| n.parse().ok()).unwrap_or(0);
                    }
                }
                b"l" => {
                    let n = attr(&e, b"n").unwrap_or_default();
                    let line = n.trim_end_matches(|c: char| !c.is_ascii_digit()).parse().unwrap_or(0);
                    cur = Some(TeiLine { book, line, text: String::new(), para: false });
                }
                b"note" | b"bibl" => skip_depth += 1,
                _ => {}
            },
            Event::Empty(e) => {
                if e.name().as_ref() == b"milestone" && attr(&e, b"unit").as_deref() == Some("para") {
                    if let Some(c) = cur.as_mut() {
                        c.para = true;
                    }
                }
            }
            Event::Text(t) => {
                if skip_depth == 0 {
                    if let Some(c) = cur.as_mut() {
                        c.text.push_str(&t.unescape()?);
                    }
                }
            }
            Event::End(e) => match e.name().as_ref() {
                b"l" => {
                    if let Some(mut c) = cur.take() {
                        c.text = c.text.split_whitespace().collect::<Vec<_>>().join(" ");
                        out.push(c);
                    }
                }
                b"note" | b"bibl" => skip_depth -= 1,
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(out)
}

/// Split a TEI line into word forms (punctuation dropped, apostrophes normalised).
pub fn tei_words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| greek::normalize(w.trim_matches(|c: char| ",.·;:;—–!?“”‘()[]\u{0387}\"".contains(c))))
        .filter(|w| !w.is_empty() && !greek::is_punct(w))
        .collect()
}

#[derive(Debug, Clone)]
pub struct TbWord {
    pub sentence: String,
    pub id: u32,
    pub form: String,
    pub lemma: String,
    pub postag: String,
    pub head: u32,
    pub relation: String,
    pub book: u32,
    pub line: u32,
}

/// Read AGDT words for the given books. Punctuation is skipped. Words with no `cite`
/// inherit the previous word's line.
pub fn read_treebank(path: &str, books: &[u32]) -> Result<Vec<TbWord>> {
    let mut r = Reader::from_file(path)?;
    let mut buf = Vec::new();
    let mut out = Vec::new();
    let mut sentence = String::new();
    let (mut lb, mut ll) = (0u32, 0u32);
    loop {
        match r.read_event_into(&mut buf)? {
            Event::Start(e) if e.name().as_ref() == b"sentence" => {
                sentence = attr(&e, b"id").unwrap_or_default();
            }
            Event::Empty(e) if e.name().as_ref() == b"word" => {
                let postag = attr(&e, b"postag").unwrap_or_default();
                let form = attr(&e, b"form").unwrap_or_default();
                let cite = attr(&e, b"cite").unwrap_or_default();
                if let Some(bl) = cite.rsplit(':').next().filter(|_| !cite.is_empty()) {
                    let mut it = bl.split('.');
                    lb = it.next().and_then(|x| x.parse().ok()).unwrap_or(lb);
                    ll = it.next().and_then(|x| x.trim_end_matches(|c: char| !c.is_ascii_digit()).parse().ok()).unwrap_or(ll);
                }
                if postag.starts_with('u') || greek::is_punct(&form) || !books.contains(&lb) {
                    continue;
                }
                out.push(TbWord {
                    sentence: sentence.clone(),
                    id: attr(&e, b"id").and_then(|x| x.parse().ok()).unwrap_or(0),
                    form: greek::normalize(&form),
                    lemma: attr(&e, b"lemma").map(|l| greek::normalize(&l)).unwrap_or_default(),
                    postag,
                    head: attr(&e, b"head").and_then(|x| x.parse().ok()).unwrap_or(0),
                    relation: attr(&e, b"relation").unwrap_or_default(),
                    book: lb,
                    line: ll,
                });
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(out)
}

#[derive(Debug, Clone)]
pub struct LexEntry {
    pub key_beta: String,
    pub headword: String,
    /// Plain text of the entry, Greek converted from Beta Code.
    pub text: String,
    /// First `<gloss>` or first `<tr>` if present.
    pub gloss: Option<String>,
}

/// Read LSJ or Autenrieth TEI `entryFree` elements. `<foreign lang="greek">`, `<orth>` and
/// other Greek-language elements hold Beta Code, converted here.
pub fn read_lexicon(path: &str) -> Result<Vec<LexEntry>> {
    let mut r = Reader::from_file(path)?;
    let mut buf = Vec::new();
    let mut out = Vec::new();
    let mut cur: Option<LexEntry> = None;
    let mut greek_depth: Vec<bool> = Vec::new();
    let mut in_gloss = 0;
    let mut gloss_buf = String::new();
    loop {
        match r.read_event_into(&mut buf)? {
            Event::Start(e) => {
                let name = e.name().as_ref().to_vec();
                if name == b"entryFree" {
                    let key = attr(&e, b"key").unwrap_or_default();
                    cur = Some(LexEntry {
                        headword: greek::beta_to_unicode(&key),
                        key_beta: key,
                        text: String::new(),
                        gloss: None,
                    });
                    greek_depth.clear();
                }
                let is_greek = attr(&e, b"lang").as_deref() == Some("greek")
                    || greek_depth.last().copied().unwrap_or(false);
                greek_depth.push(is_greek);
                if (name == b"gloss" || name == b"tr") && cur.as_ref().map_or(false, |c| c.gloss.is_none()) {
                    in_gloss += 1;
                    gloss_buf.clear();
                }
            }
            Event::End(e) => {
                let name = e.name().as_ref().to_vec();
                greek_depth.pop();
                if (name == b"gloss" || name == b"tr") && in_gloss > 0 {
                    in_gloss -= 1;
                    if let Some(c) = cur.as_mut() {
                        let g = gloss_buf.trim().trim_end_matches([',', ';', ':']).trim().to_string();
                        if !g.is_empty() && c.gloss.is_none() {
                            c.gloss = Some(g);
                        }
                    }
                }
                if name == b"entryFree" {
                    if let Some(mut c) = cur.take() {
                        c.text = c.text.split_whitespace().collect::<Vec<_>>().join(" ");
                        out.push(c);
                    }
                }
            }
            Event::Text(t) => {
                if let Some(c) = cur.as_mut() {
                    let raw = t.unescape()?.into_owned();
                    let s = if greek_depth.last().copied().unwrap_or(false) {
                        greek::beta_to_unicode(&raw)
                    } else {
                        raw
                    };
                    if in_gloss > 0 {
                        gloss_buf.push_str(&s);
                    }
                    c.text.push_str(&s);
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(out)
}

/// Book → lines map helper.
pub fn by_book(lines: &[TeiLine]) -> BTreeMap<(u32, u32), &TeiLine> {
    lines.iter().map(|l| ((l.book, l.line), l)).collect()
}
