//! spike build: sources -> build/spike.sqlite plus JSON reports in build/reports/.
//! Usage: cargo run -p spike --release --bin spike_build
use anyhow::Result;
use rusqlite::{params, Connection};
use serde_json::json;
use spike::{align, greek, loeb, perseus, store};
use std::collections::{BTreeMap, HashMap};
use std::time::Instant;

struct Slice {
    work: &'static str, // od | il
    book: u32,
    report_to: u32, // lines counted for the pass line (100 / 60)
}

fn main() -> Result<()> {
    let d = std::env::var("HOMER_DATA").unwrap_or("data".into());
    let out_dir = std::env::var("SPIKE_BUILD").unwrap_or("build".into());
    std::fs::create_dir_all(format!("{out_dir}/reports"))?;
    let t_all = Instant::now();
    let db = format!("{out_dir}/spike.sqlite");
    let mut c = store::create(&db)?;
    let tx = c.transaction()?;
    let mut timings = BTreeMap::new();
    let mut report = serde_json::Map::new();

    for (id, work, lang, label, src) in [
        ("murray-od", "od", "grc", "Murray (Loeb 1919), Greek", "local Loeb export"),
        ("murray-od-en", "od", "en", "Murray (Loeb 1919), English", "local Loeb export"),
        ("murray-il", "il", "grc", "Murray (Loeb 1924), Greek", "local Loeb export"),
        ("perseus-od", "od", "grc", "Perseus grc2 (Murray)", "Perseus CC BY-SA"),
        ("perseus-il", "il", "grc", "Perseus grc2 (Monro-Allen)", "Perseus CC BY-SA"),
        ("agdt-od", "od", "grc", "AGDT 2.1 treebank (grc1)", "Perseus CC BY-SA"),
        ("agdt-il", "il", "grc", "AGDT 2.1 treebank (grc1)", "Perseus CC BY-SA"),
    ] {
        tx.execute("INSERT INTO edition VALUES (?1,?2,?3,?4,?5)", params![id, work, lang, label, src])?;
    }

    // ---- A4: Murray Greek ----
    let t = Instant::now();
    let od_md = std::fs::read_to_string(format!("{d}/ODYSSEY1HOMERGRK.md"))?;
    let (od_books, _) = loeb::odyssey_greek_books(&od_md);
    let od1_raw = &od_books.iter().find(|b| b.0 == 1).unwrap().1;
    let (od1, od1_rep) = loeb::parse_greek(od1_raw, 444)?;
    let il_md = std::fs::read_to_string(format!("{d}/ILIAD1HOMERGRK.md"))?;
    let il1_raw = loeb::book_text(&il_md, "# ΙΛΙΑΔΟΣ Α")?;
    let (il1, il1_rep) = loeb::parse_greek(&il1_raw, 611)?;
    for (ed, units) in [("murray-od", &od1), ("murray-il", &il1)] {
        insert_greek(&tx, ed, 1, units)?;
    }
    let en_md = std::fs::read_to_string(format!("{d}/ODYSSEY1HOMER.md"))?;
    let (en_books, _) = loeb::english_books(&en_md);
    let (en1, en1_rep) = loeb::parse_english(&en_books.iter().find(|b| b.0 == 1).unwrap().1, 444)?;
    insert_english(&tx, 1, &en1, 444)?;
    timings.insert("murray_parse_ms", t.elapsed().as_millis());
    report.insert(
        "A4".into(),
        json!({
            "od1_greek": {"lines": od1_rep.units, "tokens": od1_rep.tokens, "footnote_digits": od1_rep.footnotes, "roundtrip": od1_rep.roundtrip_ok, "problems": od1_rep.problems},
            "il1_greek": {"lines": il1_rep.units, "tokens": il1_rep.tokens, "footnote_digits": il1_rep.footnotes, "roundtrip": il1_rep.roundtrip_ok, "problems": il1_rep.problems},
            "od1_english": {"segments": en1_rep.units, "tokens": en1_rep.tokens, "footnote_digits": en1_rep.footnotes, "roundtrip": en1_rep.roundtrip_ok, "problems": en1_rep.problems},
        }),
    );

    // ---- A7: segment boundaries ----
    let tei_od = perseus::read_tei(&format!("{d}/perseus/text/odyssey.perseus-grc2.xml"))?;
    let tei_il = perseus::read_tei(&format!("{d}/perseus/text/iliad.perseus-grc2.xml"))?;
    let mut seg_checks = Vec::new();
    for w in en1.windows(1) {
        let s = w[0].n;
        let prev_end = if s == 1 {
            "start".to_string()
        } else {
            od1.iter().find(|u| u.n == s - 1).and_then(|u| u.toks.last()).map(|t| t.post.clone()).unwrap_or_default()
        };
        let sentence_end = s == 1 || prev_end.contains(['.', ';', ';', '·', '!', '”', '’']);
        let para = s == 1 || tei_od.iter().any(|l| l.book == 1 && l.line == s && l.para);
        seg_checks.push(json!({"start": s, "greek_line_exists": od1.iter().any(|u| u.n == s), "prev_line_ends_sentence": sentence_end, "perseus_para": para}));
    }
    let slice_segs: Vec<&serde_json::Value> = seg_checks.iter().filter(|v| v["start"].as_u64().unwrap() <= 100).collect();
    report.insert("A7".into(), json!({
        "segments_book": seg_checks.len(),
        "segments_all_ok": seg_checks.iter().all(|v| v["greek_line_exists"].as_bool().unwrap() && v["prev_line_ends_sentence"].as_bool().unwrap()),
        "segments_at_perseus_para": seg_checks.iter().filter(|v| v["perseus_para"].as_bool().unwrap()).count(),
        "slice": slice_segs,
        "all": seg_checks,
    }));

    // ---- Perseus TEI as editions ----
    let t = Instant::now();
    let mut tei_words: HashMap<(&str, u32, u32), Vec<String>> = HashMap::new();
    for (ed, tei) in [("perseus-od", &tei_od), ("perseus-il", &tei_il)] {
        for l in tei.iter().filter(|l| l.book == 1) {
            let ws = perseus::tei_words(&l.text);
            for (i, w) in ws.iter().enumerate() {
                tx.execute(
                    "INSERT INTO token(id,edition,book,unit,pos,form,fold) VALUES (?1,?2,1,?3,?4,?5,?6)",
                    params![store::tok_id(ed, 1, l.line, i + 1), ed, l.line, i + 1, w, greek::fold(w)],
                )?;
            }
            tx.execute("INSERT INTO citation_unit VALUES (?1,1,?2,'line',NULL)", params![ed, l.line])?;
            tei_words.insert((ed, 1, l.line), ws);
        }
    }
    timings.insert("perseus_tei_ms", t.elapsed().as_millis());

    // ---- Treebank ----
    let t = Instant::now();
    let tb_od = perseus::read_treebank(&format!("{d}/perseus/treebank/odyssey.tb.xml"), &[1])?;
    let tb_il = perseus::read_treebank(&format!("{d}/perseus/treebank/iliad.tb.xml"), &[1])?;
    timings.insert("treebank_read_ms", t.elapsed().as_millis());
    let mut tb_by_line: HashMap<(&str, u32), Vec<(String, &perseus::TbWord)>> = HashMap::new();
    for (ed, tb) in [("agdt-od", &tb_od), ("agdt-il", &tb_il)] {
        let mut pos_in_line: HashMap<u32, usize> = HashMap::new();
        for w in tb.iter() {
            let p = pos_in_line.entry(w.line).or_insert(0);
            *p += 1;
            let id = store::tok_id(ed, w.book, w.line, *p);
            tx.execute(
                "INSERT INTO token(id,edition,book,unit,pos,form,fold) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![id, ed, w.book, w.line, *p, w.form, greek::fold(&w.form)],
            )?;
            tx.execute(
                "INSERT INTO analysis VALUES (?1,'agdt',?2,?3,?4,?5,1.0,'agdt')",
                params![id, strip_digits(&w.lemma), w.postag, w.relation, format!("{}#{}", w.sentence, w.head)],
            )?;
            tb_by_line.entry((ed, w.line)).or_default().push((id, w));
        }
    }

    // ---- A2: two-hop projection ----
    // Both hops align whole-book word streams (treebank line cites are sometimes off by one,
    // so per-line alignment loses words).
    let t = Instant::now();
    let mut proj_report = serde_json::Map::new();
    for (work, murray_units, report_to, tb) in [("od", &od1, 100u32, &tb_od), ("il", &il1, 60u32, &tb_il)] {
        let (agdt, pers, mur) = (format!("agdt-{work}"), format!("perseus-{work}"), format!("murray-{work}"));
        let (al1, al2) = (format!("{work}1-agdt-perseus"), format!("{work}1-perseus-murray"));
        tx.execute("INSERT INTO alignment VALUES (?1,'token','nw-fold-book',?2,?3)", params![al1, agdt, pers])?;
        tx.execute("INSERT INTO alignment VALUES (?1,'token','nw-fold-book',?2,?3)", params![al2, pers, mur])?;
        // streams
        let mut tb_ids = Vec::new();
        let mut pos_in_line: HashMap<u32, usize> = HashMap::new();
        for w in tb.iter() {
            let p = pos_in_line.entry(w.line).or_insert(0);
            *p += 1;
            tb_ids.push(store::tok_id(&agdt, 1, w.line, *p));
        }
        let tb_fold: Vec<String> = tb.iter().map(|w| greek::fold(&w.form)).collect();
        let mut pers_ids = Vec::new();
        let mut pers_fold = Vec::new();
        let tei = if work == "od" { &tei_od } else { &tei_il };
        for l in tei.iter().filter(|l| l.book == 1) {
            for (i, w) in tei_words[&(pers.as_str(), 1, l.line)].iter().enumerate() {
                pers_ids.push(store::tok_id(&pers, 1, l.line, i + 1));
                pers_fold.push(greek::fold(w));
            }
        }
        let mut mur_ids = Vec::new();
        let mut mur_line = Vec::new();
        let mut mur_fold = Vec::new();
        for u in murray_units.iter() {
            for (i, t) in u.toks.iter().enumerate() {
                mur_ids.push(store::tok_id(&mur, 1, u.n, i + 1));
                mur_line.push(u.n);
                mur_fold.push(greek::fold(&t.form));
            }
        }
        let h1 = align::align(&tb_fold, &pers_fold);
        let mut pers_an: HashMap<usize, (&perseus::TbWord, f64)> = HashMap::new();
        for p in &h1 {
            tx.execute("INSERT INTO alignment_link VALUES (?1,?2,?3,?4)", params![al1, tb_ids[p.a], pers_ids[p.b], p.conf])?;
            let w = &tb[p.a];
            pers_an.insert(p.b, (w, p.conf));
            tx.execute(
                "INSERT INTO analysis VALUES (?1,'best',?2,?3,?4,NULL,?5,'agdt>perseus')",
                params![pers_ids[p.b], strip_digits(&w.lemma), w.postag, w.relation, p.conf],
            )?;
        }
        let h2 = align::align(&pers_fold, &mur_fold);
        let mut got = vec![false; mur_ids.len()];
        let mut stats = ProjStats::default();
        let mut stats_slice = ProjStats::default();
        for p in &h2 {
            tx.execute("INSERT INTO alignment_link VALUES (?1,?2,?3,?4)", params![al2, pers_ids[p.a], mur_ids[p.b], p.conf])?;
            if let Some((w, c1)) = pers_an.get(&p.a) {
                got[p.b] = true;
                let conf = c1 * p.conf;
                tx.execute(
                    "INSERT INTO analysis VALUES (?1,'best',?2,?3,?4,NULL,?5,'agdt>perseus>murray')",
                    params![mur_ids[p.b], strip_digits(&w.lemma), w.postag, w.relation, conf],
                )?;
                stats.hit(conf);
                if mur_line[p.b] <= report_to { stats_slice.hit(conf) }
            }
        }
        for (i, g) in got.iter().enumerate() {
            stats.tok(*g, &mur_ids[i]);
            if mur_line[i] <= report_to { stats_slice.tok(*g, &mur_ids[i]) }
        }
        proj_report.insert(work.into(), json!({
            "slice_lines": report_to,
            "slice": stats_slice.json(),
            "book1": stats.json(),
            "hop1_pairs": h1.len(), "hop1_tb_words": tb_fold.len(), "hop1_exact": h1.iter().filter(|p| p.kind == align::Kind::Exact).count(),
            "hop2_pairs": h2.len(), "hop2_perseus_words": pers_fold.len(), "hop2_exact": h2.iter().filter(|p| p.kind == align::Kind::Exact).count(),
        }));
    }
    timings.insert("projection_ms", t.elapsed().as_millis());
    report.insert("A2".into(), serde_json::Value::Object(proj_report));

    // ---- A5: lexica ----
    let t = Instant::now();
    let mut lsj = Vec::new();
    for e in std::fs::read_dir(format!("{d}/perseus/lexica/lsj"))? {
        let p = e?.path();
        if p.extension().map_or(false, |x| x == "xml") {
            lsj.extend(perseus::read_lexicon(p.to_str().unwrap())?);
        }
    }
    let aut = perseus::read_lexicon(&format!("{d}/perseus/lexica/autenrieth/autenrieth.xml"))?;
    timings.insert("lexica_read_ms", t.elapsed().as_millis());
    let t = Instant::now();
    let lsj_idx = LexIndex::new(&lsj);
    let aut_idx = LexIndex::new(&aut);
    let lemmas: Vec<String> = {
        let mut st = tx.prepare("SELECT DISTINCT lemma FROM analysis WHERE source='best' AND lemma != ''")?;
        let v = st.query_map([], |r| r.get(0))?.collect::<Result<Vec<String>, _>>()?;
        v
    };
    let mut lex_stats = json!({"lemmas": lemmas.len(), "lsj": 0, "aut": 0, "either": 0, "gloss": 0, "methods": {}});
    let mut methods: BTreeMap<String, u32> = BTreeMap::new();
    let mut needed: Vec<(&str, usize)> = Vec::new();
    let mut unlinked = Vec::new();
    for l in &lemmas {
        let (lk, lm) = lsj_idx.find(l);
        let (ak, am) = aut_idx.find(l);
        *methods.entry(format!("lsj:{lm}")).or_default() += 1;
        *methods.entry(format!("aut:{am}")).or_default() += 1;
        let gloss = ak.map(|i| short_gloss(&aut[i])).filter(|g| !g.is_empty()).map(|g| (g, "autenrieth"))
            .or_else(|| lk.and_then(|i| lsj[i].gloss.clone()).map(|g| (g, "lsj")));
        if lk.is_some() { lex_stats["lsj"] = json!(lex_stats["lsj"].as_u64().unwrap() + 1) }
        if ak.is_some() { lex_stats["aut"] = json!(lex_stats["aut"].as_u64().unwrap() + 1) }
        if lk.is_some() || ak.is_some() { lex_stats["either"] = json!(lex_stats["either"].as_u64().unwrap() + 1) } else { unlinked.push(l.clone()) }
        if gloss.is_some() { lex_stats["gloss"] = json!(lex_stats["gloss"].as_u64().unwrap() + 1) }
        if let Some(i) = lk { needed.push(("lsj", i)) }
        if let Some(i) = ak { needed.push(("autenrieth", i)) }
        tx.execute(
            "INSERT INTO lemma VALUES (?1,?2,?3,?4,?5,?6)",
            params![l, lk.map(|i| lsj[i].key_beta.clone()), ak.map(|i| aut[i].key_beta.clone()),
                gloss.as_ref().map(|g| g.0.clone()), gloss.as_ref().map(|g| g.1), format!("lsj:{lm} aut:{am}")],
        )?;
    }
    needed.sort();
    needed.dedup();
    for (src, i) in needed {
        let e = if src == "lsj" { &lsj[i] } else { &aut[i] };
        tx.execute("INSERT OR IGNORE INTO lexicon_entry VALUES (?1,?2,?3,?4)", params![src, e.key_beta, e.headword, e.text])?;
    }
    lex_stats["methods"] = json!(methods);
    lex_stats["unlinked"] = json!(unlinked);
    lex_stats["lsj_entries"] = json!(lsj.len());
    lex_stats["aut_entries"] = json!(aut.len());
    // Beta Code sample for checking: 200 keys spread over LSJ and Autenrieth
    let sample: Vec<serde_json::Value> = (0..200)
        .map(|k| {
            let e = if k % 2 == 0 { &lsj[(k * 7919) % lsj.len()] } else { &aut[(k * 104729) % aut.len()] };
            json!({"src": if k % 2 == 0 {"lsj"} else {"aut"}, "beta": e.key_beta, "unicode": e.headword})
        })
        .collect();
    std::fs::write(format!("{out_dir}/reports/betacode-sample.json"), serde_json::to_string_pretty(&sample)?)?;
    timings.insert("lexica_link_ms", t.elapsed().as_millis());
    report.insert("A5".into(), lex_stats);

    tx.commit()?;
    timings.insert("total_build_ms", t_all.elapsed().as_millis());
    report.insert("timings".into(), json!(timings));
    let c = Connection::open(&db)?;
    c.execute("INSERT INTO build_meta VALUES ('built', datetime('now'))", [])?;
    std::fs::write(format!("{out_dir}/reports/build.json"), serde_json::to_string_pretty(&report)?)?;
    println!("{}", serde_json::to_string_pretty(&json!({
        "A2": report["A2"].clone().as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), json!({"slice": v["slice"]["coverage"], "book1": v["book1"]["coverage"]}))).collect::<serde_json::Map<_,_>>()),
        "A4": {"od1": [od1_rep.units, od1_rep.footnotes, od1_rep.roundtrip_ok], "il1": [il1_rep.units, il1_rep.footnotes, il1_rep.roundtrip_ok], "en": [en1_rep.units, en1_rep.footnotes, en1_rep.roundtrip_ok]},
        "A5": {"lemmas": report["A5"]["lemmas"], "either": report["A5"]["either"], "gloss": report["A5"]["gloss"], "methods": report["A5"]["methods"]},
        "A7": report["A7"]["segments_all_ok"],
        "timings": report["timings"],
    }))?);
    Ok(())
}

#[derive(Default)]
struct ProjStats {
    tokens: u32,
    analysed: u32,
    exact_both: u32,
    missing: Vec<String>,
}
impl ProjStats {
    fn hit(&mut self, conf: f64) {
        self.analysed += 1;
        if conf >= 0.999 { self.exact_both += 1 }
    }
    fn tok(&mut self, got: bool, id: &str) {
        self.tokens += 1;
        if !got && self.missing.len() < 60 { self.missing.push(id.to_string()) }
    }
    fn json(&self) -> serde_json::Value {
        json!({"tokens": self.tokens, "analysed": self.analysed, "coverage": self.analysed as f64 / self.tokens.max(1) as f64,
            "exact_both_hops": self.exact_both, "missing_sample": self.missing})
    }
}

fn strip_digits(s: &str) -> String {
    s.trim_end_matches(|c: char| c.is_ascii_digit()).to_string()
}

fn insert_greek(tx: &rusqlite::Transaction, ed: &str, book: u32, units: &[loeb::Unit]) -> Result<()> {
    for u in units {
        tx.execute("INSERT INTO citation_unit VALUES (?1,?2,?3,'line',NULL)", params![ed, book, u.n])?;
        for (i, t) in u.toks.iter().enumerate() {
            let id = store::tok_id(ed, book, u.n, i + 1);
            tx.execute(
                "INSERT INTO token VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                params![id, ed, book, u.n, i + 1, t.form, t.pre, t.post, greek::fold(&t.form)],
            )?;
            for n in &t.notes {
                tx.execute("INSERT INTO span_annotation(kind,start_token,end_token,body) VALUES ('footnote-anchor',?1,?1,?2)", params![id, n.to_string()])?;
            }
        }
    }
    Ok(())
}

fn insert_english(tx: &rusqlite::Transaction, book: u32, units: &[loeb::Unit], book_lines: u32) -> Result<()> {
    for (k, u) in units.iter().enumerate() {
        let end = units.get(k + 1).map_or(book_lines, |n| n.n - 1);
        tx.execute("INSERT INTO citation_unit VALUES ('murray-od-en',?1,?2,'segment',?3)", params![book, u.n, end])?;
        for (i, t) in u.toks.iter().enumerate() {
            let id = store::tok_id("murray-od-en", book, u.n, i + 1);
            tx.execute(
                "INSERT INTO token VALUES (?1,'murray-od-en',?2,?3,?4,?5,?6,?7,?8)",
                params![id, book, u.n, i + 1, t.form, t.pre, t.post, t.form.to_lowercase()],
            )?;
            for n in &t.notes {
                tx.execute("INSERT INTO span_annotation(kind,start_token,end_token,body) VALUES ('footnote-anchor',?1,?1,?2)", params![id, n.to_string()])?;
            }
        }
    }
    Ok(())
}

struct LexIndex {
    exact: HashMap<String, usize>,
    folded: HashMap<String, Vec<usize>>,
}
impl LexIndex {
    fn new(es: &[perseus::LexEntry]) -> Self {
        let mut exact = HashMap::new();
        let mut folded: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, e) in es.iter().enumerate() {
            exact.entry(e.headword.clone()).or_insert(i);
            folded.entry(greek::fold(&e.headword)).or_default().push(i);
        }
        LexIndex { exact, folded }
    }
    /// Returns entry index and how it was found.
    fn find(&self, lemma: &str) -> (Option<usize>, &'static str) {
        if let Some(&i) = self.exact.get(lemma) {
            return (Some(i), "exact");
        }
        // case variants (proper names) and accent-insensitive
        let f = greek::fold(lemma);
        match self.folded.get(&f) {
            Some(v) if v.len() == 1 => (Some(v[0]), "folded"),
            Some(v) => (Some(v[0]), "folded-ambiguous"),
            None => (None, "none"),
        }
    }
}

/// A short gloss from an Autenrieth entry: the definition after the colon that ends the
/// headword's forms, minus sense numbers and grammatical labels, cut at the first clause
/// break, at most about 48 characters.
fn short_gloss(e: &perseus::LexEntry) -> String {
    let t = e.text.as_str();
    let after = match t.find(':') {
        Some(i) if i < 900 => &t[i + 1..],
        _ => t.strip_prefix(e.headword.as_str()).unwrap_or(t),
    };
    let lead = regex::Regex::new(
        r"^(\s*(\(\d+\)|\([a-z]\)|[IVX]+\.|\d\.|act\.|mid\.|pass\.|positive|trans\.|intr\.|intrans\.|adv\.|abs\.|subst\.|prep\.|w\. \w+\.?|esp\.|freq\.|lit\.|met\.|then|and|,|—)\s*)+",
    )
    .unwrap();
    let s = lead.replace(after.trim(), "");
    let s = s.trim();
    let mut cut = s.len();
    for (i, ch) in s.char_indices() {
        let next = s[i + ch.len_utf8()..].chars().next();
        if ch == ';' || ch == '—' || ch == '(' || ch == ':' || ch == '‘'
            || ('\u{0370}'..='\u{1FFF}').contains(&ch)
            || (ch == '.' && next.map_or(true, |n| n == ' ') && !abbrev_before(&s[..i]))
        {
            cut = i;
            break;
        }
    }
    let mut g = s[..cut].to_string();
    for stop in [" Il.", " Od.", " epith", " freq", " w. gen", " w. dat", " w. acc", " cf."] {
        if let Some(i) = g.find(stop) {
            g.truncate(i);
        }
    }
    let mut g = g.trim().trim_end_matches([',', ' ', '.']).replace(" - ", "-");
    if g.chars().count() < 3 || matches!(g.as_str(), "see" | "Mt" | "cf") {
        return String::new();
    }
    if g.chars().count() > 48 {
        let mut acc = String::new();
        for w in g.split_whitespace() {
            if acc.chars().count() + w.chars().count() + 1 > 48 {
                break;
            }
            if !acc.is_empty() {
                acc.push(' ');
            }
            acc.push_str(w);
        }
        g = acc.trim_end_matches([',', ' ']).to_string();
        for w in [" the", " of", " a", " or", " and", " to", " with", " in"] {
            if let Some(x) = g.strip_suffix(w) {
                g = x.to_string();
            }
        }
    }
    g
}

fn abbrev_before(s: &str) -> bool {
    let w = s.rsplit(' ').next().unwrap_or("");
    matches!(w, "w" | "cf" | "esp" | "sc" | "i.e" | "e.g" | "gen" | "dat" | "acc" | "pl" | "sing" | "fut" | "aor" | "pass" | "mid" | "act" | "Il" | "Od" | "trans" | "freq" | "opp")
}
