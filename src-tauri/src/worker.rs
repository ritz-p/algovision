//! Keep parser failures and cancellation independent of the WebView process.
use std::{
    io::{self, Read, Write},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

pub fn interpret() -> io::Result<()> {
    let mut src = String::new();
    io::stdin()
        .take(rust_engine::MAX_SOURCE as u64 + 1)
        .read_to_string(&mut src)?;
    let result = rust_engine::execute_recorded(&src);
    serde_json::to_writer(io::stdout().lock(), &result)?;
    Ok(())
}
pub fn run(source: String, cancelled: impl Fn() -> bool) -> io::Result<Vec<u8>> {
    let start = Instant::now();
    let mut command = Command::new(std::env::current_exe()?);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let mut child = command
        .arg("--interpret")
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
        input.write_all(source.as_bytes())?;
        drop(input);
        let mut bytes = Vec::new();
        output.take(32 * 1024 * 1024).read_to_end(&mut bytes)?;
        Ok::<_, io::Error>(bytes)
    });
    loop {
        if cancelled() || start.elapsed() > Duration::from_secs(5) {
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
