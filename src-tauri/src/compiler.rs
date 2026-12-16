//! Only produce WASI bytes. The desktop process never executes the compiled output.
use std::{
    fs,
    io::Read,
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
pub fn compile(source: &str, cancelled: impl Fn() -> bool) -> std::io::Result<Vec<u8>> {
    use std::io::Error;
    rust_engine::check_comparison(source).map_err(|e| Error::other(e.message))?;
    let dir = std::env::temp_dir().join(format!(
        "algovision-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    fs::create_dir(&dir)?;
    let tmp = Scratch(dir);
    // Keep the caller's file and all generated input parsing inside WASI.
    let code = if source.contains("proconio") || source.contains("input") {
        format!("{}\n{source}", include_str!("input_compat.rs"))
    } else {
        source.to_owned()
    };
    fs::write(tmp.0.join("compare.rs"), code)?;
    let mut command = Command::new("rustc");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let started = Instant::now();
    let mut child = command
        .current_dir(&tmp.0)
        .args([
            "--target",
            "wasm32-wasip1",
            "--edition=2021",
            "--crate-type=bin",
            "-C",
            "link-arg=--max-memory=67108864",
            "-C",
            "debuginfo=0",
            "-o",
            "compare.wasm",
            "compare.rs",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| {
            Error::other("rustc が見つかりません。Rust をインストールし、PATH を確認してください")
        })?;
    let mut stderr = child.stderr.take().unwrap();
    let errors = std::thread::spawn(move || {
        let mut buf = vec![];
        let _ = stderr.by_ref().take(8192).read_to_end(&mut buf);
        let _ = std::io::copy(&mut stderr, &mut std::io::sink());
        buf
    });
    loop {
        if cancelled() || started.elapsed() > Duration::from_secs(15) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Error::other("コンパイルを中断しました（上限15秒）"));
        }
        if let Some(status) = child.try_wait()? {
            if !status.success() {
                return Err(Error::other(
                    String::from_utf8_lossy(&errors.join().unwrap_or_default()).into_owned(),
                ));
            }
            let path = tmp.0.join("compare.wasm");
            if fs::metadata(&path)?.len() > 8 * 1024 * 1024 {
                return Err(Error::other("Wasm は8 MiBまでです"));
            }
            return fs::read(path);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
