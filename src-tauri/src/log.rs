//! A small log of starts, error codes and crashes. It stays on this computer, and holds no
//! file names, so that the user can add it to a problem report.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const MOST: u64 = 64_000;
static FILE: OnceLock<PathBuf> = OnceLock::new();

/// Opens the log in the data folder and notes crashes from now on.
pub fn start(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
    let file = dir.join("log.txt");
    if std::fs::metadata(&file).is_ok_and(|m| m.len() > MOST) {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let _ = std::fs::write(&file, last(&text, 200));
    }
    let _ = FILE.set(file);
    // A start that follows another one without an "end" means that the app crashed.
    line(&format!("start {}", env!("CARGO_PKG_VERSION")));
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        line(&crash(info.location().map(|l| (l.file(), l.line())), info.payload().downcast_ref::<&str>().copied()));
        before(info);
    }));
}

/// Only fixed messages are noted. One that was put together may contain a file name.
fn crash(at: Option<(&str, u32)>, message: Option<&str>) -> String {
    // The full path would show where the app was built.
    let at = at.map(|(file, line)| format!("{}:{line}", file.rsplit(['/', '\\']).next().unwrap_or_default())).unwrap_or_default();
    format!("crash {at} {}", message.unwrap_or_default().replace('\n', " ")).trim_end().into()
}

/// Adds a line with the time in seconds since 1970.
pub fn line(text: &str) {
    let Some(file) = FILE.get() else { return };
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(file) {
        let _ = f.write_all(format!("{} {text}\n", belly_core::now_secs()).as_bytes());
    }
}

/// The last lines, each after a line break.
pub fn recent() -> String {
    let text = FILE.get().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
    last(&text, 12).lines().map(|l| format!("\n{l}")).collect()
}

fn last(text: &str, count: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(count)..].iter().map(|l| format!("{l}\n")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_the_end_and_no_paths() {
        assert_eq!(last("a\nb\nc", 2), "b\nc\n");
        assert_eq!(last("", 2), "");
        assert_eq!(crash(Some(("/home/ada/src/tree.rs", 7)), Some("too\nmany")), "crash tree.rs:7 too many");
        assert_eq!(crash(Some((r"C:\src\tree.rs", 7)), None), "crash tree.rs:7");
    }
}
