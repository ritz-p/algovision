#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod compiler;
mod worker;
use std::sync::atomic::{AtomicU64, Ordering};
static GENERATION: AtomicU64 = AtomicU64::new(0);

#[tauri::command]
async fn execute(
    source: String,
    stdin: Option<String>,
    change: Option<serde_json::Value>,
) -> Result<tauri::ipc::Response, String> {
    if source.len() > rust_engine::MAX_SOURCE {
        return Err("ソースは 32 KiB 以内にしてください".into());
    }
    if change.as_ref().is_some_and(|v| v.to_string().len() > 1024) {
        return Err("変更の指定が長すぎます".into());
    }
    let stdin = stdin.unwrap_or_default();
    if stdin.len() > rust_engine::MAX_STDIN {
        return Err("標準入力は 32 KiB 以内にしてください".into());
    }
    let id = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    tauri::async_runtime::spawn_blocking(move || {
        worker::run(source, stdin, None, change, || {
            GENERATION.load(Ordering::SeqCst) != id
        })
    })
    .await
    .map_err(|e| e.to_string())?
    .map(tauri::ipc::Response::new)
    .map_err(|e| e.to_string())
}
#[tauri::command]
async fn profile(
    source: String,
    stdin: String,
    config: serde_json::Value,
) -> Result<tauri::ipc::Response, String> {
    if source.len() > rust_engine::MAX_SOURCE || stdin.len() > rust_engine::LARGE_INPUT {
        return Err("ソースは32 KiB、入力は4 MiB以内です".into());
    }
    let id = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    tauri::async_runtime::spawn_blocking(move || {
        worker::run(source, stdin, Some(config), None, || {
            GENERATION.load(Ordering::SeqCst) != id
        })
    })
    .await
    .map_err(|e| e.to_string())?
    .map(tauri::ipc::Response::new)
    .map_err(|e| e.to_string())
}
#[tauri::command]
async fn compile_wasi(source: String) -> Result<tauri::ipc::Response, String> {
    let id = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    tauri::async_runtime::spawn_blocking(move || {
        compiler::compile(&source, || GENERATION.load(Ordering::SeqCst) != id)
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
    if std::env::args().nth(1).as_deref() == Some("--change") {
        if worker::change().is_err() {
            std::process::exit(1)
        }
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--profile") {
        if worker::profile().is_err() {
            std::process::exit(1)
        }
        return;
    }
    if let Some(mode @ ("--interpret" | "--interpret-input")) = std::env::args().nth(1).as_deref() {
        if worker::interpret(mode == "--interpret-input").is_err() {
            std::process::exit(1)
        }
        return;
    }
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            execute,
            profile,
            compile_wasi,
            cancel
        ])
        .run(tauri::generate_context!())
        .expect("algovision の初期化に失敗しました");
}
