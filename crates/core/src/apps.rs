//! Installed apps, what they left around the home folder, and leftovers of apps
//! that are gone. macOS only: Windows programs bring their own uninstaller, and
//! throwing their folder away would break it.
//!
//! Ownership goes by bundle id. A name match is a guess and is marked as one.

use crate::guard::{Guard, Refusal, Stamp};
use serde::Serialize;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum What {
    App,
    Cache,
    Logs,
    /// Window positions and the like.
    State,
    /// Settings, sign-ins, maybe documents.
    Data,
    /// Starts something at login.
    Agent,
}

#[derive(Clone, Debug, Serialize)]
pub struct Part {
    /// Never reused, so an old list can't point at new things.
    pub key: u32,
    pub path: PathBuf,
    pub what: What,
    pub size: u64,
    pub files: u32,
    /// Only the name matches, or it may hold things the user made. Never preselected.
    pub risky: bool,
    #[serde(skip)]
    pub stamp: Stamp,
    #[serde(skip)]
    pub app: Option<PathBuf>,
}

#[derive(Clone, Debug, Serialize)]
pub struct App {
    pub id: String,
    pub name: String,
    /// Last opened, unix seconds. `None` means unknown, not never.
    pub used: Option<u64>,
    pub locked: Option<Refusal>,
    /// The app itself comes first.
    pub parts: Vec<Part>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Orphan {
    pub id: String,
    pub parts: Vec<Part>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Apps {
    pub apps: Vec<App>,
    pub orphans: Vec<Orphan>,
}
impl Apps {
    pub fn parts(&self) -> impl Iterator<Item = &Part> {
        self.apps.iter().flat_map(|a| &a.parts).chain(self.orphans.iter().flat_map(|o| &o.parts))
    }
}

/// An app before it is measured.
#[derive(Clone, Debug, Serialize)]
pub struct Glance {
    pub path: PathBuf,
    pub name: String,
}

#[cfg(not(target_os = "macos"))]
pub fn list(_: &Guard, _: crate::Appetite, _: &dyn Fn(u64, u64)) -> Apps {
    Apps::default()
}
#[cfg(not(target_os = "macos"))]
pub fn glance() -> Vec<Glance> {
    vec![]
}

#[cfg(target_os = "macos")]
pub use mac::{glance, list};

#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use crate::guard::home;
    use crate::{scan, Appetite, Progress, ScanOptions};
    use std::collections::{BTreeMap, HashSet};
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::MetadataExt;
    use std::path::Path;
    use std::process::Command;
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

    static KEY: AtomicU32 = AtomicU32::new(1);

    /// Where macOS keeps things per app: folder, kind, is it risky, ending to ignore.
    const PLACES: &[(&str, What, bool, &str)] = &[
        ("Caches", What::Cache, false, ""),
        ("Logs", What::Logs, false, ""),
        ("Saved Application State", What::State, false, ".savedstate"),
        ("HTTPStorages", What::Data, true, ".binarycookies"),
        ("WebKit", What::Data, true, ""),
        ("Application Support", What::Data, true, ""),
        ("Containers", What::Data, true, ""),
        ("Group Containers", What::Data, true, ""),
        ("Application Scripts", What::State, false, ""),
        ("LaunchAgents", What::Agent, false, ".plist"),
    ];
    /// Where a folder may be named after the app instead of its id.
    const BY_NAME: &[&str] = &["Caches", "Logs", "Application Support"];
    const MONTH: u64 = 30 * 86_400;

    struct Found {
        path: PathBuf,
        id: String,
        names: Vec<String>,
    }

    pub fn glance() -> Vec<Glance> {
        home().map(|h| installed(&h)).unwrap_or_default().into_iter().map(|f| Glance { name: title(&f.path), path: f.path }).collect()
    }
    fn title(app: &Path) -> String {
        app.file_stem().unwrap_or_default().to_string_lossy().into_owned()
    }

    /// `tell` hears how many of how many apps are measured.
    pub fn list(guard: &Guard, appetite: Appetite, tell: &dyn Fn(u64, u64)) -> Apps {
        let Some(home) = home() else { return Apps::default() };
        let found = installed(&home);
        let ids: Vec<String> = found.iter().map(|f| f.id.clone()).filter(|i| !i.is_empty()).collect();
        let rooms = rooms(&home.join("Library"));
        let used = last_used(&found);

        let mut apps: Vec<App> = found
            .iter()
            .zip(used)
            .enumerate()
            .filter_map(|(i, (f, used))| {
                tell(i as u64, found.len() as u64);
                let mut parts = vec![part(&f.path, What::App, false, None, appetite)?];
                // With a second copy installed, the data still has an owner.
                let twin = found.iter().any(|o| o.path != f.path && o.id == f.id);
                for (path, place, entry) in rooms.iter().filter(|_| !twin) {
                    let (dir, what, risky, _) = PLACES[*place];
                    let by_id = !f.id.is_empty() && owner(entry, &ids) == Some(&f.id);
                    let by_name = BY_NAME.contains(&dir)
                        && f.names.contains(entry)
                        && !found.iter().any(|o| o.path != f.path && o.names.contains(entry));
                    if (by_id || by_name) && guard.check_location(path).is_ok() {
                        // Somebody else's folder may carry the same name.
                        parts.extend(part(path, what, risky || !by_id, Some(&f.path), appetite));
                    }
                }
                parts[1..].sort_by_key(|p| std::cmp::Reverse(p.size));
                parts[0].app = Some(f.path.clone());
                Some(App {
                    id: f.id.clone(),
                    name: title(&f.path),
                    used,
                    locked: guard.check_location(&f.path).err().or_else(|| (!writable(&f.path)).then_some(Refusal::Admin)),
                    parts,
                })
            })
            .collect();
        apps.sort_by_key(|a| std::cmp::Reverse(a.parts.iter().map(|p| p.size).sum::<u64>()));
        let orphans = orphans(guard, &found, &rooms, appetite);
        Apps { apps, orphans }
    }

    /// Every entry of the per-app folders: path, index into PLACES, id-like name in lower case.
    fn rooms(library: &Path) -> Vec<(PathBuf, usize, String)> {
        let mut out = vec![];
        for (i, (dir, _, _, ending)) in PLACES.iter().enumerate() {
            for e in std::fs::read_dir(library.join(dir)).into_iter().flatten().flatten() {
                let Some(name) = e.file_name().to_str().map(str::to_lowercase) else { continue };
                let mut id = name.strip_suffix(ending).unwrap_or(&name);
                if *dir == "Group Containers" {
                    // "group.com.x" or "AB12CD34EF.com.x"
                    id = id.split_once('.').filter(|(a, _)| *a == "group" || a.len() == 10).map_or(id, |(_, b)| b);
                }
                out.push((e.path(), i, id.to_string()));
            }
        }
        out
    }

    /// The installed app whose id is the longest beginning of this name, so that
    /// `com.x.app.pro` never hands its things to `com.x.app`.
    fn owner<'a>(entry: &str, ids: &'a [String]) -> Option<&'a String> {
        ids.iter()
            .filter(|id| entry.strip_prefix(id.as_str()).is_some_and(|r| r.is_empty() || r.starts_with('.')))
            .max_by_key(|id| id.len())
    }

    fn installed(home: &Path) -> Vec<Found> {
        let mut out = vec![];
        for dir in ["/Applications".into(), home.join("Applications")] {
            for p in folders(&dir) {
                if is_app(&p) {
                    out.extend(look(p));
                } else {
                    // Some vendors put theirs into a folder of their own.
                    out.extend(folders(&p).into_iter().filter(|p| is_app(p)).filter_map(look));
                }
            }
        }
        out
    }
    fn folders(dir: &Path) -> Vec<PathBuf> {
        std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .map(|e| e.path())
            .collect()
    }
    fn is_app(p: &Path) -> bool {
        p.extension().is_some_and(|e| e.eq_ignore_ascii_case("app"))
    }

    fn look(path: PathBuf) -> Option<Found> {
        const SF_RESTRICTED: u32 = 0x0008_0000;
        use std::os::macos::fs::MetadataExt as _;
        if std::fs::symlink_metadata(&path).ok()?.st_flags() & SF_RESTRICTED != 0 {
            return None; // Part of macOS.
        }
        let info = info(&path);
        let get = |k: &str| info.as_ref().and_then(|d| d.get(k)?.as_string()).map(str::to_lowercase);
        let mut names: Vec<String> = path.file_stem().map(|s| s.to_string_lossy().to_lowercase()).into_iter().collect();
        names.extend(["CFBundleName", "CFBundleDisplayName"].iter().filter_map(|k| get(k)));
        names.retain(|n| n.chars().count() > 2);
        Some(Found { id: get("CFBundleIdentifier").unwrap_or_default(), names, path })
    }
    fn info(app: &Path) -> Option<plist::Dictionary> {
        let read = |p: PathBuf| plist::Value::from_file(p).ok()?.into_dictionary();
        read(app.join("Contents/Info.plist"))
            // iPhone apps on a Mac are wrapped once more.
            .or_else(|| folders(&app.join("Wrapper")).into_iter().find(|p| is_app(p)).and_then(|p| read(p.join("Info.plist"))))
    }

    fn writable(p: &Path) -> bool {
        let ok = |p: &Path| {
            std::ffi::CString::new(p.as_os_str().as_bytes())
                // SAFETY: valid C string.
                .is_ok_and(|c| unsafe { libc::access(c.as_ptr(), libc::W_OK) } == 0)
        };
        ok(p) && p.parent().is_some_and(ok)
    }

    fn part(path: &Path, what: What, risky: bool, app: Option<&Path>, appetite: Appetite) -> Option<Part> {
        let stamp = Stamp::of(path).ok()?;
        let (size, files) = if stamp.dir {
            let t = scan(&ScanOptions::new(path, appetite), &Progress::default()).ok()?;
            (t.node(0).size, t.node(0).files)
        } else {
            (std::fs::symlink_metadata(path).ok()?.blocks() * 512, 1)
        };
        Some(Part { key: KEY.fetch_add(1, Relaxed), path: path.into(), what, size, files, risky, stamp, app: app.map(Into::into) })
    }

    /// Spotlight remembers when an app was last opened.
    fn last_used(apps: &[Found]) -> Vec<Option<u64>> {
        let none = vec![None; apps.len()];
        if apps.is_empty() {
            return none;
        }
        let Ok(out) = Command::new("/usr/bin/mdls").args(["-raw", "-name", "kMDItemLastUsedDate"]).args(apps.iter().map(|a| &a.path)).output() else { return none };
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let dates: Vec<_> = text.split('\0').map(date).collect();
        // One answer per app, or we can't tell which is whose.
        if dates.len() == apps.len() { dates } else { none }
    }
    /// "2026-03-01 09:30:00 +0000" to unix seconds.
    pub(super) fn date(s: &str) -> Option<u64> {
        let mut n = s.get(..19)?.split(['-', ' ', ':']).map(|x| x.parse::<i64>().ok());
        let mut next = || n.next().flatten();
        let (y, m, d, h, min, sec) = (next()?, next()?, next()?, next()?, next()?, next()?);
        // Days since 1970, counting years from March so that leap days come last.
        let (y, m) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
        let days = 365 * y + y / 4 - y / 100 + y / 400 + (153 * m + 2) / 5 + d - 1 - 719_468;
        u64::try_from(days * 86_400 + h * 3600 + min * 60 + sec).ok()
    }

    /// "com.vendor" of "com.vendor.app.helper", if it looks like a bundle id at all.
    pub(super) fn vendor(id: &str) -> Option<&str> {
        let mut dots = id.match_indices('.').map(|(i, _)| i);
        let (first, second) = (dots.next()?, dots.next()?);
        let tld = &id[..first];
        let known = matches!(tld, "com" | "org" | "net" | "app" | "dev" | "info" | "xyz") || tld.len() == 2 && tld.bytes().all(|b| b.is_ascii_lowercase());
        let clean = id.split('.').all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
        (known && clean).then(|| &id[..second])
    }

    /// Things whose maker has nothing installed any more. Better to miss some
    /// than to accuse a helper, a command line tool or an app on another disk.
    fn orphans(guard: &Guard, found: &[Found], rooms: &[(PathBuf, usize, String)], appetite: Appetite) -> Vec<Orphan> {
        // Spotlight knows apps in unusual places, too. If it can't even name the
        // ones we have seen ourselves, its silence about others proves nothing.
        let Ok(out) = Command::new("/usr/bin/mdfind").arg("kMDItemContentTypeTree == 'com.apple.application'").output() else { return vec![] };
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let known: HashSet<&str> = text.lines().collect();
        let seen = found.iter().filter(|f| known.contains(&*f.path.to_string_lossy())).count();
        if found.is_empty() || seen * 10 < found.len() * 9 {
            return vec![];
        }
        let mut vendors: HashSet<String> = found.iter().filter_map(|f| vendor(&f.id).map(String::from)).collect();
        for p in known.iter().filter(|p| !p.starts_with("/System/") && !p.contains("/.Trash/")) {
            let id = info(Path::new(p)).and_then(|d| d.get("CFBundleIdentifier")?.as_string().map(str::to_lowercase));
            vendors.extend(id.as_deref().and_then(vendor).map(String::from));
        }
        // Drivers and services may have no app at all, only a system-wide part.
        for d in ["LaunchAgents", "LaunchDaemons", "PrivilegedHelperTools", "Application Support", "Extensions"] {
            for e in std::fs::read_dir(Path::new("/Library").join(d)).into_iter().flatten().flatten() {
                vendors.extend(vendor(&e.file_name().to_string_lossy().to_lowercase()).map(String::from));
            }
        }
        let now = crate::now_secs();
        let mut by_id: BTreeMap<String, Vec<Part>> = BTreeMap::new();
        let mut alive: HashSet<String> = HashSet::new();
        for (path, place, entry) in rooms {
            let (_, what, ..) = PLACES[*place];
            // A login item without its app may well be a tool installed another way.
            let Some(v) = vendor(entry).filter(|v| *v != "com.apple" && !vendors.contains(*v)) else { continue };
            if what == What::Agent {
                alive.insert(v.to_string());
                continue;
            }
            if guard.check_location(path).is_err() {
                continue;
            }
            if newest(path).is_none_or(|t| now.saturating_sub(t) < MONTH) {
                // Something wrote here lately, so somebody still lives in it.
                alive.insert(v.to_string());
                continue;
            }
            by_id.entry(entry.clone()).or_default().extend(part(path, what, true, None, appetite));
        }
        let mut out: Vec<Orphan> = by_id
            .into_iter()
            .filter(|(id, _)| vendor(id).is_some_and(|v| !alive.contains(v)))
            .map(|(id, parts)| Orphan { id, parts })
            .filter(|o| o.parts.iter().map(|p| p.size).sum::<u64>() >= 100_000)
            .collect();
        out.sort_by_key(|o| std::cmp::Reverse(o.parts.iter().map(|p| p.size).sum::<u64>()));
        out
    }
    /// Newest change of the folder itself or anything in it. `None` when unreadable.
    fn newest(path: &Path) -> Option<u64> {
        let m = std::fs::symlink_metadata(path).ok()?;
        let own = m.mtime().max(0) as u64;
        if !m.is_dir() {
            return Some(own);
        }
        let t = scan(&ScanOptions::new(path, Appetite::Nibble), &Progress::default()).ok()?;
        (t.node(0).flags & crate::tree::F_DENIED == 0).then(|| own.max(t.node(0).mtime.into()))
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn dates() {
            assert_eq!(date("1970-01-01 00:00:00 +0000"), Some(0));
            assert_eq!(date("2024-02-29 12:00:01 +0000"), Some(1_709_208_001));
            assert_eq!(date("(null)"), None);
        }
        #[test]
        fn longest_id_owns() {
            let ids = ["com.x.app".to_string(), "com.x.app.pro".to_string()];
            assert_eq!(owner("com.x.app.pro.helper", &ids), Some(&ids[1]));
            assert_eq!(owner("com.x.app.shipit", &ids), Some(&ids[0]));
            assert_eq!(owner("com.x.apple", &ids), None);
        }
        #[test]
        fn vendors() {
            assert_eq!(vendor("com.spotify.client"), Some("com.spotify"));
            for no in ["spotify", "com.spotify", "mine.folder.name", "com..x", "com.my folder.x", "1.2.3"] {
                assert_eq!(vendor(no), None, "{no}");
            }
        }
    }
}
