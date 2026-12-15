#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod worker;
use std::sync::atomic::{AtomicU64, Ordering};
static GENERATION: AtomicU64 = AtomicU64::new(0);

#[tauri::command]
async fn execute(source: String) -> Result<tauri::ipc::Response, String> {
    if source.len() > rust_engine::MAX_SOURCE {
        return Err("ソースは 32 KiB 以内にしてください".into());
    }
    let id = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    tauri::async_runtime::spawn_blocking(move || {
        worker::run(source, || GENERATION.load(Ordering::SeqCst) != id)
    })
    .await
    .map_err(|e| e.to_string())?
    .map(tauri::ipc::Response::new)
    .map_err(|e| e.to_string())
}
#[tauri::command]
fn cancel() {
    GENERATION.fetch_add(1, Ordering::SeqCst);
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--interpret") {
        if worker::interpret().is_err() {
            std::process::exit(1)
        }
        return;
    }
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![execute, cancel])
        .run(tauri::generate_context!())
        .expect("algovision の初期化に失敗しました");
}
