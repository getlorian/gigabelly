//! Installed apps, their files around the home folder, and leftovers of removed
//! apps. Windows programs have their own uninstallers, and deleting their folders would
//! break uninstallation. They are listed by [`crate::programs`].
//!
//! Ownership is decided by bundle id. A name match is a guess and is marked as one.

use crate::diet::Loose;
use crate::guard::{Guard, Refusal, Stamp};
use crate::programs::{self, Entry};
use crate::stores::{self, Managed, Store};
use crate::{scan, Appetite, Progress, ScanOptions};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

static KEY: AtomicU32 = AtomicU32::new(1);
pub(crate) fn next_key() -> u32 {
    KEY.fetch_add(1, Relaxed)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum What {
    App,
    /// A Windows program, or an app managed by a store. Only its uninstaller or its store
    /// may remove it, so it can never be part of a plan. Its path may be empty.
    Program,
    Cache,
    Logs,
    /// Window positions and similar UI state.
    State,
    /// Settings, sign-ins, maybe documents.
    Data,
    /// Launch agent: starts a program at login.
    Agent,
}

#[derive(Clone, Debug, Serialize)]
pub struct Part {
    /// Never reused, so keys from an old list cannot refer to new entries.
    pub key: u32,
    pub path: PathBuf,
    pub what: What,
    pub size: u64,
    pub files: u32,
    /// Matched by name only, or may contain user-created files. Never preselected.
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
    /// Last opened, Unix seconds. `None` means unknown, not never.
    pub used: Option<u64>,
    pub locked: Option<Refusal>,
    /// Windows only.
    pub maker: Option<String>,
    pub version: Option<String>,
    /// The app itself is first.
    pub parts: Vec<Part>,
    /// Registry entry of a Windows program.
    #[serde(skip)]
    pub entry: Option<Entry>,
    /// The store that has to remove it.
    pub store: Option<Store>,
    #[serde(skip)]
    pub managed: Option<Managed>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Orphan {
    pub id: String,
    pub parts: Vec<Part>,
    /// The Windows program that left this.
    #[serde(skip)]
    pub of: Option<Entry>,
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

    /// The chosen parts, as far as they may be moved to the trash.
    pub fn pick(&self, keys: &[u32]) -> Vec<Loose> {
        // A program may have been installed again since its leftovers were listed.
        let installed = if self.orphans.iter().any(|o| o.of.is_some()) { programs::read() } else { None };
        let kept = self.orphans.iter().filter(|o| o.of.is_some()).flat_map(|o| &o.parts);
        let claimed: Vec<u32> = kept.filter(|p| installed.as_ref().is_none_or(|i| !programs::unclaimed(&p.path.to_string_lossy(), i))).map(|p| p.key).collect();
        self.parts()
            .filter(|p| keys.contains(&p.key) && p.what != What::Program && !claimed.contains(&p.key))
            .map(|p| Loose { path: p.path.clone(), size: p.size, files: p.files, stamp: p.stamp.clone(), app: p.app.clone() })
            .collect()
    }

    /// Drops what is gone since the list was made. Data of a removed app that is still
    /// there moves to `orphans`.
    pub fn refresh(&mut self, guard: &Guard, appetite: Appetite) {
        let there = |p: &Part| std::fs::symlink_metadata(&p.path).is_ok();
        self.orphans.iter_mut().for_each(|o| o.parts.retain(there));
        let orphans = &mut self.orphans;
        self.apps.retain_mut(|a| {
            if let Some(e) = &a.entry {
                if !programs::gone(e) {
                    return true;
                }
                orphans.push(Orphan { id: a.name.clone(), parts: programs::leftovers(e, guard, appetite), of: a.entry.take() });
                return false;
            }
            if let Some(m) = &a.managed {
                if !m.gone() {
                    return true;
                }
                // Only shortcuts to it can be left.
                a.parts.retain(|p| p.what != What::Program);
            }
            a.parts.retain(there);
            if a.managed.is_none() && a.parts.first().is_some_and(|p| p.what == What::App) {
                return true;
            }
            // The app was removed but some of its data was deliberately kept.
            orphans.push(Orphan { id: a.name.clone(), parts: std::mem::take(&mut a.parts), of: None });
            false
        });
        self.orphans.retain(|o| !o.parts.is_empty());
        if self.orphans.iter().any(|o| o.of.is_some()) {
            let installed = programs::read();
            self.orphans.retain(|o| {
                let free = |p: &Part| installed.as_ref().is_some_and(|i| programs::unclaimed(&p.path.to_string_lossy(), i));
                o.of.is_none() || o.parts.iter().all(free)
            });
        }
    }

    /// Takes over leftovers of removed programs from an older list. They can only be
    /// found while the entry of the program is known.
    pub fn inherit(&mut self, old: Apps) {
        self.orphans.extend(old.orphans.into_iter().filter(|o| o.of.is_some()));
    }
}

/// The entry of an app that a store manages. `more` are shortcuts to it.
fn managed(m: &Managed, more: Vec<Part>, guard: &Guard, appetite: Appetite) -> App {
    let measure = |dir: &PathBuf| scan(&ScanOptions::new(dir, appetite), &Progress::default()).map_or((0, 0), |t| (t.node(0).size, t.node(0).files));
    let (size, files) = std::iter::once(&m.folder).chain(&m.extra).filter(|d| d.is_dir()).map(measure).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    let own = Part { key: next_key(), path: m.folder.clone(), what: What::Program, size, files, risky: false, stamp: Stamp::default(), app: None };
    App {
        id: m.key(), name: m.name.clone(), used: m.used, maker: None, version: None, entry: None,
        locked: held(m, guard).then_some(Refusal::Kept),
        parts: std::iter::once(own).chain(more).collect(),
        store: Some(m.store), managed: Some(m.clone()),
    }
}
/// Whether it is on the user's own list. Other refusals are about the trash, which is not used.
pub fn held(m: &Managed, guard: &Guard) -> bool {
    guard.check_location(&m.folder) == Err(Refusal::Kept)
}
fn glimpse(m: &Managed) -> Glance {
    Glance { path: m.key().into(), name: m.name.clone(), id: String::new() }
}

/// An installed app before its size is measured.
#[derive(Clone, Debug, Serialize)]
pub struct Glance {
    /// The `id` of the entry for a Windows program or a managed app.
    pub path: PathBuf,
    pub name: String,
    /// Bundle id. Empty on Windows.
    pub id: String,
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn list(_: &Guard, _: Appetite, _: &dyn Fn(u64, u64)) -> Apps {
    Apps::default()
}
#[cfg(not(any(windows, target_os = "macos")))]
pub fn glance() -> Vec<Glance> {
    vec![]
}

#[cfg(windows)]
pub fn list(guard: &Guard, appetite: Appetite, tell: &dyn Fn(u64, u64)) -> Apps {
    let mut all = programs::list(guard, appetite, tell);
    let known: Vec<PathBuf> = all.apps.iter().filter_map(|a| Some(a.parts.first()?.path.clone())).collect();
    all.apps.extend(unlisted(&known).iter().map(|m| managed(m, vec![], guard, appetite)));
    all
}
#[cfg(windows)]
pub fn glance() -> Vec<Glance> {
    let mut all = programs::glance();
    all.extend(unlisted(&[]).iter().filter(|m| !all.iter().any(|g| g.name.eq_ignore_ascii_case(&m.name))).map(glimpse).collect::<Vec<_>>());
    all
}
/// Managed apps that are not in one of these folders of registered programs.
#[cfg(windows)]
fn unlisted(known: &[PathBuf]) -> Vec<Managed> {
    let same = |a: &Path, b: &Path| a.to_string_lossy().replace('/', "\\").eq_ignore_ascii_case(&b.to_string_lossy());
    stores::installed().into_iter().filter(|m| !known.iter().any(|k| same(&m.folder, k))).collect()
}

#[cfg(target_os = "macos")]
pub use mac::{face, glance, list, Face};

#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use crate::guard::home;
    use std::collections::{BTreeMap, HashSet};
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::MetadataExt;
    use std::process::Command;

    /// Per-app folders in `~/Library`: folder, kind, risky flag, name suffix to strip.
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
        let games = stores::installed();
        let apps = home().map(|h| installed(&h)).unwrap_or_default().into_iter().filter(|f| !starts(&f.path, &games));
        apps.map(|f| Glance { name: title(&f.path), path: f.path, id: f.id }).chain(games.iter().map(glimpse)).collect()
    }

    /// Where the icon of an app comes from.
    #[derive(Debug, PartialEq, Eq)]
    pub enum Face {
        App(PathBuf),
        /// A portrait cover picture.
        Cover(PathBuf),
    }
    /// `app` is the path of an app or the key of a managed one. Shortcuts that Steam creates
    /// all carry the icon of Steam, so the picture of their game is used instead.
    pub fn face(app: &Path) -> Option<Face> {
        let steam = |id: &str| stores::steam_cover(&stores::steam_folder()?, id).map(Face::Cover);
        let managed = |key: &str| {
            let m = stores::installed().into_iter().find(|m| m.key() == key)?;
            bundle_in(&m.folder, 2).map(Face::App).or_else(|| if m.store == Store::Steam { steam(&m.id) } else { None })
        };
        if !app.is_absolute() {
            return managed(app.to_str()?);
        }
        let game = shortcut(app).and_then(|id| managed(&format!("{:?}:{id}", Store::Steam)).or_else(|| steam(&id)));
        Some(game.unwrap_or_else(|| Face::App(app.into())))
    }
    /// Id of the Steam game this app only starts.
    fn shortcut(app: &Path) -> Option<String> {
        stores::steam_target(&std::fs::read_to_string(app.join("Contents/MacOS/run.sh")).ok()?)
    }
    /// Shortcuts to installed games are shown as part of the game.
    fn starts(app: &Path, managed: &[Managed]) -> bool {
        shortcut(app).is_some_and(|id| managed.iter().any(|m| m.store == Store::Steam && m.id == id))
    }
    /// The first app with an icon of its own, nearest folders first.
    fn bundle_in(dir: &Path, depth: usize) -> Option<PathBuf> {
        let mut inside = folders(dir);
        inside.sort();
        let drawn = |p: &&PathBuf| is_app(p) && info(p).is_some_and(|i| i.contains_key("CFBundleIconFile") || i.contains_key("CFBundleIconName"));
        if let Some(app) = inside.iter().find(drawn) {
            return Some(app.clone());
        }
        inside.iter().filter(|p| depth > 0 && !is_app(p)).find_map(|p| bundle_in(p, depth - 1))
    }

    fn title(app: &Path) -> String {
        app.file_stem().unwrap_or_default().to_string_lossy().into_owned()
    }

    /// `tell` receives the number of apps measured so far and the total.
    pub fn list(guard: &Guard, appetite: Appetite, tell: &dyn Fn(u64, u64)) -> Apps {
        let Some(home) = home() else { return Apps::default() };
        let games = stores::installed();
        let (shortcuts, found): (Vec<_>, Vec<_>) = installed(&home).into_iter().partition(|f| starts(&f.path, &games));
        let total = (found.len() + games.len()) as u64;
        let ids: Vec<String> = found.iter().map(|f| f.id.clone()).filter(|i| !i.is_empty()).collect();
        let rooms = rooms(&home.join("Library"));
        let used = last_used(&found);

        let mut apps: Vec<App> = found
            .iter()
            .zip(used)
            .enumerate()
            .filter_map(|(i, (f, used))| {
                tell(i as u64, total);
                let mut parts = vec![part(&f.path, What::App, false, None, appetite)?];
                // Another installed copy still uses this data.
                let twin = found.iter().any(|o| o.path != f.path && o.id == f.id);
                for (path, place, entry) in rooms.iter().filter(|_| !twin) {
                    let (dir, what, risky, _) = PLACES[*place];
                    let by_id = !f.id.is_empty() && owner(entry, &ids) == Some(&f.id);
                    let by_name = BY_NAME.contains(&dir)
                        && f.names.contains(entry)
                        && !found.iter().any(|o| o.path != f.path && o.names.contains(entry));
                    if (by_id || by_name) && guard.check_location(path).is_ok() {
                        // A folder matched by name may belong to another app.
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
                    maker: None,
                    version: None,
                    parts,
                    entry: None,
                    store: None,
                    managed: None,
                })
            })
            .collect();
        for (i, m) in games.iter().enumerate() {
            tell((found.len() + i) as u64, total);
            let mine = shortcuts.iter().filter(|s| starts(&s.path, std::slice::from_ref(m)));
            let more = mine.filter_map(|s| part(&s.path, What::App, false, None, appetite)).collect();
            apps.push(managed(m, more, guard, appetite));
        }
        apps.sort_by_key(|a| std::cmp::Reverse(a.parts.iter().map(|p| p.size).sum::<u64>()));
        let orphans = orphans(guard, &found, &rooms, appetite);
        Apps { apps, orphans }
    }

    /// Every entry of the per-app folders: path, index into PLACES, lowercase id-like name.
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

    /// Returns the longest installed app id that prefixes this name, so that files
    /// of `com.x.app.pro` are not assigned to `com.x.app`.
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
                    // Some vendors install into their own subfolder.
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
            // iPhone apps on a Mac are nested inside a `Wrapper` folder.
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
        Some(Part { key: next_key(), path: path.into(), what, size, files, risky, stamp, app: app.map(Into::into) })
    }

    /// Reads the last-opened date of each app from Spotlight.
    fn last_used(apps: &[Found]) -> Vec<Option<u64>> {
        let none = vec![None; apps.len()];
        if apps.is_empty() {
            return none;
        }
        let Ok(out) = Command::new("/usr/bin/mdls").args(["-raw", "-name", "kMDItemLastUsedDate"]).args(apps.iter().map(|a| &a.path)).output() else { return none };
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let dates: Vec<_> = text.split('\0').map(date).collect();
        // Requires one value per app; otherwise values cannot be matched to apps.
        if dates.len() == apps.len() { dates } else { none }
    }
    /// Converts "2026-03-01 09:30:00 +0000" to Unix seconds.
    pub(super) fn date(s: &str) -> Option<u64> {
        let mut n = s.get(..19)?.split(['-', ' ', ':']).map(|x| x.parse::<i64>().ok());
        let mut next = || n.next().flatten();
        let (y, m, d, h, min, sec) = (next()?, next()?, next()?, next()?, next()?, next()?);
        // Days since 1970, counting years from March so that leap days come last.
        let (y, m) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
        let days = 365 * y + y / 4 - y / 100 + y / 400 + (153 * m + 2) / 5 + d - 1 - 719_468;
        u64::try_from(days * 86_400 + h * 3600 + min * 60 + sec).ok()
    }

    /// Returns "com.vendor" for "com.vendor.app.helper", or `None` if `id` does not
    /// look like a bundle id.
    pub(super) fn vendor(id: &str) -> Option<&str> {
        let mut dots = id.match_indices('.').map(|(i, _)| i);
        let (first, second) = (dots.next()?, dots.next()?);
        let tld = &id[..first];
        let known = matches!(tld, "com" | "org" | "net" | "app" | "dev" | "info" | "xyz") || tld.len() == 2 && tld.bytes().all(|b| b.is_ascii_lowercase());
        let clean = id.split('.').all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
        (known && clean).then(|| &id[..second])
    }

    /// Files whose vendor has nothing installed anymore. Errs toward missing some,
    /// to avoid flagging a helper, a command line tool or an app on another disk.
    fn orphans(guard: &Guard, found: &[Found], rooms: &[(PathBuf, usize, String)], appetite: Appetite) -> Vec<Orphan> {
        // Spotlight also finds apps in unusual places. If it does not list at least
        // 90% of the apps found here, its index cannot be trusted.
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
        // Drivers and services may have no app, only system-wide files.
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
            // A login item without an app may belong to a tool installed another way.
            let Some(v) = vendor(entry).filter(|v| *v != "com.apple" && !vendors.contains(*v)) else { continue };
            if what == What::Agent {
                alive.insert(v.to_string());
                continue;
            }
            if guard.check_location(path).is_err() {
                continue;
            }
            if newest(path).is_none_or(|t| now.saturating_sub(t) < MONTH) {
                // Recently written to, so it is still in use.
                alive.insert(v.to_string());
                continue;
            }
            by_id.entry(entry.clone()).or_default().extend(part(path, what, true, None, appetite));
        }
        let mut out: Vec<Orphan> = by_id
            .into_iter()
            .filter(|(id, _)| vendor(id).is_some_and(|v| !alive.contains(v)))
            .map(|(id, parts)| Orphan { id, parts, of: None })
            .filter(|o| o.parts.iter().map(|p| p.size).sum::<u64>() >= 100_000)
            .collect();
        out.sort_by_key(|o| std::cmp::Reverse(o.parts.iter().map(|p| p.size).sum::<u64>()));
        out
    }
    /// Newest modification time of the path or anything in it, Unix seconds.
    /// `None` when unreadable.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_never_enter_a_plan() {
        let d = tempfile::tempdir().unwrap();
        let part = |what| Part { key: next_key(), path: d.path().into(), what, size: 1, files: 1, risky: false, stamp: Stamp::of(d.path()).unwrap(), app: None };
        let app = |what, entry| App { id: "x".into(), name: "x".into(), used: None, locked: None, maker: None, version: None, parts: vec![part(what), part(What::Data)], entry, store: None, managed: None };
        let mut list = Apps { apps: vec![app(What::Program, Some(Entry::default())), app(What::App, None)], orphans: vec![] };
        let keys: Vec<u32> = list.parts().map(|p| p.key).collect();
        assert_eq!((list.pick(&keys).len(), list.pick(&keys[..1]).len(), list.pick(&[]).len()), (3, 0, 0));

        // Leftovers are only offered while the program list can be read, so only on Windows.
        list.orphans.push(Orphan { id: "y".into(), parts: vec![part(What::Data)], of: Some(Entry { id: "u\\gigabelly-none".into(), ..Entry::default() }) });
        let key = list.orphans[0].parts[0].key;
        assert_eq!(list.pick(&[key]).len(), usize::from(cfg!(windows)));
    }
}
