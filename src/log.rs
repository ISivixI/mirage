//! A tiny log at %LOCALAPPDATA%\\Mirage\\mirage.log, for diagnosing problems
//! (for example, which window made the dock hide). Kept under ~64 KB.

use std::io::Write;

pub fn line(msg: &str) {
    let path = crate::online::local_dir().join("mirage.log");
    if std::fs::metadata(&path)
        .map(|m| m.len() > 64 * 1024)
        .unwrap_or(false)
    {
        let _ = std::fs::remove_file(&path);
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(
            f,
            "{} {}",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
            msg
        );
    }
}
