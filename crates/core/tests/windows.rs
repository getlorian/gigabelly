//! Uses the real Recycle Bin and the registry of the current user. Everything made here
//! has a unique name and is removed again.
#![cfg(windows)]
use belly_core::apps::{Apps, What};
use belly_core::guard::{Guard, Stamp};
use belly_core::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// Temporary folder with its long name. CI uses an 8.3 path for it.
fn temp() -> (tempfile::TempDir, PathBuf) {
    let d = tempfile::tempdir().unwrap();
    let real = fs::canonicalize(d.path()).unwrap();
    let real = PathBuf::from(real.to_str().unwrap().trim_start_matches(r"\\?\"));
    (d, real)
}
fn put(p: &Path, text: &str) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}
fn throw(paths: &[&Path]) -> undo::Batch {
    let parts: Vec<_> = paths.iter().map(|p| diet::Loose { path: p.to_path_buf(), size: 1, files: 1, stamp: Stamp::of(p).unwrap(), app: None }).collect();
    let plan = diet::plan_loose(None, &Guard::new(), &parts);
    assert!(plan.blocked.is_empty(), "{:?}", plan.blocked);
    let out = diet::execute(None, &Guard::new(), &plan, trash::move_to_trash, |_, _, _| {});
    assert!(out.failed.is_empty(), "{:?}", out.failed);
    assert_eq!(out.trail.len(), paths.len(), "the new location was not found");
    undo::Batch { ts: 1, scan: 0, items: out.trail }
}
fn record(m: &undo::Moved) -> PathBuf {
    recycle::partner(&m.to).unwrap()
}

#[test]
fn files_and_folders_come_back() {
    let (_d, root) = temp();
    let (file, dir) = (root.join("çöp 1.txt"), root.join("folder.with.dots"));
    put(&file, "file");
    put(&dir.join("deep/er/x.txt"), "deep");
    let mut b = throw(&[&file, &dir]);
    assert!(!file.exists() && !dir.exists());
    let records: Vec<_> = b.items.iter().map(record).collect();
    assert!(b.items.iter().all(undo::in_trash) && records.iter().all(|r| r.exists()));
    // Undo data must survive serialization, as across a restart.
    b = serde_json::from_slice(&serde_json::to_vec(&b).unwrap()).unwrap();
    let r = undo::restore(&mut b, &[]);
    assert_eq!((r.count, r.failed.len(), b.items.len()), (2, 0, 0), "{:?}", r.failed);
    assert_eq!(fs::read_to_string(&file).unwrap(), "file");
    assert_eq!(fs::read_to_string(dir.join("deep/er/x.txt")).unwrap(), "deep");
    assert!(records.iter().all(|r| !r.exists()), "the records of the bin must go too");
}

#[test]
fn a_short_path_is_found_too() {
    // The path as the system gives it, which is an 8.3 name on CI.
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("short.txt");
    put(&file, "x");
    let to = trash::move_to_trash(&file).unwrap().expect("not found in the bin");
    fs::remove_file(recycle::partner(&to).unwrap()).unwrap();
    fs::remove_file(to).unwrap();
}

#[test]
fn a_taken_name_is_not_overwritten() {
    let (_d, root) = temp();
    let (file, dir) = (root.join("taken.txt"), root.join("taken"));
    put(&file, "old");
    put(&dir.join("a.txt"), "old");
    let mut b = throw(&[&file, &dir]);
    put(&file, "new");
    fs::create_dir(&dir).unwrap();
    let r = undo::restore(&mut b, &[]);
    assert_eq!((r.count, r.failed.len(), b.items.len()), (0, 2, 2));
    assert!(r.failed.iter().all(|f| f.error.starts_with("undo_taken")), "{:?}", r.failed);
    assert_eq!(fs::read_to_string(&file).unwrap(), "new");
    fs::remove_file(&file).unwrap();
    fs::remove_dir(&dir).unwrap();
    assert_eq!(undo::restore(&mut b, &[]).count, 2);
    assert_eq!(fs::read_to_string(&file).unwrap(), "old");
}

#[test]
fn the_same_name_twice() {
    let (_d, root) = temp();
    let file = root.join("same.txt");
    put(&file, "first");
    let mut first = throw(&[&file]);
    std::thread::sleep(Duration::from_millis(50));
    put(&file, "second");
    let mut second = throw(&[&file]);
    assert_ne!(first.items[0].to, second.items[0].to);
    let other = record(&second.items[0]);
    assert_eq!(undo::restore(&mut first, &[]).count, 1);
    assert_eq!(fs::read_to_string(&file).unwrap(), "first");
    assert!(other.exists(), "only the record of the restored item may go");
    fs::remove_file(&file).unwrap();
    assert_eq!(undo::restore(&mut second, &[]).count, 1);
    assert_eq!(fs::read_to_string(&file).unwrap(), "second");
}

#[test]
fn emptied_items_are_gone_not_broken() {
    let (_d, root) = temp();
    let file = root.join("emptied.txt");
    put(&file, "x");
    let mut b = throw(&[&file]);
    fs::remove_file(record(&b.items[0])).unwrap();
    fs::remove_file(&b.items[0].to).unwrap();
    assert!(!undo::in_trash(&b.items[0]));
    let r = undo::restore(&mut b, &[]);
    assert!(r.failed[0].error.starts_with("undo_lost") && b.items.is_empty(), "{:?}", r.failed);
}

/// A program registered for this user, removed again on drop.
struct Fake {
    name: String,
    key: String,
}
impl Fake {
    fn new(tag: &str, values: &[(&str, &str, &str)]) -> Fake {
        let name = format!("GigaBelly Test {tag} {}", std::process::id());
        let key = format!(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\{name}");
        let f = Fake { name, key };
        f.set("DisplayName", "REG_SZ", &format!("{} 1.2.3 (x64)", f.name));
        f.set("DisplayVersion", "REG_SZ", "1.2.3");
        f.set("EstimatedSize", "REG_DWORD", "2048");
        for (value, kind, data) in values {
            f.set(value, kind, data);
        }
        f
    }
    fn set(&self, value: &str, kind: &str, data: &str) {
        let ok = Command::new("reg").args(["add", &self.key, "/v", value, "/t", kind, "/d", data, "/f"]).output().unwrap();
        assert!(ok.status.success(), "{}", String::from_utf8_lossy(&ok.stderr));
    }
    fn listed(&self, apps: &Apps) -> Option<apps::App> {
        apps.apps.iter().find(|a| a.name.starts_with(&self.name)).cloned()
    }
}
impl Drop for Fake {
    fn drop(&mut self) {
        let _ = Command::new("reg").args(["delete", &self.key, "/f"]).output();
    }
}
fn list() -> Apps {
    apps::list(&Guard::new(), Appetite::Nibble, &|_, _| {})
}
fn system() -> String {
    format!(r"{}\System32", std::env::var("SystemRoot").unwrap())
}

#[test]
fn a_program_goes_through_its_own_uninstaller() {
    let f = Fake::new("Goes", &[]);
    // `reg delete` stands in for an uninstaller that removes its own entry.
    f.set("UninstallString", "REG_SZ", &format!(r#""{}\reg.exe" delete "{}" /f"#, system(), f.key));
    let mut all = list();
    let app = f.listed(&all).expect("not listed");
    assert_eq!((app.parts[0].what, app.parts[0].size, app.version.as_deref()), (What::Program, 2048 * 1024, Some("1.2.3")));
    assert!(all.pick(&[app.parts[0].key]).is_empty());
    let entry = app.entry.unwrap();
    let guard = Guard::new();
    assert!(!programs::gone(&entry) && programs::leftovers(&entry, &guard, Appetite::Nibble).is_empty());

    // A folder named after it, and one that only starts the same.
    let local = PathBuf::from(std::env::var("LOCALAPPDATA").unwrap());
    let (mine, other) = (local.join(&f.name), local.join(format!("{} Two", f.name)));
    put(&mine.join("settings.txt"), "x");
    put(&other.join("settings.txt"), "x");

    let removing = programs::uninstall(&entry, &guard, 0).unwrap().expect("declined");
    let start = Instant::now();
    while !programs::gone(&entry) && start.elapsed() < Duration::from_secs(30) {
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(programs::gone(&removing.entry));
    all.refresh(&guard, Appetite::Nibble);
    let left: Vec<_> = all.orphans.iter().filter(|o| o.of.as_ref() == Some(&entry)).flat_map(|o| o.parts.clone()).collect();
    let picked = all.pick(&left.iter().map(|p| p.key).collect::<Vec<_>>()).len();
    // Installed again: the same folder must no longer be offered.
    let again = Fake::new("Goes", &[("UninstallString", "REG_SZ", "x")]);
    let claimed = all.pick(&left.iter().map(|p| p.key).collect::<Vec<_>>()).len();
    drop(again);
    fs::remove_dir_all(&mine).unwrap();
    fs::remove_dir_all(&other).unwrap();
    assert!(f.listed(&all).is_none());
    assert_eq!(left.iter().map(|p| (p.path.clone(), p.risky)).collect::<Vec<_>>(), [(mine, true)]);
    assert_eq!((picked, claimed), (1, 0));
}

#[test]
fn what_cannot_be_started_is_refused() {
    let word = |r: std::io::Result<Option<programs::Removing>>| r.err().map(|e| trouble::word(&e));
    let guard = Guard::new();
    let f = Fake::new("Stays", &[("UninstallString", "REG_SZ", r"C:\gigabelly-missing\un.exe")]);
    let entry = f.listed(&list()).unwrap().entry.unwrap();
    assert_eq!(word(programs::uninstall(&entry, &guard, 0)), Some("no_uninstaller"));
    f.set("UninstallString", "REG_SZ", &format!(r"{}\cmd.exe /c exit", system()));
    assert_eq!(word(programs::uninstall(&entry, &guard, 0)), Some("stale_plan"), "the entry changed after it was shown");
    let entry = f.listed(&list()).unwrap().entry.unwrap();
    assert_eq!(word(programs::uninstall(&entry, &guard, 0)), Some("no_uninstaller"));
    f.set("NoRemove", "REG_DWORD", "1");
    let app = f.listed(&list()).unwrap();
    assert_eq!(app.locked, Some(guard::Refusal::NoRemove));
    assert_eq!(word(programs::uninstall(&app.entry.unwrap(), &guard, 0)), Some("no_uninstaller"));
    f.set("SystemComponent", "REG_DWORD", "1");
    assert!(f.listed(&list()).is_none());
}

#[test]
fn a_running_program_is_not_uninstalled() {
    let (_d, root) = temp();
    let exe = root.join("nap.exe");
    fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
    let f = Fake::new("Runs", &[("UninstallString", "REG_SZ", &format!("\"{}\"", exe.display())), ("InstallLocation", "REG_SZ", root.to_str().unwrap())]);
    let entry = f.listed(&list()).unwrap().entry.unwrap();
    let mut child = Command::new(&exe).args(["--exact", "napper"]).env("BELLY_NAP", "1").stdout(std::process::Stdio::null()).spawn().unwrap();
    std::thread::sleep(Duration::from_millis(500));
    let r = programs::uninstall(&entry, &Guard::new(), 0);
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(r.err().map(|e| trouble::word(&e)), Some("app_running"));
    let kept = programs::uninstall(&entry, &Guard::new().keep([root]), 0);
    assert_eq!(kept.err().map(|e| trouble::word(&e)), Some("app_kept"));
}

#[test]
fn napper() {
    if std::env::var_os("BELLY_NAP").is_some() {
        std::thread::sleep(Duration::from_secs(20));
    }
}

#[test]
fn icons_become_pictures() {
    let f = Fake::new("Icon", &[("UninstallString", "REG_SZ", "x"), ("DisplayIcon", "REG_SZ", &format!(r"{}\explorer.exe,0", std::env::var("SystemRoot").unwrap()))]);
    let png = programs::icon(&f.listed(&list()).unwrap().id).unwrap();
    assert!(png.starts_with(b"\x89PNG") && png.len() > 500);
    assert!(programs::icon(r"u\gigabelly-none").is_none() && programs::icon("odd").is_none());
}

#[test]
fn icons_are_found_without_an_entry() {
    let (_t, dir) = temp();
    std::fs::copy(format!(r"{}\explorer.exe", std::env::var("SystemRoot").unwrap()), dir.join("main.exe")).unwrap();
    let folder = dir.to_str().unwrap();
    for (tag, icon) in [("No icon", String::new()), ("Lost icon", format!(r"{folder}\gone.ico"))] {
        let f = Fake::new(tag, &[("UninstallString", "REG_SZ", "x"), ("InstallLocation", "REG_SZ", folder), ("DisplayIcon", "REG_SZ", &icon)]);
        let png = programs::icon(&f.listed(&list()).unwrap().id).unwrap();
        assert!(png.starts_with(b"\x89PNG") && png.len() > 500, "{tag}");
    }
}

/// Moves within one disk, which the engine allows. Choosing another one is up to the caller.
#[test]
fn a_moved_folder_is_complete_and_only_then_erased() {
    // Not in the temporary folder: that is in AppData, where nothing may be moved from.
    let d = tempfile::Builder::new().prefix("move").tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let real = fs::canonicalize(d.path()).unwrap();
    let root = PathBuf::from(real.to_str().unwrap().trim_start_matches(r"\\?\"));
    put(&root.join(r"from\film\çöp.txt"), "one");
    put(&root.join(r"from\film\sub\two.txt"), "two");
    fs::create_dir(root.join("to")).unwrap();
    let disk = disks::Disk { name: "To".into(), mount: root.join("to").to_string_lossy().into(), fs: "NTFS".into(), total: 1 << 40, free: 1 << 39, used: 1 << 39, removable: true };
    let tree = scan(&ScanOptions::new(root.join("from"), Appetite::Nibble), &Progress::default()).unwrap();
    let film = tree.find(&tree.root_path.join("film")).unwrap();
    let job = relocate::prepare(diet::plan(&tree, &Guard::new(), &[film], None, None), &disk);
    assert!(job.fits && job.blocked.is_empty(), "{:?}", job.blocked);
    let from = root.join("from").to_string_lossy().into_owned();

    // A file that is being written to is not copied.
    let open = fs::OpenOptions::new().append(true).open(root.join(r"from\film\sub\two.txt")).unwrap();
    assert!(relocate::copy(&job.items[0], &from, &disk, &Default::default()).is_err());
    drop(open);

    let copy = relocate::copy(&job.items[0], &from, &disk, &Default::default()).unwrap();
    assert_eq!(fs::read_to_string(copy.path.join(r"sub\two.txt")).unwrap(), "two");
    let mut b = throw(&[&root.join(r"from\film")]);
    b.items[0].copy = Some(copy.clone());
    let trash = b.items[0].to.clone();
    let record = record(&b.items[0]);

    // Without the copy, the one in the bin may be the last.
    fs::rename(&copy.path, root.join("away")).unwrap();
    let (out, left) = erase::erase(b.items, &Guard::new(), |_| {});
    assert!(out.count == 0 && left.len() == 1 && trash.exists());
    fs::rename(root.join("away"), &copy.path).unwrap();
    let (out, left) = erase::erase(left, &Guard::new(), |_| {});
    assert!(out.count == 1 && left.is_empty() && !trash.exists() && !record.exists(), "{:?}", out.failed);
}

#[test]
fn personal_folders_are_protected_where_they_are_now() {
    let all = folders::personal();
    assert!(!all.is_empty());
    let g = Guard::new();
    for d in &all {
        assert!(g.check_location(d).is_err(), "{}", d.display());
    }
    let home = guard::home().unwrap();
    assert!(all.contains(&folders::downloads(&home)));
    assert_eq!(folders::downloads(Path::new(r"D:\ada")), Path::new(r"D:\ada\Downloads"));
}

#[test]
fn the_disk_tells_its_condition() {
    let h = health::read();
    println!("{h:?}");
    assert_ne!(h.drive.state, health::State::Unknown);
}

#[test]
fn startup_entries_follow_the_switch_of_the_user() {
    const RUN: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    const SWITCH: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
    let name = format!("BellyTest{}", std::process::id());
    let reg = |args: &[&str]| assert!(Command::new("reg").args(args).output().unwrap().status.success(), "{args:?}");
    let listed = || startup::list().iter().any(|s| s.name == name);
    reg(&["add", RUN, "/v", &name, "/d", r"C:\BellyTest\none.exe /min", "/f"]);
    let on = listed();
    reg(&["add", SWITCH, "/v", &name, "/t", "REG_BINARY", "/d", "030000000000000000000000", "/f"]);
    let off = listed();
    reg(&["delete", RUN, "/v", &name, "/f"]);
    reg(&["delete", SWITCH, "/v", &name, "/f"]);
    assert!(on && !off, "{on} {off}");
}
