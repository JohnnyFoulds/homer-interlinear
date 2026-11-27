//! Token-graph SQLite store (A6): schema plus the reader's queries.
use anyhow::Result;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use ts_rs::TS;

pub const SCHEMA: &str = r#"
PRAGMA journal_mode = OFF;
PRAGMA synchronous = OFF;
CREATE TABLE edition(id TEXT PRIMARY KEY, work TEXT NOT NULL, lang TEXT NOT NULL, label TEXT NOT NULL, source TEXT NOT NULL);
-- line (Greek) or segment (English paragraph starting at Greek line n, ending at end_line)
CREATE TABLE citation_unit(edition TEXT NOT NULL, book INT NOT NULL, n INT NOT NULL, kind TEXT NOT NULL, end_line INT,
  PRIMARY KEY(edition, book, n));
CREATE TABLE token(id TEXT PRIMARY KEY, edition TEXT NOT NULL, book INT NOT NULL, unit INT NOT NULL, pos INT NOT NULL,
  form TEXT NOT NULL, pre TEXT NOT NULL DEFAULT '', post TEXT NOT NULL DEFAULT '', fold TEXT NOT NULL DEFAULT '');
CREATE INDEX token_unit ON token(edition, book, unit, pos);
CREATE TABLE analysis(token_id TEXT NOT NULL, source TEXT NOT NULL, lemma TEXT NOT NULL, postag TEXT NOT NULL,
  relation TEXT, head TEXT, conf REAL NOT NULL, path TEXT, PRIMARY KEY(token_id, source));
CREATE INDEX analysis_lemma ON analysis(lemma);
CREATE TABLE lemma(lemma TEXT PRIMARY KEY, lsj_key TEXT, aut_key TEXT, gloss TEXT, gloss_source TEXT, link_method TEXT);
CREATE TABLE lexicon_entry(source TEXT NOT NULL, key TEXT NOT NULL, headword TEXT NOT NULL, text TEXT NOT NULL,
  PRIMARY KEY(source, key));
CREATE INDEX lexicon_headword ON lexicon_entry(source, headword);
CREATE TABLE alignment(id TEXT PRIMARY KEY, kind TEXT NOT NULL, method TEXT NOT NULL, a_edition TEXT NOT NULL, b_edition TEXT NOT NULL);
CREATE TABLE alignment_link(alignment TEXT NOT NULL, a TEXT NOT NULL, b TEXT NOT NULL, conf REAL NOT NULL);
CREATE INDEX alignment_link_a ON alignment_link(alignment, a);
CREATE INDEX alignment_link_b ON alignment_link(alignment, b);
CREATE TABLE span_annotation(id INTEGER PRIMARY KEY, kind TEXT NOT NULL, start_token TEXT NOT NULL, end_token TEXT NOT NULL, body TEXT NOT NULL);
CREATE INDEX span_start ON span_annotation(start_token);
CREATE TABLE build_meta(k TEXT PRIMARY KEY, v TEXT NOT NULL);
"#;

pub fn create(path: &str) -> Result<Connection> {
    let _ = std::fs::remove_file(path);
    let c = Connection::open(path)?;
    c.execute_batch(SCHEMA)?;
    Ok(c)
}

pub fn tok_id(edition: &str, book: u32, unit: u32, pos: usize) -> String {
    format!("{edition}:{book}.{unit}.{pos}")
}

// ---------- DTOs for the app (types generated with ts-rs) ----------

#[derive(Serialize, TS, Clone, Debug)]
#[ts(export)]
pub struct TokenDto {
    pub id: String,
    pub form: String,
    pub pre: String,
    pub post: String,
    pub lemma: Option<String>,
    pub parse: Option<String>,
    pub gloss: Option<String>,
    pub relation: Option<String>,
    pub conf: Option<f64>,
    /// English words linked to this Greek token (reverse links), for highlighting.
    pub linked: Vec<String>,
}

#[derive(Serialize, TS, Clone, Debug)]
#[ts(export)]
pub struct LineDto {
    pub n: u32,
    pub tokens: Vec<TokenDto>,
}

#[derive(Serialize, TS, Clone, Debug)]
#[ts(export)]
pub struct PassageDto {
    pub edition: String,
    pub book: u32,
    pub lines: Vec<LineDto>,
    pub query_ms: f64,
}

#[derive(Serialize, TS, Clone, Debug)]
#[ts(export)]
pub struct LexDto {
    pub source: String,
    pub headword: String,
    pub text: String,
}

#[derive(Serialize, TS, Clone, Debug)]
#[ts(export)]
pub struct TokenDetailDto {
    pub id: String,
    pub form: String,
    pub lemma: Option<String>,
    pub parse_long: Option<String>,
    pub postag: Option<String>,
    pub gloss: Option<String>,
    pub conf: Option<f64>,
    pub path: Option<String>,
    pub entries: Vec<LexDto>,
    pub lemma_count: u32,
    pub query_ms: f64,
}

#[derive(Serialize, TS, Clone, Debug)]
#[ts(export)]
pub struct EnWordDto {
    pub id: String,
    pub form: String,
    pub pre: String,
    pub post: String,
    /// Greek tokens linked to this English word.
    pub greek: Vec<TokenDto>,
    pub uncertain: bool,
}

#[derive(Serialize, TS, Clone, Debug)]
#[ts(export)]
pub struct SegmentDto {
    pub start: u32,
    pub end: u32,
    pub words: Vec<EnWordDto>,
    /// Greek tokens of the segment that no English word links to.
    pub unlinked: Vec<TokenDto>,
}

#[derive(Serialize, TS, Clone, Debug)]
#[ts(export)]
pub struct ReverseDto {
    pub book: u32,
    pub segments: Vec<SegmentDto>,
    pub method: String,
    pub query_ms: f64,
}

// ---------- queries ----------

pub struct Store {
    pub c: Connection,
}

const LINK_ALIGNMENT: &str = "od1-words-claude";

impl Store {
    pub fn open(path: &str) -> Result<Self> {
        let c = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        Ok(Store { c })
    }

    fn token_rows(&self, edition: &str, book: u32, from: u32, to: u32) -> Result<Vec<(u32, TokenDto)>> {
        let mut st = self.c.prepare_cached(
            "SELECT t.unit, t.id, t.form, t.pre, t.post, a.lemma, a.postag, l.gloss, a.relation, a.conf
             FROM token t
             LEFT JOIN analysis a ON a.token_id = t.id AND a.source = 'best'
             LEFT JOIN lemma l ON l.lemma = a.lemma
             WHERE t.edition = ?1 AND t.book = ?2 AND t.unit BETWEEN ?3 AND ?4
             ORDER BY t.unit, t.pos",
        )?;
        let rows = st.query_map(params![edition, book, from, to], |r| {
            let postag: Option<String> = r.get(6)?;
            Ok((
                r.get::<_, u32>(0)?,
                TokenDto {
                    id: r.get(1)?,
                    form: r.get(2)?,
                    pre: r.get(3)?,
                    post: r.get(4)?,
                    lemma: r.get(5)?,
                    parse: postag.as_deref().map(crate::morph::short),
                    gloss: r.get(7)?,
                    relation: r.get(8)?,
                    conf: r.get(9)?,
                    linked: vec![],
                },
            ))
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn passage(&self, edition: &str, book: u32, from: u32, to: u32) -> Result<PassageDto> {
        let t0 = std::time::Instant::now();
        let mut lines: Vec<LineDto> = Vec::new();
        let mut links = self.c.prepare_cached(
            "SELECT l.a, l.b FROM alignment_link l JOIN token t ON t.id = l.a
             WHERE l.alignment = ?1 AND t.edition = ?2 AND t.book = ?3 AND t.unit BETWEEN ?4 AND ?5",
        )?;
        let mut by_tok: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
        for r in links.query_map(params![LINK_ALIGNMENT, edition, book, from, to], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
            let (a, b) = r?;
            by_tok.entry(a).or_default().push(b);
        }
        for (n, mut tok) in self.token_rows(edition, book, from, to)? {
            tok.linked = by_tok.remove(&tok.id).unwrap_or_default();
            match lines.last_mut() {
                Some(l) if l.n == n => l.tokens.push(tok),
                _ => lines.push(LineDto { n, tokens: vec![tok] }),
            }
        }
        Ok(PassageDto { edition: edition.into(), book, lines, query_ms: t0.elapsed().as_secs_f64() * 1e3 })
    }

    pub fn token(&self, id: &str) -> Result<Option<TokenDetailDto>> {
        let t0 = std::time::Instant::now();
        let row = self
            .c
            .query_row(
                "SELECT t.form, a.lemma, a.postag, l.gloss, a.conf, a.path, l.lsj_key, l.aut_key
                 FROM token t LEFT JOIN analysis a ON a.token_id = t.id AND a.source = 'best'
                 LEFT JOIN lemma l ON l.lemma = a.lemma WHERE t.id = ?1",
                [id],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, Option<String>>(1)?,
                        r.get::<_, Option<String>>(2)?,
                        r.get::<_, Option<String>>(3)?,
                        r.get::<_, Option<f64>>(4)?,
                        r.get::<_, Option<String>>(5)?,
                        r.get::<_, Option<String>>(6)?,
                        r.get::<_, Option<String>>(7)?,
                    ))
                },
            )
            .optional()?;
        let Some((form, lemma, postag, gloss, conf, path, lsj, aut)) = row else { return Ok(None) };
        let mut entries = Vec::new();
        for (src, key) in [("autenrieth", aut), ("lsj", lsj)] {
            if let Some(k) = key {
                if let Some((h, t)) = self
                    .c
                    .query_row("SELECT headword, text FROM lexicon_entry WHERE source=?1 AND key=?2", params![src, k], |r| {
                        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
                    })
                    .optional()?
                {
                    entries.push(LexDto { source: src.into(), headword: h, text: t });
                }
            }
        }
        let lemma_count = match &lemma {
            Some(l) => self.c.query_row("SELECT count(*) FROM analysis WHERE source='best' AND lemma=?1", [l], |r| r.get(0))?,
            None => 0,
        };
        Ok(Some(TokenDetailDto {
            id: id.into(),
            form,
            parse_long: postag.as_deref().map(crate::morph::long),
            postag,
            lemma,
            gloss,
            conf,
            path,
            entries,
            lemma_count,
            query_ms: t0.elapsed().as_secs_f64() * 1e3,
        }))
    }

    /// Token IDs of every occurrence of a lemma (the lemma query of A6).
    pub fn lemma_occurrences(&self, lemma: &str) -> Result<Vec<String>> {
        let mut st = self.c.prepare_cached("SELECT token_id FROM analysis WHERE source='best' AND lemma=?1 ORDER BY token_id")?;
        let v = st.query_map([lemma], |r| r.get(0))?.collect::<Result<Vec<String>, _>>()?;
        Ok(v)
    }

    /// Reverse interlinear: Murray English segments overlapping Greek lines from..to, each word
    /// with the Greek tokens linked to it.
    pub fn reverse(&self, book: u32, from: u32, to: u32, method: &str) -> Result<ReverseDto> {
        let t0 = std::time::Instant::now();
        let alignment = format!("od1-words-{method}");
        let mut segs = self.c.prepare_cached(
            "SELECT n, end_line FROM citation_unit WHERE edition='murray-od-en' AND book=?1 AND end_line >= ?2 AND n <= ?3 ORDER BY n",
        )?;
        let seg_rows: Vec<(u32, u32)> =
            segs.query_map(params![book, from, to], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?;
        let mut out = Vec::new();
        let mut gl = self.c.prepare_cached(
            "SELECT b, a, conf FROM alignment_link WHERE alignment=?1 AND b BETWEEN ?2 AND ?3",
        )?;
        for (start, end) in seg_rows {
            let greek = self.token_rows("murray-od", book, start, end)?;
            let gmap: std::collections::HashMap<String, TokenDto> =
                greek.iter().map(|(_, t)| (t.id.clone(), t.clone())).collect();
            let mut used = std::collections::HashSet::new();
            let mut words = Vec::new();
            let mut st = self.c.prepare_cached(
                "SELECT id, form, pre, post FROM token WHERE edition='murray-od-en' AND book=?1 AND unit=?2 ORDER BY pos",
            )?;
            let en: Vec<(String, String, String, String)> = st
                .query_map(params![book, start], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
                .collect::<Result<_, _>>()?;
            let (lo, hi) = (format!("murray-od-en:{book}.{start}."), format!("murray-od-en:{book}.{start}.~"));
            let mut by_en: std::collections::HashMap<String, Vec<(String, f64)>> = std::collections::HashMap::new();
            for r in gl.query_map(params![alignment, lo, hi], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, f64>(2)?)))? {
                let (b, a, c) = r?;
                by_en.entry(b).or_default().push((a, c));
            }
            for (id, form, pre, post) in en {
                let links = by_en.remove(&id).unwrap_or_default();
                let uncertain = links.iter().any(|(_, c)| *c < 0.7);
                let mut g: Vec<TokenDto> = links.iter().filter_map(|(a, _)| gmap.get(a).cloned()).collect();
                g.sort_by_key(|t| greek.iter().position(|(_, x)| x.id == t.id));
                for t in &g {
                    used.insert(t.id.clone());
                }
                words.push(EnWordDto { id, form, pre, post, greek: g, uncertain });
            }
            let unlinked = greek.iter().filter(|(_, t)| !used.contains(&t.id)).map(|(_, t)| t.clone()).collect();
            out.push(SegmentDto { start, end, words, unlinked });
        }
        Ok(ReverseDto { book, segments: out, method: method.into(), query_ms: t0.elapsed().as_secs_f64() * 1e3 })
    }
}
