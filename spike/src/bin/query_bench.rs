//! A6: time the reader's queries against build/spike.sqlite (release build).
use spike::store::Store;
use std::time::Instant;
fn time<T>(n: usize, mut f: impl FnMut() -> T) -> (f64, f64) {
    let mut v: Vec<f64> = (0..n).map(|_| { let t = Instant::now(); f(); t.elapsed().as_secs_f64() * 1e3 }).collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (v[n / 2], v[n * 95 / 100])
}
fn main() -> anyhow::Result<()> {
    let s = Store::open(&std::env::var("SPIKE_DB").unwrap_or("build/spike.sqlite".into()))?;
    let r = [
        ("passage murray-od 1.1-100", time(50, || s.passage("murray-od", 1, 1, 100).unwrap())),
        ("passage perseus-od 1.1-444", time(50, || s.passage("perseus-od", 1, 1, 444).unwrap())),
        ("reverse 1.1-100", time(50, || s.reverse(1, 1, 100, "claude").unwrap())),
        ("token detail", time(200, || s.token("murray-od:1.1.1").unwrap())),
        ("lemma occurrences (ὁ)", time(200, || s.lemma_occurrences("ὁ").unwrap())),
    ];
    for (k, (p50, p95)) in r {
        println!("{k}: p50 {p50:.2} ms, p95 {p95:.2} ms");
    }
    Ok(())
}
