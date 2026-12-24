//! Turns what the system says when something fails into a short, stable word.
//! The UI has a sentence for every word; nobody should ever read "-1743".

use std::io::{self, ErrorKind};

/// The word for an error, followed by the original text for whoever debugs it.
pub fn describe(e: &io::Error) -> String {
    format!("{}: {e}", word(e))
}

pub fn word(e: &io::Error) -> &'static str {
    // Errors made by `named` already carry their word.
    if let Some(n) = e.get_ref().and_then(|r| r.downcast_ref::<Named>()) {
        return n.word;
    }
    match e.kind() {
        ErrorKind::PermissionDenied => "denied",
        ErrorKind::NotFound => "gone",
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => "full",
        ErrorKind::ReadOnlyFilesystem => "read_only",
        ErrorKind::ResourceBusy | ErrorKind::ExecutableFileBusy => "in_use",
        ErrorKind::NotADirectory => "not_folder",
        ErrorKind::Interrupted => "declined",
        ErrorKind::Unsupported => "no_trash",
        // ERROR_SHARING_VIOLATION and ERROR_LOCK_VIOLATION have no kind of their own.
        _ if cfg!(windows) && matches!(e.raw_os_error(), Some(32 | 33)) => "in_use",
        _ => "unknown",
    }
}

#[derive(Debug)]
struct Named {
    word: &'static str,
    text: String,
}
impl std::fmt::Display for Named {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}
impl std::error::Error for Named {}

pub fn named(word: &'static str, text: impl Into<String>) -> io::Error {
    io::Error::other(Named { word, text: text.into() })
}

/// What went wrong when Finder was asked to empty the trash. The text is in the
/// user's language, but the number at the end is always the same.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn from_finder(stderr: &str) -> io::Error {
    let text = stderr.trim();
    let number = text.rsplit_once('(').and_then(|(_, n)| n.trim_end_matches(')').parse::<i32>().ok());
    let word = match number {
        // Not allowed to control Finder; macOS asks only once.
        Some(-1743 | -1744) => "finder_denied",
        Some(-128) => "finder_declined",
        Some(-1712) => "finder_slow",
        Some(-600 | -609 | -10810) => "finder_away",
        _ => "flush_failed",
    };
    named(word, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finder_numbers_become_words() {
        for (text, want) in [
            ("36:76: execution error: Not authorized to send Apple events to Finder. (-1743)\n", "finder_denied"),
            ("0:5: execution error: Finder bir hata aldı: Kullanıcı vazgeçti. (-128)", "finder_declined"),
            ("execution error: Finder got an error: AppleEvent timed out. (-1712)", "finder_slow"),
            ("execution error: Application isn’t running. (-600)", "finder_away"),
            ("execution error: something (else) (-8003)", "flush_failed"),
            ("", "flush_failed"),
        ] {
            assert_eq!(word(&from_finder(text)), want, "{text}");
        }
    }

    #[test]
    fn system_errors_become_words() {
        assert_eq!(word(&ErrorKind::PermissionDenied.into()), "denied");
        assert_eq!(word(&ErrorKind::NotFound.into()), "gone");
        assert_eq!(word(&io::Error::other("odd")), "unknown");
        assert_eq!(describe(&io::Error::other("odd")), "unknown: odd");
    }
}
