//! Dump the app's command results as JSON so the UI can be rendered offscreen for screenshots.
use spike::store::Store;
fn main() -> anyhow::Result<()> {
    let s = Store::open("build/spike.sqlite")?;
    let dir = "build/ui-mock";
    std::fs::create_dir_all(dir)?;
    let w = |n: &str, v: serde_json::Value| std::fs::write(format!("{dir}/{n}.json"), v.to_string());
    w("passage-murray", serde_json::to_value(s.passage("murray-od", 1, 1, 100)?)?)?;
    w("passage-perseus", serde_json::to_value(s.passage("perseus-od", 1, 1, 444)?)?)?;
    w("reverse-claude", serde_json::to_value(s.reverse(1, 1, 100, "claude")?)?)?;
    w("reverse-eflomal", serde_json::to_value(s.reverse(1, 1, 100, "eflomal")?)?)?;
    let mut tokens = serde_json::Map::new();
    let ids: Vec<String> = {
        let mut st = s.c.prepare("SELECT id FROM token WHERE edition='murray-od' AND unit<=100")?;
        let v = st.query_map([], |r| r.get(0))?.collect::<Result<Vec<String>, _>>()?;
        v
    };
    for id in ids.iter().map(String::as_str) {
        tokens.insert(id.into(), serde_json::to_value(s.token(id)?)?);
    }
    w("tokens", serde_json::Value::Object(tokens))?;
    Ok(())
}
