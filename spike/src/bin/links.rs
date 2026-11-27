//! Word-link tooling for A1.
//!   links export            write per-segment input files to build/links/input/
//!   links eval GOLD PRED..  precision / recall / flag rate of PRED files against GOLD
//!   links import NAME DIR   load a directory of link JSON files into build/spike.sqlite
//!
//! Link file format (one per segment, JSON):
//!   {"segment": 11, "links": [{"g": ["11.3"], "e": [4, 5], "conf": 0.9}, ...]}
//! `g` are Greek token refs "line.pos" (murray-od book 1), `e` English word positions in the
//! segment. A link group means every g is linked to every e. conf < 0.7 = flagged uncertain.
use anyhow::{Context, Result};
use rusqlite::{params, Connection};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
struct LinkFile {
    segment: u32,
    links: Vec<Group>,
}
#[derive(Deserialize)]
struct Group {
    g: Vec<String>,
    e: Vec<u32>,
    #[serde(default = "one")]
    conf: f64,
}
fn one() -> f64 {
    1.0
}

const SEGMENTS: &[u32] = &[1, 11, 22, 32, 44, 63, 80, 96];

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let build = std::env::var("SPIKE_BUILD").unwrap_or("build".into());
    let db = format!("{build}/spike.sqlite");
    match args.get(1).map(String::as_str) {
        Some("export") => export(&db, &format!("{build}/links/input")),
        Some("eval") => eval(&args[2], &args[3..]),
        Some("import") => import(&db, &args[2], &args[3]),
        Some("corpus") => corpus(&format!("{build}/aligner")),
        _ => {
            eprintln!("usage: links export | eval GOLD_DIR PRED_DIR.. | import NAME DIR");
            Ok(())
        }
    }
}

fn export(db: &str, dir: &str) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let c = Connection::open(db)?;
    for &s in SEGMENTS {
        let end: u32 = c.query_row(
            "SELECT end_line FROM citation_unit WHERE edition='murray-od-en' AND book=1 AND n=?1",
            [s],
            |r| r.get(0),
        )?;
        let mut out = format!("# Odyssey 1, segment starting at line {s}, Greek lines {s}-{end}\n\nGREEK (ref | form | lemma | parse | gloss)\n");
        let mut st = c.prepare(
            "SELECT t.unit, t.pos, t.pre || t.form || t.post, a.lemma, a.postag, l.gloss FROM token t
             LEFT JOIN analysis a ON a.token_id=t.id AND a.source='best' LEFT JOIN lemma l ON l.lemma=a.lemma
             WHERE t.edition='murray-od' AND t.book=1 AND t.unit BETWEEN ?1 AND ?2 ORDER BY t.unit, t.pos",
        )?;
        let mut last = 0;
        for r in st.query_map([s, end], |r| {
            Ok((r.get::<_, u32>(0)?, r.get::<_, u32>(1)?, r.get::<_, String>(2)?, r.get::<_, Option<String>>(3)?,
                r.get::<_, Option<String>>(4)?, r.get::<_, Option<String>>(5)?))
        })? {
            let (u, p, f, l, pt, g) = r?;
            if u != last {
                out.push_str(&format!("-- line {u}\n"));
                last = u;
            }
            out.push_str(&format!(
                "{u}.{p} | {f} | {} | {} | {}\n",
                l.unwrap_or_default(),
                pt.as_deref().map(spike::morph::short).unwrap_or_default(),
                g.unwrap_or_default()
            ));
        }
        out.push_str("\nENGLISH (pos word)\n");
        let mut st = c.prepare("SELECT pos, pre || form || post FROM token WHERE edition='murray-od-en' AND book=1 AND unit=?1 ORDER BY pos")?;
        for r in st.query_map([s], |r| Ok((r.get::<_, u32>(0)?, r.get::<_, String>(1)?)))? {
            let (p, f) = r?;
            out.push_str(&format!("{p} {f}\n"));
        }
        std::fs::write(format!("{dir}/seg-{s:03}.txt"), out)?;
    }
    println!("wrote {} segment files to {dir}", SEGMENTS.len());
    Ok(())
}

fn read_dir(dir: &str) -> Result<BTreeMap<u32, LinkFile>> {
    let mut m = BTreeMap::new();
    for e in std::fs::read_dir(dir).with_context(|| dir.to_string())? {
        let p = e?.path();
        if p.extension().map_or(false, |x| x == "json") {
            let f: LinkFile = serde_json::from_str(&std::fs::read_to_string(&p)?).with_context(|| p.display().to_string())?;
            m.insert(f.segment, f);
        }
    }
    Ok(m)
}

fn pairs(f: &LinkFile) -> (BTreeSet<(String, u32)>, BTreeSet<(String, u32)>) {
    let mut all = BTreeSet::new();
    let mut flagged = BTreeSet::new();
    for g in &f.links {
        for a in &g.g {
            for &b in &g.e {
                all.insert((a.clone(), b));
                if g.conf < 0.7 {
                    flagged.insert((a.clone(), b));
                }
            }
        }
    }
    (all, flagged)
}

fn eval(gold_dir: &str, preds: &[String]) -> Result<()> {
    let gold = read_dir(gold_dir)?;
    for pd in preds {
        let pred = read_dir(pd)?;
        let (mut tp, mut np, mut ng, mut nf, mut tp_unflagged, mut n_unflagged) = (0, 0, 0, 0, 0, 0);
        for (s, gf) in &gold {
            let Some(pf) = pred.get(s) else { continue };
            let (g, _) = pairs(gf);
            let (p, fl) = pairs(pf);
            tp += p.intersection(&g).count();
            np += p.len();
            ng += g.len();
            nf += fl.len();
            let unfl: BTreeSet<_> = p.difference(&fl).cloned().collect();
            tp_unflagged += unfl.intersection(&g).count();
            n_unflagged += unfl.len();
        }
        let all_links: usize = pred.values().map(|f| pairs(f).0.len()).sum();
        let all_flag: usize = pred.values().map(|f| pairs(f).1.len()).sum();
        println!(
            "{pd}: gold segments {} | precision {:.3} recall {:.3} f1 {:.3} | flagged on gold {:.3} | precision of unflagged {:.3} | whole run: {} links, {:.3} flagged",
            gold.len(),
            tp as f64 / np.max(1) as f64,
            tp as f64 / ng.max(1) as f64,
            2.0 * tp as f64 / (np + ng).max(1) as f64,
            nf as f64 / np.max(1) as f64,
            tp_unflagged as f64 / n_unflagged.max(1) as f64,
            all_links,
            all_flag as f64 / all_links.max(1) as f64
        );
    }
    Ok(())
}

fn import(db: &str, name: &str, dir: &str) -> Result<()> {
    let files = read_dir(dir)?;
    let c = Connection::open(db)?;
    let al = format!("od1-words-{name}");
    c.execute("DELETE FROM alignment_link WHERE alignment=?1", [&al])?;
    c.execute("INSERT OR REPLACE INTO alignment VALUES (?1,'word',?2,'murray-od','murray-od-en')", params![al, name])?;
    let mut n = 0;
    for f in files.values() {
        for g in &f.links {
            for a in &g.g {
                for &b in &g.e {
                    c.execute(
                        "INSERT INTO alignment_link VALUES (?1,?2,?3,?4)",
                        params![al, format!("murray-od:1.{a}"), format!("murray-od-en:1.{}.{b}", f.segment), g.conf],
                    )?;
                    n += 1;
                }
            }
        }
    }
    println!("imported {n} links as {al}");
    Ok(())
}

/// Parallel corpus for the local aligner: every Odyssey segment (24 books), Greek side as
/// treebank lemmas via a folded-form index (surface fold when unknown), English lower-cased.
/// Writes od.grc, od.en (one segment per line) and od.idx (book, segment start, Greek refs).
fn corpus(dir: &str) -> Result<()> {
    use spike::{greek, loeb, perseus};
    use std::collections::HashMap;
    std::fs::create_dir_all(dir)?;
    let d = std::env::var("HOMER_DATA").unwrap_or("data".into());
    let tb = perseus::read_treebank(&format!("{d}/perseus/treebank/odyssey.tb.xml"), &(1..=24).collect::<Vec<_>>())?;
    let mut counts: HashMap<String, HashMap<String, u32>> = HashMap::new();
    for w in &tb {
        let l = w.lemma.trim_end_matches(|c: char| c.is_ascii_digit());
        if !l.is_empty() {
            *counts.entry(greek::fold(&w.form)).or_default().entry(greek::fold(l)).or_default() += 1;
        }
    }
    let index: HashMap<String, String> =
        counts.into_iter().map(|(f, m)| (f, m.into_iter().max_by_key(|x| x.1).unwrap().0)).collect();
    let tei = perseus::read_tei(&format!("{d}/perseus/text/odyssey.perseus-grc2.xml"))?;
    let mut gk = Vec::new();
    let mut en = Vec::new();
    for f in ["ODYSSEY1HOMERGRK", "ODYSSEY2HOMERGRK"] {
        gk.extend(loeb::odyssey_greek_books(&std::fs::read_to_string(format!("{d}/{f}.md"))?).0);
    }
    for f in ["ODYSSEY1HOMER", "ODYSSEY2HOMER"] {
        en.extend(loeb::english_books(&std::fs::read_to_string(format!("{d}/{f}.md"))?).0);
    }
    let (mut og, mut oe, mut oi) = (String::new(), String::new(), String::new());
    let mut n = 0;
    for (b, raw) in &gk {
        let expect = tei.iter().filter(|l| l.book == *b).count() as u32;
        let (gu, _) = loeb::parse_greek(raw, expect)?;
        let Some((_, er)) = en.iter().find(|x| x.0 == *b) else { continue };
        let (eu, _) = loeb::parse_english(er, expect)?;
        for (k, s) in eu.iter().enumerate() {
            let end = eu.get(k + 1).map_or(expect, |x| x.n - 1);
            let mut gw = Vec::new();
            let mut refs = Vec::new();
            for u in gu.iter().filter(|u| u.n >= s.n && u.n <= end) {
                for (i, t) in u.toks.iter().enumerate() {
                    let f = greek::fold(&t.form);
                    gw.push(index.get(&f).cloned().unwrap_or(f));
                    refs.push(format!("{}.{}", u.n, i + 1));
                }
            }
            let ew: Vec<String> = s.toks.iter().map(|t| t.form.to_lowercase()).collect();
            if gw.is_empty() || ew.is_empty() {
                continue;
            }
            og.push_str(&gw.join(" "));
            og.push('\n');
            oe.push_str(&ew.join(" "));
            oe.push('\n');
            oi.push_str(&format!("{b}\t{}\t{}\n", s.n, refs.join(" ")));
            n += 1;
        }
    }
    std::fs::write(format!("{dir}/od.grc"), og)?;
    std::fs::write(format!("{dir}/od.en"), oe)?;
    std::fs::write(format!("{dir}/od.idx"), oi)?;
    println!("{n} segment pairs written to {dir}");
    Ok(())
}
