#![cfg_attr(
    not(any(debug_assertions, feature = "ui-test")),
    windows_subsystem = "windows"
)]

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

#[cfg(feature = "ui-test")]
#[tauri::command]
fn ui_test_picker() -> bool {
    if std::env::var_os("AV_NATIVE_PICKER").is_some() {
        println!("WebView2: CHECK_PICKER");
        std::io::Write::flush(&mut std::io::stdout()).ok();
        return true;
    }
    false
}

#[cfg(feature = "ui-test")]
#[tauri::command]
fn ui_test_result(success: bool, detail: String) {
    println!("WebView2: {detail}");
    std::process::exit(if success { 0 } else { 1 });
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
    let builder = tauri::Builder::default();
    #[cfg(feature = "ui-test")]
    if std::env::args().nth(1).as_deref() == Some("--ui-test") {
        assert!(std::env::var_os("WEBVIEW2_USER_DATA_FOLDER").is_some());
        builder
            .on_page_load(|webview, payload| {
                if matches!(payload.event(), tauri::webview::PageLoadEvent::Finished) {
                    webview
                        .eval(include_str!("../../scripts/webview-test.js"))
                        .unwrap();
                }
            })
            .invoke_handler(tauri::generate_handler![
                execute,
                profile,
                compile_wasi,
                cancel,
                ui_test_picker,
                ui_test_result
            ])
            .run(tauri::generate_context!())
            .expect("test WebView2");
        std::process::exit(1);
    }
    builder
        .invoke_handler(tauri::generate_handler![
            execute,
            profile,
            compile_wasi,
            cancel
        ])
        .run(tauri::generate_context!())
        .expect("algovision の初期化に失敗しました");
}
