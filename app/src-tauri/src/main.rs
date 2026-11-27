// Spike app: thin Tauri commands over spike::store (A3, A6, A8).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use spike::store::{PassageDto, ReverseDto, Store, TokenDetailDto};
use std::io::Write;
use std::sync::Mutex;

struct AppState(Mutex<Store>);

fn err(e: anyhow::Error) -> String {
    format!("{e:#}")
}

#[tauri::command]
fn passage(s: tauri::State<AppState>, edition: String, book: u32, from: u32, to: u32) -> Result<PassageDto, String> {
    s.0.lock().unwrap().passage(&edition, book, from, to).map_err(err)
}

#[tauri::command]
fn token(s: tauri::State<AppState>, id: String) -> Result<Option<TokenDetailDto>, String> {
    s.0.lock().unwrap().token(&id).map_err(err)
}

#[tauri::command]
fn reverse(s: tauri::State<AppState>, book: u32, from: u32, to: u32, method: String) -> Result<ReverseDto, String> {
    s.0.lock().unwrap().reverse(book, from, to, &method).map_err(err)
}

#[tauri::command]
fn lemma(s: tauri::State<AppState>, lemma: String) -> Result<Vec<String>, String> {
    s.0.lock().unwrap().lemma_occurrences(&lemma).map_err(err)
}

/// UI timing samples are appended to build/reports/ui-timings.jsonl for the report.
#[tauri::command]
fn log_timing(sample: serde_json::Value) -> Result<(), String> {
    let path = std::env::var("SPIKE_TIMINGS").unwrap_or_else(|_| "../../build/reports/ui-timings.jsonl".into());
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).map_err(|e| e.to_string())?;
    writeln!(f, "{sample}").map_err(|e| e.to_string())
}

/// SPIKE_BENCH=1 makes the UI run its timing sequence on start.
#[tauri::command]
fn bench_mode() -> bool {
    std::env::var("SPIKE_BENCH").map_or(false, |v| v == "1")
}

/// SPIKE_DEMO=1 makes the UI step through every view for screenshots.
#[tauri::command]
fn demo_mode() -> bool {
    std::env::var("SPIKE_DEMO").map_or(false, |v| v == "1")
}

fn main() {
    let db = std::env::var("SPIKE_DB").unwrap_or_else(|_| "../../build/spike.sqlite".into());
    let store = Store::open(&db).unwrap_or_else(|e| panic!("open {db}: {e}"));
    tauri::Builder::default()
        .manage(AppState(Mutex::new(store)))
        .invoke_handler(tauri::generate_handler![passage, token, reverse, lemma, log_timing, bench_mode, demo_mode])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
