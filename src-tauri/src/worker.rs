//! Keep parser failures and cancellation independent of the WebView process.
use std::{
    io::{self, Read},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

pub fn interpret(with_input: bool) -> io::Result<()> {
    let mut src = String::new();
    io::stdin()
        .take(if with_input {
            ((rust_engine::MAX_SOURCE + rust_engine::MAX_STDIN) * 6 + 16) as u64
        } else {
            rust_engine::MAX_SOURCE as u64 + 1
        })
        .read_to_string(&mut src)?;
    let (source, stdin) = if with_input {
        serde_json::from_str::<(String, String)>(&src)?
    } else {
        (src, String::new())
    };
    let result = rust_engine::execute_with_input(&source, &stdin);
    serde_json::to_writer(io::stdout().lock(), &result)?;
    Ok(())
}
#[cfg(windows)]
fn peak() -> Option<usize> {
    #[repr(C)]
    struct Counters {
        size: u32,
        faults: u32,
        peak: usize,
        other: [usize; 7],
    }
    #[link(name = "psapi")]
    unsafe extern "system" {
        fn GetProcessMemoryInfo(process: isize, counters: *mut Counters, size: u32) -> i32;
    }
    let size = std::mem::size_of::<Counters>() as u32;
    let mut counters = Counters {
        size,
        faults: 0,
        peak: 0,
        other: [0; 7],
    };
    // -1 is the current process pseudo-handle. The buffer lives through the call.
    (unsafe { GetProcessMemoryInfo(-1, &mut counters, size) } != 0).then_some(counters.peak)
}
pub fn profile() -> io::Result<()> {
    let (source, input, config): (String, String, rust_engine::Config) =
        serde_json::from_reader(io::stdin().take(26 * 1024 * 1024))?;
    let mut result = rust_engine::run_profile(&source, &input, config);
    #[cfg(windows)]
    if let Ok(report) = &mut result {
        report.peak = peak();
    }
    serde_json::to_writer(io::stdout().lock(), &result)?;
    Ok(())
}
pub fn change() -> io::Result<()> {
    let (src, stdin, change): (String, String, rust_engine::Change) = serde_json::from_reader(
        io::stdin().take(((rust_engine::MAX_SOURCE + rust_engine::MAX_STDIN) * 6 + 2048) as u64),
    )?;
    serde_json::to_writer(
        io::stdout().lock(),
        &rust_engine::execute_with_change(&src, &stdin, Some(change)),
    )?;
    Ok(())
}
pub fn run(
    source: String,
    stdin: String,
    config: Option<serde_json::Value>,
    change: Option<serde_json::Value>,
    cancelled: impl Fn() -> bool,
) -> io::Result<Vec<u8>> {
    let profiling = config.is_some();
    let start = Instant::now();
    let mut command = Command::new(std::env::current_exe()?);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let mut child = command
        .arg(if change.is_some() {
            "--change"
        } else if profiling {
            "--profile"
        } else {
            "--interpret-input"
        })
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut input = child
        .stdin
        .take()
        .ok_or_else(|| io::Error::other("入力エラー"))?;
    let output = child
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("出力エラー"))?;
    let reader = thread::spawn(move || {
        if let Some(options) = config.or(change) {
            serde_json::to_writer(&mut input, &(source, stdin, options))?;
        } else {
            serde_json::to_writer(&mut input, &(source, stdin))?;
        }
        drop(input);
        let mut bytes = Vec::new();
        output.take(32 * 1024 * 1024).read_to_end(&mut bytes)?;
        Ok::<_, io::Error>(bytes)
    });
    loop {
        if cancelled() || start.elapsed() > Duration::from_secs(if profiling { 14 } else { 5 }) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::Error::other(
                "実行を停止しました（キャンセルまたは時間制限）",
            ));
        }
        if let Some(status) = child.try_wait()? {
            if !status.success() {
                return Err(io::Error::other(
                    "解析に失敗しました。式の深さや構文を確認してください",
                ));
            }
            return reader
                .join()
                .map_err(|_| io::Error::other("結果の受信に失敗しました"))?;
        }
        thread::sleep(Duration::from_millis(10));
    }
}
