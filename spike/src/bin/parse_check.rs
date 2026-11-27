//! A4/A7 parse report over the whole Odyssey (Greek and English) and Iliad 1.
use spike::{loeb, perseus};
fn main() -> anyhow::Result<()> {
    let d = std::env::var("HOMER_DATA").unwrap_or("data".into());
    let tei = perseus::read_tei(&format!("{d}/perseus/text/odyssey.perseus-grc2.xml"))?;
    let mut gk = Vec::new();
    let mut en = Vec::new();
    for f in ["ODYSSEY1HOMERGRK", "ODYSSEY2HOMERGRK"] {
        let (b, irr) = loeb::odyssey_greek_books(&std::fs::read_to_string(format!("{d}/{f}.md"))?);
        gk.extend(b); println!("{f} irregular: {irr:?}");
    }
    for f in ["ODYSSEY1HOMER", "ODYSSEY2HOMER"] {
        let (b, irr) = loeb::english_books(&std::fs::read_to_string(format!("{d}/{f}.md"))?);
        en.extend(b); println!("{f} irregular: {irr:?}");
    }
    println!("greek books {} english books {}", gk.len(), en.len());
    for (b, raw) in &gk {
        let expect = tei.iter().filter(|l| l.book == *b).count() as u32;
        let (_u, r) = loeb::parse_greek(raw, expect)?;
        let paras: Vec<u32> = tei.iter().filter(|l| l.book == *b && l.para).map(|l| l.line).collect();
        let e = en.iter().find(|x| x.0 == *b).map(|x| x.1.clone()).unwrap_or_default();
        let (eu, er) = loeb::parse_english(&e, expect)?;
        let segs: Vec<u32> = eu.iter().map(|u| u.n).collect();
        let not_para: Vec<u32> = segs.iter().copied().filter(|s| *s != 1 && !paras.contains(s)).collect();
        println!("Od{b}: gk lines {} toks {} notes {} rt={} {:?} | en segs {} toks {} notes {} rt={} | segs not at Perseus para: {:?}",
            r.units, r.tokens, r.footnotes, r.roundtrip_ok, r.problems, er.units, er.tokens, er.footnotes, er.roundtrip_ok, not_para);
    }
    Ok(())
}
