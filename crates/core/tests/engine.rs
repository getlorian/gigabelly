#![cfg(unix)]
use belly_core::guard::{Guard, Refusal};
use belly_core::*;
use std::fs;
use std::path::{Path, PathBuf};

fn put(p: &Path, len: usize, byte: u8) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, vec![byte; len]).unwrap();
}
fn scan_dir(p: &Path) -> Tree {
    scan(&ScanOptions::new(p, Appetite::Normal), &Progress::default()).unwrap()
}
fn du(p: &Path) -> u64 {
    use std::os::unix::fs::MetadataExt;
    let m = fs::symlink_metadata(p).unwrap();
    if m.is_dir() { fs::read_dir(p).unwrap().map(|e| du(&e.unwrap().path())).sum() } else { m.blocks() * 512 }
}

#[test]
fn matches_the_filesystem() {
    let d = tempfile::tempdir().unwrap();
    for i in 0..700 {
        put(&d.path().join(format!("a/{}/çöp {i}.bin", i % 7)), 1 + i * 37, 1);
    }
    std::os::unix::fs::symlink("/", d.path().join("a/escape")).unwrap();
    let t = scan_dir(d.path());
    assert_eq!(t.node(0).files, 701);
    assert_eq!(t.node(0).size, du(d.path()));
}

#[test]
fn hard_links_count_once() {
    let d = tempfile::tempdir().unwrap();
    put(&d.path().join("one"), 1_000_000, 1);
    let single = scan_dir(d.path()).node(0).size;
    fs::hard_link(d.path().join("one"), d.path().join("two")).unwrap();
    assert_eq!(scan_dir(d.path()).node(0).size, single);
}

#[test]
fn clones_are_found_by_content_only() {
    let d = tempfile::tempdir().unwrap();
    let mut data: Vec<u8> = (0..3_000_000u32).map(|i| (i % 251) as u8).collect();
    fs::write(d.path().join("a.mov"), &data).unwrap();
    fs::write(d.path().join("b.mov"), &data).unwrap();
    // Same size and edges, one different byte in the middle.
    data[1_500_000] ^= 1;
    fs::write(d.path().join("fake.mov"), &data).unwrap();
    let t = scan_dir(d.path());
    let g = dupes::find(&t, &Guard::new(), 1_000_000, 4, &Default::default());
    assert_eq!(g.len(), 1);
    assert_eq!((g[0].files.len(), g[0].waste), (2, 3_000_000));

    // Selecting every copy must still keep one.
    let p = diet::plan(&t, &Guard::new(), &g[0].files, Some(&g), None);
    assert_eq!(p.items.len(), 1);
    assert_eq!(p.blocked[0].reason, Refusal::LastCopy);
}

#[cfg(target_os = "macos")]
#[test]
fn apfs_clones_are_not_waste() {
    let d = tempfile::tempdir().unwrap();
    put(&d.path().join("a.mov"), 3_000_000, 7);
    let ok = std::process::Command::new("/bin/cp").arg("-c")
        .args([d.path().join("a.mov"), d.path().join("b.mov")]).status().unwrap().success();
    assert!(ok);
    let t = scan_dir(d.path());
    assert!(dupes::find(&t, &Guard::new(), 1_000_000, 4, &Default::default()).is_empty());
    // The second one takes no space.
    assert_eq!(t.shared, t.node(t.find(&t.root_path.join("b.mov")).unwrap()).size);
    put(&d.path().join("b.mov"), 3_000_000, 8);
    assert_eq!(scan_dir(d.path()).shared, 0);
}

#[test]
fn diet_only_takes_what_was_planned_and_unchanged() {
    let d = tempfile::tempdir().unwrap();
    for f in ["x/old.bin", "x/deep/more.bin", "edited.bin", "real/keep.bin"] {
        put(&d.path().join(f), 5000, 1);
    }
    let mut t = scan_dir(d.path());
    let root = t.root_path.clone();
    let id = |t: &Tree, p: &str| t.find(&root.join(p)).unwrap();
    let ids = [id(&t, "x"), id(&t, "x/deep/more.bin"), id(&t, "edited.bin"), id(&t, "real/keep.bin"), 0];
    let g = Guard::new();
    let plan = diet::plan(&t, &g, &ids, None, None);
    assert_eq!(plan.items.len(), 3, "child of a picked folder is not listed twice");
    assert_eq!(plan.blocked.len(), 0, "root was an ancestor of everything? {:?}", plan.blocked);

    // Between plan and execution, edit one file and replace one parent with a symlink.
    let f = fs::File::options().write(true).open(root.join("edited.bin")).unwrap();
    f.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(50)).unwrap();
    fs::rename(root.join("real"), root.join("moved")).unwrap();
    std::os::unix::fs::symlink(root.join("moved"), root.join("real")).unwrap();

    let took = std::cell::RefCell::new(vec![]);
    let out = diet::execute(Some(&mut t), &g, &plan, |p| { took.borrow_mut().push(p.to_path_buf()); Ok(None) }, |_, _, _| {});
    assert_eq!(*took.borrow(), vec![root.join("x")]);
    assert_eq!(out.failed.len(), 2);
    assert!(root.join("moved/keep.bin").exists());
}

#[test]
fn rules_need_evidence() {
    let d = tempfile::tempdir().unwrap();
    let home = fs::canonicalize(d.path()).unwrap();
    for f in [
        "dev/app/node_modules/x/i.js", "dev/notes/node_modules/x/i.js", "dev/rs/target/debug/a", "dev/shooting/target/a",
        ".vscode/ext/node_modules/a.js", "Library/Application Support/Slack/Cache/a", "Library/Application Support/Slack/Code Cache/a",
        "Library/Application Support/Slack/GPUCache/a", "Library/Application Support/Game/Cache/save", "Library/pnpm/store/v3/x", "Library/Caches/com.thing/blob", "Library/Caches/com.apple.x/blob", "Downloads/a.dmg",
        "AppData/Local/uv/cache/a", "AppData/Local/Yarn/Cache/a", "AppData/Local/Yarn/Berry/cache/a", "AppData/Local/go-build/a",
        "AppData/Roaming/Apple Computer/MobileSync/Backup/1/a", "Apple/MobileSync/Backup/2/a",
    ] {
        put(&home.join(f), 2_000_000, 1);
    }
    for f in ["dev/app/package.json", "dev/rs/Cargo.toml", ".vscode/ext/package.json"] {
        put(&home.join(f), 1, 1);
    }
    let t = scan_dir(&home);
    let f = rules::suggest(&t, &Guard::for_home(Some(home.clone())), Some(&home), now_secs() + 30 * 86_400);
    let count = |r: &str| f.iter().find(|f| f.rule == r).map_or(0, |f| f.items.len());
    assert_eq!(["node_modules", "build_output", "app_cache", "installers", "pkg_cache", "phone_backup"].map(count), [1, 1, 4, 1, 4, 2]);
    assert_eq!(f.iter().find(|f| f.rule == "pnpm_store").map(|f| f.risk), Some(rules::Risk::Info));

    // A project that is being worked on is never offered as safe.
    let f = rules::suggest(&t, &Guard::for_home(Some(home.clone())), Some(&home), now_secs());
    let risk = |r: &str| f.iter().find(|f| f.rule == r).map(|f| (f.risk, f.items.len()));
    assert_eq!((risk("node_modules"), risk("build_output"), risk("recent_projects")), (None, None, Some((rules::Risk::Careful, 2))));
}

#[test]
fn a_saved_scan_comes_back_the_same_or_not_at_all() {
    let d = tempfile::tempdir().unwrap();
    for i in 0..300 {
        put(&d.path().join(format!("a/{}/çöp {i}.mov", i % 7)), 1 + i * 37, 1);
    }
    let mut t = scan_dir(d.path());
    let gone = t.find(&t.root_path.join("a/3")).unwrap();
    t.remove(gone);
    // Files of older versions have no balance.
    assert_eq!(cache::decode(&cache::encode(&t).unwrap()).unwrap().balance, None);
    t.balance = Some(balance::Balance::new(907, 138, 760, 812));
    let file = cache::encode(&t).unwrap();
    let u = cache::decode(&file).unwrap();
    assert_eq!(u.balance, t.balance);
    assert_eq!((u.len(), u.scanned_at, &u.root_path), (t.len(), t.scanned_at, &t.root_path));
    for (id, n) in t.iter() {
        assert_eq!(t.path(id), u.path(id));
        assert_eq!(format!("{n:?}"), format!("{:?}", u.node(id)));
    }
    assert!(u.is_gone(gone));
    // A truncated file or a flipped bit must be rejected, not partially read.
    for cut in [0, 7, 39, 40, file.len() / 2, file.len() - 1] {
        assert!(cache::decode(&file[..cut]).is_none());
    }
    for at in (0..file.len()).step_by(97) {
        let mut bad = file.clone();
        bad[at] ^= 4;
        assert!(cache::decode(&bad).is_none(), "byte {at}");
    }
}

#[test]
fn skipped_folders_are_not_counted_and_not_carried_off() {
    let d = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(d.path()).unwrap();
    put(&root.join("dev/Thesis/a.bin"), 500_000, 1);
    put(&root.join("dev/other.bin"), 5000, 1);
    let mut o = ScanOptions::new(&root, Appetite::Normal);
    o.skip = vec![root.join("dev/Thesis"), "/somewhere/else".into()];
    let t = scan(&o, &Progress::default()).unwrap();
    assert_eq!(t.node(0).files, 1);
    assert_eq!(t.skipped.len(), 1, "places outside this scan change nothing about it");
    let g = Guard::new().keep([root.join("dev/Thesis")]);
    let p = diet::plan(&t, &g, &[t.find(&root.join("dev")).unwrap()], None, None);
    assert_eq!((p.items.len(), p.blocked[0].reason), (0, Refusal::Kept));

    let a = history::Snapshot::take(&t, 1, 0);
    assert!(!a.comparable(&history::Snapshot::take(&scan_dir(&root), 2, 0)));
    // Two disks used at the same path. Entries of older versions do not name the disk.
    let on = |disk: &str| history::Snapshot { disk: disk.into(), ..a.clone() };
    assert!(!on("USB|1").comparable(&on("USB|2")) && on("USB|1").comparable(&on("")));
    // A skipped folder chosen as the root is still scanned.
    o.root = root.join("dev/Thesis");
    assert_eq!(scan(&o, &Progress::default()).unwrap().node(0).files, 1);
}

#[test]
fn an_old_scan_admits_what_it_missed() {
    let d = tempfile::tempdir().unwrap();
    put(&d.path().join("work/old.bin"), 5000, 1);
    put(&d.path().join("same/old.bin"), 5000, 1);
    let t = scan_dir(d.path());
    put(&d.path().join("work/new.bin"), 90_000, 1);
    let ids: Vec<_> = ["work", "same"].iter().map(|n| t.find(&t.root_path.join(n)).unwrap()).collect();
    let look = |p: &Path| scan(&ScanOptions::new(p, Appetite::Nibble), &Progress::default()).ok().map(|t| (t.node(0).size, t.node(0).files, t.node(0).mtime));
    let p = diet::plan(&t, &Guard::new(), &ids, None, Some(&look));
    let by = |n: &str| p.items.iter().find(|i| i.path.ends_with(n)).unwrap();
    assert!(by("work").changed && by("work").files == 2 && by("work").size > 90_000);
    assert!(!by("same").changed);
    assert_eq!(p.total, by("work").size + by("same").size);
}

/// Fake trash folder next to the files.
fn bin(root: &Path) -> impl Fn(&Path) -> std::io::Result<Option<std::path::PathBuf>> + '_ {
    move |p| {
        let to = root.join("bin").join(p.file_name().unwrap());
        fs::create_dir_all(root.join("bin"))?;
        fs::rename(p, &to)?;
        Ok(Some(to))
    }
}

#[test]
fn undo_brings_back_only_the_same_file_and_overwrites_nothing() {
    let d = tempfile::tempdir().unwrap();
    for f in ["back.bin", "dir/deep.bin", "taken.bin", "swapped.bin", "erased.bin", "lone/x.bin"] {
        put(&d.path().join(f), 5000, 1);
    }
    let mut t = scan_dir(d.path());
    let root = t.root_path.clone();
    let before = (t.node(0).size, t.node(0).files);
    let ids: Vec<_> = ["back.bin", "dir", "taken.bin", "swapped.bin", "erased.bin", "lone/x.bin"].iter().map(|n| t.find(&root.join(n)).unwrap()).collect();
    let p = diet::plan(&t, &Guard::new(), &ids, None, None);
    let out = diet::execute(Some(&mut t), &Guard::new(), &p, bin(&root), |_, _, _| {});
    assert_eq!((out.moved.len(), t.node(0).files), (6, 0));

    put(&root.join("taken.bin"), 3, 9);
    fs::remove_file(root.join("bin/erased.bin")).unwrap();
    put(&root.join("bin/new"), 5000, 7);
    fs::rename(root.join("bin/new"), root.join("bin/swapped.bin")).unwrap();
    fs::remove_dir(root.join("lone")).unwrap();

    // Undo data must survive serialization, as across a restart.
    let batch = undo::Batch { ts: 1, scan: t.scanned_at, items: out.trail };
    let mut batch: undo::Batch = serde_json::from_slice(&serde_json::to_vec(&batch).unwrap()).unwrap();
    let r = undo::restore(&mut batch, &[]);
    r.ids.iter().for_each(|&i| t.restore(i));
    assert_eq!((r.count, r.failed.len()), (3, 3));
    assert!(root.join("back.bin").exists() && root.join("dir/deep.bin").exists() && root.join("lone/x.bin").exists());
    assert_eq!(fs::read(root.join("taken.bin")).unwrap(), [9, 9, 9]);
    assert!(!root.join("swapped.bin").exists() && root.join("bin/swapped.bin").exists());
    assert_eq!(batch.items.len(), 1, "only the one whose place is taken can still come back");
    assert_eq!((t.node(0).size, t.node(0).files), (before.0 / 2, before.1 / 2));
}

#[test]
fn several_cleanups_come_back_in_any_sensible_order() {
    let d = tempfile::tempdir().unwrap();
    for f in ["a/one.bin", "a/two.bin", "b.bin"] {
        put(&d.path().join(f), 5000, 1);
    }
    let mut t = scan_dir(d.path());
    let root = t.root_path.clone();
    let whole = (t.node(0).size, t.node(0).files);
    let mut all: Vec<undo::Batch> = vec![];
    for name in ["a/one.bin", "b.bin", "a"] {
        let id = t.find(&root.join(name)).unwrap();
        let p = diet::plan(&t, &Guard::new(), &[id], None, None);
        let out = diet::execute(Some(&mut t), &Guard::new(), &p, bin(&root), |_, _, _| {});
        undo::push(&mut all, undo::Batch { ts: 7, scan: t.scanned_at, items: out.trail });
    }
    assert_eq!(all.iter().map(|b| b.ts).collect::<Vec<_>>(), [7, 8, 9]);
    let mut all = undo::read(&serde_json::to_vec(&all).unwrap());
    let mut back = |all: &mut Vec<undo::Batch>, i: usize| {
        let newer = all.split_off(i + 1);
        let r = undo::restore(&mut all[i], &newer);
        all.extend(newer);
        r.ids.iter().for_each(|&n| t.restore(n));
        ((r.count, r.failed.first().map(|f| f.error.clone())), (t.node(0).size, t.node(0).files))
    };
    // Its folder was removed by a later cleanup, which must be undone first.
    let early = back(&mut all, 0).0;
    assert!(early.0 == 0 && early.1.unwrap().starts_with("undo_order") && !root.join("a").exists());
    assert_eq!(back(&mut all, 1).0, (1, None));
    assert_eq!(back(&mut all, 2).0, (1, None));
    assert_eq!(back(&mut all, 0), ((1, None), whole));
    assert!(["a/one.bin", "a/two.bin", "b.bin"].iter().all(|f| root.join(f).exists()));

    // The single-cleanup format of older versions is still accepted.
    let old = undo::Batch { ts: 3, scan: 1, items: vec![] };
    assert_eq!(undo::read(&serde_json::to_vec(&old).unwrap()).len(), 1);
    assert!(undo::read(b"{oops").is_empty());
}

#[test]
fn a_cleanup_waits_for_its_disk() {
    let d = tempfile::tempdir().unwrap();
    let disk = fs::canonicalize(d.path()).unwrap().join("disk");
    let to = disk.join(".Trashes/501/a");
    put(&to, 10, 1);
    let m = undo::Moved { from: disk.join("a"), stamp: guard::Stamp::of(&to).unwrap(), volume: belly_core::disks::volume(&to), to, size: 10, files: 1, id: None, copy: None };
    let mut all = vec![undo::Batch { ts: 1, scan: 0, items: vec![m] }];
    let gone = d.path().join("unplugged");
    fs::rename(&disk, &gone).unwrap();

    undo::push(&mut all, undo::Batch { ts: 2, scan: 0, items: vec![] });
    assert_eq!(all[0].ts, 1, "another cleanup must not drop it");
    let r = undo::restore(&mut all[0], &[]);
    assert!(r.failed[0].error.starts_with("undo_away") && all[0].items.len() == 1);
    let (out, left) = belly_core::erase::erase(all[0].items.clone(), &Guard::new(), |_| {});
    assert!(out.failed[0].error.starts_with("undo_away") && left.len() == 1);
    assert!(!disk.exists());

    fs::rename(&gone, &disk).unwrap();
    // Another disk at the same path, and the same one under a new device number.
    #[cfg(target_os = "macos")]
    {
        let mut other = all[0].items[0].clone();
        assert!(other.volume.is_some());
        other.volume = Some("other".into());
        assert_eq!(undo::place(&other), undo::Place::Away);
        let mut json = serde_json::to_value(&all[0]).unwrap();
        let device = &mut json["items"][0]["stamp"]["id"][0];
        *device = (device.as_u64().unwrap() + 1).into();
        all[0] = serde_json::from_value(json).unwrap();
        // Without the id of the volume, a new number may mean another disk.
        let unknown = undo::Moved { volume: None, ..all[0].items[0].clone() };
        assert_eq!(undo::place(&unknown), undo::Place::Lost);
    }
    assert_eq!(undo::restore(&mut all[0], &[]).count, 1);
    assert!(disk.join("a").exists() && all[0].items.is_empty());
}

#[test]
fn only_so_many_cleanups_are_kept() {
    let d = tempfile::tempdir().unwrap();
    let mut all = vec![];
    for i in 0..undo::KEEP as u64 + 4 {
        let to = d.path().join(format!("{i}"));
        put(&to, 10, 1);
        let m = undo::Moved { from: d.path().join(format!("from{i}")), stamp: guard::Stamp::of(&to).unwrap(), to, size: 10, files: 1, id: None, copy: None, volume: None };
        undo::push(&mut all, undo::Batch { ts: i + 1, scan: 0, items: vec![m] });
    }
    assert_eq!((all.len(), all[0].ts), (undo::KEEP, 5));
    // Batches no longer in the trash are dropped first.
    fs::remove_file(d.path().join("9")).unwrap();
    undo::push(&mut all, undo::Batch { ts: 99, scan: 0, items: vec![] });
    assert!(all.len() == undo::KEEP && all.iter().all(|b| b.ts != 10));
}

#[test]
fn an_app_that_stays_keeps_its_data() {
    let d = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(d.path()).unwrap();
    let app = root.join("Thing.app");
    put(&app.join("Contents/x"), 5000, 1);
    put(&root.join("data/y"), 5000, 1);
    let loose = |p: &Path| diet::Loose { path: p.into(), size: 1, files: 1, stamp: guard::Stamp::of(p).unwrap(), app: Some(app.clone()) };
    let parts = [loose(&app), loose(&root.join("data"))];
    let g = Guard::new();
    let p = diet::plan_loose(None, &g, &parts);
    let out = diet::execute(None, &g, &p, |p| if p.ends_with("Thing.app") { Err(std::io::ErrorKind::PermissionDenied.into()) } else { bin(&root)(p) }, |_, _, _| {});
    assert_eq!((out.failed.len(), root.join("data/y").exists()), (2, true));
    // Removing only the data is allowed when the app was not selected.
    let p = diet::plan_loose(None, &g, &parts[1..]);
    assert_eq!(diet::execute(None, &g, &p, bin(&root), |_, _, _| {}).files, 1);
}

#[test]
fn napper() {
    if std::env::var_os("BELLY_NAP").is_some() {
        std::thread::sleep(std::time::Duration::from_secs(20));
    }
}

#[cfg(target_os = "macos")]
#[test]
fn running_programs_stay() {
    let d = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(d.path()).unwrap();
    fs::create_dir_all(root.join("tool")).unwrap();
    // System binaries may not run when copied elsewhere, so copy the test binary.
    fs::copy(std::env::current_exe().unwrap(), root.join("tool/nap")).unwrap();
    let t = scan_dir(&root);
    let id = [t.find(&root.join("tool")).unwrap()];
    let mut child = std::process::Command::new(root.join("tool/nap")).args(["--exact", "napper"]).env("BELLY_NAP", "1").stdout(std::process::Stdio::null()).spawn().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1500));
    let p = diet::plan(&t, &Guard::new(), &id, None, None);
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(p.blocked.first().map(|b| b.reason), Some(Refusal::Running));
    assert_eq!(diet::plan(&t, &Guard::new(), &id, None, None).items.len(), 1);
}

/// Generates a smooth synthetic picture that depends on `seed`.
/// The cache of an app stays while the app runs, also if it was opened after planning.
#[cfg(target_os = "macos")]
#[test]
fn caches_of_open_apps_stay() {
    let d = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(d.path()).unwrap();
    let app = root.join("Nap Test.app/Contents");
    fs::create_dir_all(app.join("MacOS")).unwrap();
    fs::write(app.join("Info.plist"), r#"<?xml version="1.0"?><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>org.example.naptest</string></dict></plist>"#).unwrap();
    fs::copy(std::env::current_exe().unwrap(), app.join("MacOS/nap")).unwrap();
    put(&root.join("Library/Caches/org.example.naptest/blob"), 5000, 1);
    let mut t = scan_dir(&root);
    let id = [t.find(&root.join("Library/Caches/org.example.naptest")).unwrap()];
    let before = diet::plan(&t, &Guard::new(), &id, None, None);
    assert_eq!(before.items.len(), 1);
    let mut child = std::process::Command::new(app.join("MacOS/nap")).args(["--exact", "napper"]).env("BELLY_NAP", "1").stdout(std::process::Stdio::null()).spawn().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1500));
    let during = diet::plan(&t, &Guard::new(), &id, None, None);
    let out = diet::execute(Some(&mut t), &Guard::new(), &before, |_| panic!("moved"), |_, _, _| {});
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(during.blocked.first().map(|b| b.reason), Some(Refusal::Running));
    assert_eq!((out.count, out.failed.len()), (0, 1));
}

fn picture(w: usize, h: usize, seed: f32, light: f32) -> Vec<u8> {
    let mut px = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32 / w as f32 * 6.0, y as f32 / h as f32 * 6.0);
            for k in 0..3 {
                let s = ((u * (1.0 + seed * 0.37) + k as f32).sin() + (v * (1.3 + seed * 0.21) - seed).cos() + (u * v * 0.2 * seed).sin()) / 3.0;
                px.push((128.0 + s * 100.0 + light).clamp(0.0, 255.0) as u8);
            }
            px.push(255);
        }
    }
    similar::bmp(w, h, &px)
}

#[test]
fn alike_is_not_the_same_as_any() {
    let d = tempfile::tempdir().unwrap();
    let save = |n: &str, b: Vec<u8>| fs::write(d.path().join(n), b).unwrap();
    save("sea.bmp", picture(900, 600, 1.0, 0.0));
    save("sea small.bmp", picture(450, 300, 1.0, 0.0));
    save("sea brighter.bmp", picture(600, 400, 1.0, 9.0));
    save("sea cropped.bmp", picture(600, 600, 1.0, 0.0));
    for i in 2..14 {
        save(&format!("other{i}.bmp"), picture(600, 400, i as f32, 0.0));
    }
    for i in 0..3u8 {
        save(&format!("wall{i}.bmp"), similar::bmp(600, 400, &vec![200 + i; 600 * 400 * 4]));
    }
    fs::write(d.path().join("broken.png"), vec![7; 200_000]).unwrap();
    fs::write(d.path().join("phone.HEIC"), vec![7; 200_000]).unwrap();
    fs::write(d.path().join("drawing.svg"), format!("<svg>{}</svg>", " ".repeat(5000))).unwrap();
    fs::write(d.path().join("cut.bmp"), &picture(600, 400, 1.0, 0.0)[..5000]).unwrap();
    for n in ["broken.png", "drawing.svg", "missing.jpg"] {
        assert!(similar::shrink(&d.path().join(n)).is_none(), "{n}");
        assert!(similar::thumb(&d.path().join(n), 50).is_none(), "{n}");
    }
    let t = scan_dir(d.path());
    let p = dupes::DupeProgress::default();
    let g = similar::find(&t, &Guard::new(), 1000, 4, &p);
    assert_eq!(p.unread.into_inner(), 1, "only the unreadable HEIC photo is reported");
    let names: Vec<Vec<&str>> = g.iter().map(|g| g.files.iter().map(|&i| t.name(i)).collect()).collect();
    assert_eq!(names, vec![vec!["sea.bmp", "sea brighter.bmp", "sea small.bmp"]]);
    let p = diet::plan(&t, &Guard::new(), &g[0].files, Some(&g), None);
    assert_eq!((p.items.len(), p.blocked[0].reason), (2, Refusal::LastCopy));
    assert_eq!(&similar::thumb(&d.path().join("sea.bmp"), 90).unwrap()[..2], b"BM");
}

/// Uses the real trash, so it only runs on request:
/// `cargo test -p belly-core -- --ignored`
#[cfg(target_os = "macos")]
#[test]
#[ignore]
fn really_moves_to_the_trash() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("gigabelly-self-test.txt");
    fs::write(&f, "You can delete this.").unwrap();
    // Move to the real trash and restore.
    let mut t = scan_dir(d.path());
    let id = [t.find(&t.root_path.join("gigabelly-self-test.txt")).unwrap()];
    let p = diet::plan(&t, &Guard::new(), &id, None, None);
    let out = diet::execute(Some(&mut t), &Guard::new(), &p, trash::move_to_trash, |_, _, _| {});
    assert!(!f.exists());
    let to = out.trail[0].to.clone();
    assert!(to.exists(), "{to:?}");
    let mut b = undo::Batch { ts: 1, scan: 1, items: out.trail };
    let r = undo::restore(&mut b, &[]);
    assert_eq!((r.count, b.items.len()), (1, 0), "{:?}", r.failed);
    assert_eq!(fs::read_to_string(&f).unwrap(), "You can delete this.");
    assert!(!to.exists());
    fs::remove_file(&f).unwrap();
    assert!(trash::move_to_trash(&f).is_err(), "a missing file must be reported");
}

#[test]
fn only_our_own_trash_is_erased() {
    let d = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(d.path()).unwrap();
    for f in ["home/a/x", "home/b", "home/c", "home/kept", ".Trash/yours"] {
        put(&root.join(f), 5000, 1);
    }
    let moved = |name: &str, to: PathBuf| {
        fs::rename(root.join("home").join(name), &to).unwrap();
        undo::Moved { from: root.join("home").join(name), stamp: guard::Stamp::of(&to).unwrap(), to, size: 5000, files: 1, id: None, copy: None, volume: None }
    };
    // Linux can give a new file the number of a removed one, so only the time tells them apart.
    let earlier = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    fs::File::options().write(true).open(root.join("home/b")).unwrap().set_modified(earlier).unwrap();
    let trash = |n: &str| root.join(".Trash").join(n);
    let (a, b, kept) = (moved("a", trash("a")), moved("b", trash("b")), moved("kept", trash("kept")));
    // Read-only folders, as in the Go module cache.
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(trash("a"), fs::Permissions::from_mode(0o555)).unwrap();
    // Replaced in the trash by something else of the same name.
    fs::remove_file(trash("b")).unwrap();
    put(&trash("b"), 70, 2);
    // A damaged list that points outside the trash.
    let outside = undo::Moved { from: root.join("x"), to: root.join("home/c"), stamp: guard::Stamp::of(&root.join("home/c")).unwrap(), size: 1, files: 1, id: None, copy: None, volume: None };
    let g = Guard::new().keep([root.join("home/kept")]);
    let (out, left) = belly_core::erase::erase(vec![a, b, kept, outside], &g, |_| {});
    assert_eq!((out.count, out.bytes, out.failed.len(), left.len()), (1, 5000, 2, 2));
    assert!(!trash("a").exists());
    for stays in [trash("b"), trash("kept"), trash("yours"), root.join("home/c")] {
        assert!(stays.exists(), "{stays:?}");
    }
}

#[test]
fn room_is_made_with_the_cheapest_items() {
    let d = tempfile::tempdir().unwrap();
    let home = fs::canonicalize(d.path()).unwrap();
    for (f, mb) in [("Library/Logs/one/l", 3), ("Library/Caches/com.belly.a/b", 4), ("Library/Caches/com.belly.big/b", 20), ("dev/app/node_modules/x", 30), ("Downloads/a.dmg", 50)] {
        put(&home.join(f), mb * 1_000_000, 1);
    }
    put(&home.join("dev/app/package.json"), 1, 1);
    let t = scan_dir(&home);
    let g = Guard::for_home(Some(home.clone()));
    let later = now_secs() + 30 * 86_400;
    let make = |mb: u64| belly_core::room::make(&t, &g, rules::suggest(&t, &g, Some(&home), later), mb * 1_000_000, &Default::default(), &[], later);
    let rules = |r: &belly_core::room::Room| r.picked.iter().map(|f| (f.rule, f.items.len())).collect::<Vec<_>>();
    assert_eq!(rules(&make(2)), [("logs", 1)]);
    // The big cache alone is enough, so the logs stay.
    assert_eq!(rules(&make(19)), [("app_cache", 1)]);
    let all = make(500);
    assert_eq!(rules(&all), [("logs", 1), ("app_cache", 2), ("node_modules", 1)]);
    assert!(all.size < 500_000_000 && all.yours.iter().any(|f| f.rule == "installers"), "the rest is left to the user");
    // What was refused before is named, but its space is not promised again.
    let big = home.join("Library/Caches/com.belly.big");
    let again = belly_core::room::make(&t, &g, rules::suggest(&t, &g, Some(&home), later), u64::MAX, &Default::default(), std::slice::from_ref(&big), later);
    let id = t.find(&big).unwrap();
    assert_eq!((again.stuck.as_slice(), all.size - again.size), (&[id][..], t.node(id).size));
    // Nor is the space of something that another program has removed since.
    fs::remove_dir_all(&big).unwrap();
    let gone = make(500);
    assert!(gone.stuck.is_empty() && gone.size == again.size);
}

#[test]
fn caches_with_something_worth_keeping_are_split() {
    let d = tempfile::tempdir().unwrap();
    let home = fs::canonicalize(d.path()).unwrap();
    for f in [
        "JetBrains/IntelliJIdea2026.1/LocalHistory/changes", "JetBrains/Toolbox/a", "Google/AndroidStudio2026.1/LocalHistory/changes", "Google/Chrome/a",
        "pypoetry/virtualenvs/app-py3.12/a", "pypoetry/virtualenvs/old-py3.9/a", "pypoetry/artifacts/a", "com.thing/a",
    ] {
        put(&home.join("Library/Caches").join(f), 2_000_000, 1);
    }
    let t = scan_dir(&home);
    let found = rules::suggest(&t, &Guard::for_home(Some(home.clone())), Some(&home), now_secs());
    let caches = home.join("Library/Caches");
    let under = |rule: &str| {
        let f = found.iter().find(|f| f.rule == rule).unwrap();
        let mut names: Vec<_> = f.items.iter().map(|&i| t.path(i).strip_prefix(&caches).unwrap().to_string_lossy().into_owned()).collect();
        names.sort();
        (f.risk, names.join(" "))
    };
    assert_eq!(under("app_cache"), (rules::Risk::Safe, "Google/Chrome JetBrains/Toolbox com.thing pypoetry/artifacts".into()));
    assert_eq!(under("ide_history"), (rules::Risk::Careful, "Google/AndroidStudio2026.1 JetBrains/IntelliJIdea2026.1".into()));
    assert_eq!(under("venv"), (rules::Risk::Careful, "pypoetry/virtualenvs/app-py3.12 pypoetry/virtualenvs/old-py3.9".into()));
}

#[test]
fn documents_in_the_temp_folder_are_not_offered() {
    let d = tempfile::tempdir().unwrap();
    let home = fs::canonicalize(d.path()).unwrap();
    for f in ["setup/data.bin", "Temp1_mail.zip/Contract.DOCX", "holiday.jpg", "old.tmp"] {
        put(&home.join("AppData/Local/Temp").join(f), 2_000_000, 1);
    }
    let t = scan_dir(&home);
    let found = rules::suggest(&t, &Guard::for_home(Some(home.clone())), Some(&home), now_secs() + 30 * 86_400);
    let temp = found.iter().find(|f| f.rule == "temp").unwrap();
    let mut names: Vec<_> = temp.items.iter().map(|&i| t.name(i)).collect();
    names.sort();
    assert_eq!(names, ["old.tmp", "setup"]);
}

#[test]
fn the_trash_is_not_offered_again() {
    let d = tempfile::tempdir().unwrap();
    let home = fs::canonicalize(d.path()).unwrap();
    put(&home.join(".Trash/film.mov"), 3_000_000, 1);
    put(&home.join("Movies/film.mov"), 2_000_000, 1);
    let t = scan_dir(&home);
    let left = vec![t.find(&home.join("Movies/film.mov")).unwrap()];
    assert_eq!(t.biggest(9, |_, _| true), left);
    assert_eq!(t.search(&belly_core::tree::Filter { text: "film".into(), ..Default::default() }), left);
    let binned = t.find(&home.join(".Trash/film.mov")).unwrap();
    let p = diet::plan(&t, &Guard::for_home(Some(home.clone())), &[binned], None, None);
    assert_eq!((p.items.len(), p.blocked[0].reason), (0, Refusal::InTrash));
}

#[test]
fn old_files_have_been_here_for_a_while() {
    let d = tempfile::tempdir().unwrap();
    let home = fs::canonicalize(d.path()).unwrap();
    let file = home.join("Downloads/unpacked.bin");
    put(&file, 101_000_000, 1);
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(5 * 31_557_600);
    fs::File::options().write(true).open(&file).unwrap().set_modified(old).unwrap();
    let t = scan_dir(&home);
    let g = Guard::for_home(Some(home.clone()));
    let offered = |now| belly_core::room::make(&t, &g, vec![], 1, &Default::default(), &[], now).yours.len();
    if cfg!(any(windows, target_os = "macos")) {
        assert_eq!(offered(now_secs()), 0);
    }
    assert_eq!(offered(now_secs() + 100 * 86_400), 1);
}

#[test]
fn growth_is_named_once_and_precisely() {
    let snap = |f: &[(&str, u64)]| history::Snapshot {
        ts: 1, root: "/".into(), total: 0, files: 0, disk_used: 0, skipped: vec![], disk: String::new(),
        folders: f.iter().map(|(p, mb)| (p.to_string(), mb * 1_000_000)).collect(),
    };
    let old = snap(&[("/U", 900), ("/U/a", 500), ("/U/a/dev", 100), ("/U/a/dev/x", 80), ("/U/a/Movies", 300), ("/U/a/old", 60)]);
    let new = snap(&[("/U", 1240), ("/U/a", 840), ("/U/a/dev", 300), ("/U/a/dev/x", 280), ("/U/a/Movies", 300), ("/U/a/new", 200)]);
    let d: Vec<_> = history::diff(&old, &new).into_iter().map(|c| (c.path, c.before / 1_000_000, c.after / 1_000_000)).collect();
    let want = [("/U/a/dev/x", 80, 280), ("/U/a/new", 0, 200), ("/U/a/old", 60, 0)].map(|(p, b, a)| (p.to_string(), b, a));
    assert_eq!(d, want);
    // A cleanup only moves files into the trash.
    let old = snap(&[("/U", 900), ("/U/a", 900), ("/U/a/dev", 500)]);
    let new = snap(&[("/U", 950), ("/U/a", 950), ("/U/a/dev", 200), ("/U/a/.Trash", 350), ("/U/a/.Trash/x", 300)]);
    let d: Vec<_> = history::diff(&old, &new).into_iter().map(|c| (c.path, c.before / 1_000_000, c.after / 1_000_000)).collect();
    assert_eq!(d, [("/U/a/dev".to_string(), 500, 200)]);
    for (path, name) in [
        ("/Users/a/Library/Containers/com.docker.docker/Data/vms", "Docker"), ("/Users/a/Library/Caches/com.spotify.client", "Spotify"),
        ("/Users/a/Library/Application Support/Steam/steamapps", "Steam"), (r"C:\Users\a\AppData\Local\Docker\wsl", "Docker"), ("/Users/a/Movies/v1.2.3 cut", "v1.2.3 cut"), ("/Users/a/dev", "dev"),
    ] {
        assert_eq!(history::short_name(path), name);
    }
}

#[test]
fn a_vault_inside_a_folder_is_pointed_out() {
    use belly_core::sensitive::{Places, Sensitive};
    let d = tempfile::tempdir().unwrap();
    let home = fs::canonicalize(d.path()).unwrap();
    for f in ["old/deep/er/Family.KDBX", "both/a.kdbx", "both/x/wallet.dat", "plain/notes.txt", "later/notes.txt"] {
        put(&home.join(f), 10, 1);
    }
    let t = scan_dir(&home);
    // Saved after the scan.
    put(&home.join("later/new/b.kdbx"), 10, 1);
    let ids: Vec<_> = ["old", "both", "plain", "later"].iter().map(|f| t.find(&home.join(f)).unwrap()).collect();
    let mut p = diet::plan(&t, &Guard::for_home(Some(home.clone())), &ids, None, None);
    p.items.iter_mut().for_each(|i| i.changed = i.path.ends_with("later"));
    Places::for_home(&home).mark(&mut p, Some(&t));
    let of = |f: &str| p.items.iter().find(|i| i.path.ends_with(f)).map(|i| (i.sensitive, i.vault.as_deref())).unwrap();
    assert_eq!(of("old"), (Some(Sensitive::Passwords), Some("Family.KDBX")));
    assert_eq!(of("both"), (Some(Sensitive::Wallet), Some("wallet.dat")));
    assert_eq!(of("plain"), (None, None));
    assert_eq!(of("later"), (Some(Sensitive::Passwords), Some("b.kdbx")));
}

#[test]
fn conda_and_rust_are_cleaned_with_their_own_tools() {
    let d = tempfile::tempdir().unwrap();
    let home = fs::canonicalize(d.path()).unwrap();
    for f in [
        "miniconda3/conda-meta/history", "miniconda3/pkgs/numpy/a", "miniconda3/lib/__pycache__/a", "miniconda3/envs/ml/lib/__pycache__/a",
        ".rustup/toolchains/stable/a", ".cargo/git/db/a", ".gradle/wrapper/dists/gradle-9/a",
    ] {
        put(&home.join(f), 2_000_000, 1);
    }
    let t = scan_dir(&home);
    let f = rules::suggest(&t, &Guard::for_home(Some(home.clone())), Some(&home), now_secs() + 30 * 86_400);
    let of = |r: &str| f.iter().find(|f| f.rule == r).map(|f| (f.risk, f.items.len()));
    assert_eq!(of("conda_pkgs"), Some((rules::Risk::Info, 1)));
    assert_eq!(of("rust_toolchains"), Some((rules::Risk::Info, 1)));
    assert_eq!(of("venv"), Some((rules::Risk::Careful, 1)));
    assert_eq!(of("pkg_cache"), Some((rules::Risk::Safe, 2)));
    assert_eq!(of("build_output"), None);
}

#[test]
fn flutter_packages_and_android_images_are_found() {
    let d = tempfile::tempdir().unwrap();
    let home = fs::canonicalize(d.path()).unwrap();
    for f in [
        ".pub-cache/hosted/pub.dev/http-1.0.0/a", ".pub-cache/global_packages/tool/a", "AppData/Local/Pub/Cache/hosted/pub.dev/a",
        "Library/Android/sdk/system-images/android-36/google_apis/arm64-v8a/system.img",
        "Library/Android/sdk/system-images/android-35/google_apis/arm64-v8a/system.img", "Library/Android/sdk/platforms/android-36/a",
    ] {
        put(&home.join(f), 2_000_000, 1);
    }
    let t = scan_dir(&home);
    let f = rules::suggest(&t, &Guard::for_home(Some(home.clone())), Some(&home), now_secs());
    let of = |r: &str| f.iter().find(|f| f.rule == r).map(|f| (f.risk, f.items.len()));
    assert_eq!(of("pkg_cache"), Some((rules::Risk::Safe, 2)));
    assert_eq!(of("android_images"), Some((rules::Risk::Careful, 2)));
    assert_eq!(f.len(), 2);
}

#[test]
fn a_copy_inside_a_picked_folder_does_not_count_as_kept() {
    let d = tempfile::tempdir().unwrap();
    for f in ["one/a.mov", "two/a.mov"] {
        put(&d.path().join(f), 2_000_000, 7);
    }
    let t = scan_dir(d.path());
    let g = dupes::find(&t, &Guard::new(), 1_000_000, 2, &Default::default());
    let at = |p: &str| t.find(&t.root_path.join(p)).unwrap();
    let plan = |ids: &[NodeId]| {
        let p = diet::plan(&t, &Guard::new(), ids, Some(&g), None);
        (p.items.len(), p.blocked.iter().map(|b| b.reason).collect::<Vec<_>>())
    };
    assert_eq!(plan(&[at("one/a.mov"), at("two")]), (1, vec![Refusal::LastCopy]));
    assert_eq!(plan(&[at("two/a.mov"), at("one")]), (1, vec![Refusal::LastCopy]));
    // The first copy goes with its folder, so the second one has to stay.
    assert_eq!(plan(&[at("one"), at("one/a.mov"), at("two/a.mov")]), (1, vec![Refusal::LastCopy]));
    assert_eq!(plan(&[at("one/a.mov")]), (1, vec![]));
}

#[test]
fn copies_in_app_data_and_projects_are_not_listed() {
    let d = tempfile::tempdir().unwrap();
    let home = fs::canonicalize(d.path()).unwrap();
    let mine = ["Documents/a.mov", "Movies/a.mov", "Library/Mobile Documents/com~apple~CloudDocs/a.mov", "Library/CloudStorage/Dropbox/a.mov"];
    let theirs = [
        "Library/a.bin", "Library/Application Support/App/v1/a.bin", "Library/Application Support/App/v2/a.bin", "Library/Application Support/MobileSync/Backup/1/a",
        "Library/Mobile Documents/iCloud~com~app/a.bin", "dev/site/public/a.bin", "dev/site/dist/a.bin", "ml/venv/lib/a.so", ".cache/x/a.bin", "Apple/MobileSync/Backup/2/a",
        "VMs/Win.pvm/a.hdd",
    ];
    for f in mine.iter().chain(&theirs) {
        put(&home.join(f), 2_000_000, 7);
    }
    // The first one is a stray file in the home folder, which is not a project.
    for f in ["package.json", "Documents/package.json", "dev/site/package.json", "ml/venv/pyvenv.cfg"] {
        put(&home.join(f), 1, 1);
    }
    let g = Guard::for_home(Some(home.clone()));
    let t = scan_dir(&home);
    let found = dupes::find(&t, &g, 1_000_000, 2, &Default::default());
    let mut paths: Vec<_> = found.iter().flat_map(|g| &g.files).map(|&i| t.path(i)).collect();
    let mut want: Vec<_> = mine.iter().map(|f| home.join(f)).collect();
    paths.sort();
    want.sort();
    assert_eq!(paths, want);
    // Scanning app data by itself makes no difference.
    let t = scan_dir(&home.join("Library/Application Support"));
    assert!(dupes::find(&t, &g, 1_000_000, 2, &Default::default()).is_empty());
}

#[test]
fn build_folders_are_told_from_source() {
    let d = tempfile::tempdir().unwrap();
    let home = fs::canonicalize(d.path()).unwrap();
    for f in [
        "swift/.build/a", "flutter/build/a", "c/cmake-build-debug/a", "c/out/a", "c/lib/a", "plain/build/a", "plain/.build/a",
        "Library/Caches/ms-playwright/a", "Library/Caches/Cypress/a", ".cache/puppeteer/a",
    ] {
        put(&home.join(f), 2_000_000, 1);
    }
    for f in ["swift/Package.swift", "flutter/pubspec.yaml", "c/CMakeLists.txt", "c/out/CMakeCache.txt", "c/lib/CMakeCache.txt", "c/lib/CMakeLists.txt"] {
        put(&home.join(f), 1, 1);
    }
    let t = scan_dir(&home);
    let f = rules::suggest(&t, &Guard::for_home(Some(home.clone())), Some(&home), now_secs() + 30 * 86_400);
    let get = |r: &str| f.iter().find(|f| f.rule == r).map(|f| (f.risk, f.items.len()));
    use rules::Risk::*;
    assert_eq!([get("build_output"), get("cmake_build"), get("test_browsers"), get("app_cache")], [Some((Safe, 3)), Some((Careful, 1)), Some((Careful, 3)), None]);
}

#[test]
fn work_that_was_not_sent_is_pointed_out() {
    // Hidden folders are left out, and the default name starts with a dot.
    let d = tempfile::Builder::new().prefix("work").tempdir().unwrap();
    let root = fs::canonicalize(d.path()).unwrap();
    let git = |dir: &str, args: &[&str]| {
        let out = std::process::Command::new("git").arg("-C").arg(root.join(dir)).args(["-c", "user.name=a", "-c", "user.email=a@example.com", "-c", "commit.gpgsign=false"]).args(args).output();
        let out = out.expect("git is needed for this test");
        assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    };
    fs::create_dir(root.join("origin")).unwrap();
    git("origin", &["init", "-q"]);
    put(&root.join("origin/a.txt"), 10, 1);
    git("origin", &["add", "."]);
    git("origin", &["commit", "-qm", "a"]);
    for name in ["sent", "changed", "new", "ahead", "stashed", "deps/node_modules/x"] {
        git(".", &["clone", "-q", "origin", name]);
    }
    put(&root.join("changed/a.txt"), 20, 2);
    put(&root.join("new/b.txt"), 20, 2);
    put(&root.join("ahead/a.txt"), 20, 2);
    git("ahead", &["commit", "-qam", "b"]);
    put(&root.join("stashed/a.txt"), 20, 2);
    git("stashed", &["stash", "-q"]);
    put(&root.join("deps/node_modules/x/b.txt"), 20, 2);
    // Commits without a branch, and a clone of a tag, which has no branch either.
    git(".", &["clone", "-q", "origin", "loose"]);
    git("loose", &["checkout", "-q", "--detach"]);
    put(&root.join("loose/a.txt"), 20, 2);
    git("loose", &["commit", "-qam", "b"]);
    git("origin", &["tag", "v1"]);
    git(".", &["-c", "advice.detachedHead=false", "clone", "-q", "--depth=1", "--branch=v1", &format!("file://{}", root.join("origin").display()), "tagged"]);
    fs::create_dir(root.join("empty")).unwrap();
    git("empty", &["init", "-q"]);
    // `.git` is a file in these.
    for name in ["tree", "tree-changed", "tree-loose"] {
        git("ahead", &["worktree", "add", "-q", "--detach", &format!("../{name}")]);
    }
    put(&root.join("tree-changed/b.txt"), 20, 2);
    put(&root.join("tree-loose/a.txt"), 30, 3);
    git("tree-loose", &["commit", "-qam", "c"]);
    git(".", &["clone", "-q", "origin", "super"]);
    git("super", &["-c", "protocol.file.allow=always", "submodule", "--quiet", "add", "../origin", "sub"]);
    put(&root.join("super/sub/b.txt"), 20, 2);
    // A filter in the settings of a project is a command, and must not run.
    let ran = root.join("ran");
    git("changed", &["config", "filter.x.clean", &format!("touch '{}'; cat", ran.display())]);
    put(&root.join("changed/.gitattributes"), 0, 0);
    fs::write(root.join("changed/.gitattributes"), "* filter=x").unwrap();

    let t = scan_dir(&root);
    let ask = |p: &str| {
        let mut plan = diet::plan(&t, &Guard::new(), &[t.find(&root.join(p)).unwrap()], None, None);
        assert_eq!(plan.items.len(), 1, "{p}");
        unsent::mark(&mut plan, &t);
        plan.items.remove(0).unsent
    };
    for (p, want) in [
        ("sent", None), ("deps", None), ("sent/a.txt", None), ("changed", Some("changed")), ("new", Some("new")), ("ahead", Some("ahead")), ("stashed", Some("stashed")),
        ("ahead/.git", Some("ahead")), ("origin", Some("origin")), ("loose", Some("loose")), ("tagged", None), ("empty", None),
        ("tree", None), ("tree-changed", Some("tree-changed")), ("tree-loose", Some("tree-loose")), ("super/sub", Some("sub")),
    ] {
        assert_eq!(ask(p).as_deref(), want, "{p}");
    }
    assert!(!ran.exists());
}

/// Uses the real trash and puts the file back.
#[cfg(target_os = "macos")]
#[test]
#[ignore]
fn an_item_is_found_in_the_trash_again() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("gigabelly-find-test.txt");
    fs::write(&f, "You can delete this.").unwrap();
    let stamp = belly_core::guard::Stamp::of(&f).unwrap();
    assert_eq!(trash::find(&f, &stamp, now_secs()), None);
    let to = trash::move_to_trash(&f).unwrap().unwrap();
    assert_eq!(trash::find(&f, &stamp, now_secs()), Some(to.clone()));
    fs::rename(to, &f).unwrap();
}

/// The files arrive now, whatever date they carry. Linux does not record when a file came.
#[test]
#[cfg(any(windows, target_os = "macos"))]
fn a_new_download_with_an_old_date_is_not_old() {
    const YEAR: u64 = 31_557_600;
    let d = tempfile::tempdir().unwrap();
    let home = fs::canonicalize(d.path()).unwrap();
    let file = home.join("Downloads/photo.zip");
    put(&file, 9000, 1);
    let long_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3 * YEAR);
    fs::File::options().write(true).open(&file).unwrap().set_modified(long_ago).unwrap();
    let t = scan_dir(&home);
    assert_eq!(forgotten::downloads(&t, &home, now_secs(), YEAR / 4), Some(vec![]));
    // Two years later it has been there for long.
    assert_eq!(forgotten::downloads(&t, &home, now_secs() + 2 * YEAR, YEAR / 4).unwrap().len(), 1);
}
