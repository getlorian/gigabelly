//! Folders synced across devices. Trashing something in one removes it from all
//! devices, so the user must be told before confirming.

use crate::diet::Plan;
use crate::guard::{home, inside, key};
use std::path::{Path, PathBuf};

/// Sync folders in the home folder: lowercase name prefix and service.
const IN_HOME: &[(&str, &str)] = &[
    ("dropbox", "Dropbox"), ("onedrive", "OneDrive"), ("google drive", "Google Drive"),
    ("googledrive", "Google Drive"), ("iclouddrive", "iCloud"), ("icloudphotos", "iCloud"),
];

pub struct Places {
    /// Folder and the service it belongs to.
    roots: Vec<(String, String)>,
}

impl Places {
    /// Reads the current state on every call, because syncing can be enabled while
    /// the app is open.
    pub fn now() -> Self {
        let mut p = home().map_or(Places { roots: vec![] }, |h| Self::for_home(&h, icloud_has));
        if cfg!(windows) {
            for v in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"] {
                if let Some(d) = std::env::var_os(v).map(PathBuf::from).filter(|d| d.is_absolute()) {
                    p.add(&d, "OneDrive");
                }
            }
        }
        p
    }

    /// `synced` reports whether iCloud syncs a folder. Used for Desktop and Documents.
    pub fn for_home(home: &Path, synced: impl Fn(&Path) -> bool) -> Self {
        let mut p = Places { roots: vec![] };
        p.add(&home.join("Library/Mobile Documents"), "iCloud");
        for d in ["Desktop", "Documents"].map(|d| home.join(d)) {
            if synced(&d) {
                p.add(&d, "iCloud");
            }
        }
        for name in names_in(home) {
            let low = name.to_lowercase();
            // Matches "OneDrive - Company" and "Dropbox (Team)", but not "dropbox-api".
            let ours = |begin: &str| low.strip_prefix(begin).is_some_and(|r| r.is_empty() || r.starts_with(" - ") || r.starts_with(" ("));
            if let Some((_, service)) = IN_HOME.iter().find(|(begin, _)| ours(begin)) {
                p.add(&home.join(&name), service);
            }
        }
        // Names look like "GoogleDrive-ada@example.com". Only the service is shown, never the account.
        let mounted = home.join("Library/CloudStorage");
        for name in names_in(&mounted) {
            let service = name.split('-').next().unwrap_or(&name);
            p.add(&mounted.join(&name), if service == "GoogleDrive" { "Google Drive" } else { service });
        }
        // Added last as a fallback for entries that could not be listed.
        p.add(&mounted, "Cloud");
        p
    }
    fn add(&mut self, dir: &Path, service: &str) {
        self.roots.push((key(dir), service.to_string()));
    }

    /// Returns the service that would propagate removal of this path to other
    /// devices. A folder containing a synced folder also matches.
    pub fn of(&self, path: &Path) -> Option<&str> {
        let k = key(path);
        self.roots.iter().find(|(d, _)| inside(&k, d) || inside(d, &k)).map(|(_, s)| s.as_str())
    }

    pub fn mark(&self, plan: &mut Plan) {
        for i in &mut plan.items {
            i.cloud = self.of(Path::new(&i.path)).map(String::from);
        }
    }
}

fn names_in(dir: &Path) -> Vec<String> {
    let all = std::fs::read_dir(dir).into_iter().flatten().flatten();
    all.filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).filter_map(|e| e.file_name().into_string().ok()).collect()
}

#[cfg(target_os = "macos")]
fn icloud_has(dir: &Path) -> bool {
    use objc2_foundation::{NSFileManager, NSString, NSURL};
    let Some(s) = dir.to_str() else { return false };
    objc2::rc::autoreleasepool(|_| NSFileManager::defaultManager().isUbiquitousItemAtURL(&NSURL::fileURLWithPath(&NSString::from_str(s))))
}
#[cfg(not(target_os = "macos"))]
fn icloud_has(_: &Path) -> bool {
    false
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[test]
    fn knows_what_is_synced() {
        let d = tempfile::tempdir().unwrap();
        let h = d.path();
        for f in ["Dropbox (Team)", "dropbox-api", "Library/CloudStorage/GoogleDrive-ada@example.com"] {
            std::fs::create_dir_all(h.join(f)).unwrap();
        }
        let on = Places::for_home(h, |p| p.ends_with("Desktop"));
        for (p, want) in [
            ("Library/Mobile Documents/com~apple~CloudDocs/a.mov", Some("iCloud")),
            ("Desktop/a.mov", Some("iCloud")),
            ("Documents/a.mov", None),
            ("Desktop2/a.mov", None),
            ("Dropbox (Team)/a", Some("Dropbox")),
            ("dropbox-api/a", None),
            ("Library/CloudStorage/GoogleDrive-ada@example.com/a", Some("Google Drive")),
            ("Library/CloudStorage", Some("Google Drive")),
            ("Library/CloudStorage/New-x/a", Some("Cloud")),
            ("Library/Caches/a", None),
        ] {
            assert_eq!(on.of(&h.join(p)), want, "{p}");
        }
        assert_eq!(Places::for_home(h, |_| false).of(&h.join("Desktop/a.mov")), None);
    }
}
