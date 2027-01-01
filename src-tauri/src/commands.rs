//! Commands exposed to the window. Files are referred to by node id, part key or
//! plan token. Only `unkeep` and `app_icon` take a path, and neither removes files.

use crate::places::Places;
use crate::store::{is_key, Keep, Saved, Settings, Store};
use crate::{glance, log, notices, update};
use crate::watch::{self, Texts, Visit};
use belly_core::{
    apps::{self, Apps},
    arrived,
    balance::Balance,
    cloud, sensitive, startup,
    diet::{self, Outcome, Plan},
    disks::{self, Disk},
    forgotten,
    dupes::{self, CloneGroup, DupeProgress},
    erase::{self, Erased},
    guard::{self, Guard},
    history::{self, Change, Snapshot},
    kind::Kind,
    now_secs, programs,
    relocate,
    report::{Report, Style},
    refill, room,
    rules::{self, Finding},
    running::Running,
    similar, stores,
    tree::{Filter, F_DENIED, F_DIR, ROOT},
    trash, trouble, undo, unsent, Appetite, NodeId, Progress, ScanOptions, Tree,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;
use tauri::Emitter;
use tauri::{ipc::Channel, AppHandle, State};
use tauri_plugin_dialog::DialogExt;

type Res<T> = Result<T, String>;
type App<'a> = State<'a, Arc<Belly>>;

/// Seconds. Folders from an older scan are measured again before removal.
const FRESH: u64 = 600;

/// What can be removed safely according to a scan.
#[derive(Clone)]
struct Spare {
    root: PathBuf,
    scanned: u64,
    size: u64,
}
/// Seconds. An older scan says little about what can be removed now.
const RECENT: u64 = 14 * 86_400;

/// A removal done by something else: the uninstaller of a program, or a store.
enum Removing {
    Program(programs::Removing),
    Managed(stores::Managed),
}
impl Removing {
    fn gone(&self) -> bool {
        match self {
            Removing::Program(r) => programs::gone(&r.entry),
            Removing::Managed(m) => m.gone(),
        }
    }
    /// A store keeps running, so its own confirmation cannot be observed.
    fn open(&self) -> bool {
        match self {
            Removing::Program(r) => r.open(),
            Removing::Managed(m) => !m.gone(),
        }
    }
    fn is(&self, a: &apps::App) -> bool {
        match self {
            Removing::Program(r) => a.entry.as_ref() == Some(&r.entry),
            Removing::Managed(m) => a.managed.as_ref() == Some(m),
        }
    }
}

pub struct Belly {
    dir: PathBuf,
    guard: Mutex<Arc<Guard>>,
    pub store: Mutex<Store>,
    tree: RwLock<Option<Tree>>,
    clones: Mutex<Vec<CloneGroup>>,
    looks: Mutex<Vec<CloneGroup>>,
    apps: Mutex<Option<Apps>>,
    /// The last removal that was handed over.
    removing: Mutex<Option<Removing>>,
    plan: Mutex<Option<Plan>>,
    /// Cleanups that can be undone, oldest first.
    undo: Mutex<Vec<undo::Batch>>,
    /// Folders that were cleaned, to tell which fill up again.
    refills: Mutex<Vec<refill::Cleaned>>,
    /// Running scan, and whether it was started automatically.
    scanning: Mutex<Option<(Arc<Progress>, bool)>>,
    hunting: Mutex<Option<Arc<DupeProgress>>>,
    /// Files are being moved, put back or erased.
    cleaning: AtomicBool,
    /// The system is emptying the trash. It does not need this app to finish.
    flushing: AtomicBool,
    /// The app quits after the item that is being moved.
    stopping: AtomicBool,
    /// Items that could not be moved to the trash since the last scan, and why.
    refused: Mutex<Vec<diet::Failure>>,
    /// The prepared move, and the progress of the running one.
    job: Mutex<Option<relocate::Job>>,
    moving: Mutex<Option<Arc<relocate::Progress>>>,
    /// Saved scans. Held while one is written, which serializes the writes.
    pub places: Mutex<Places>,
    /// The current scan has changes that are not saved yet.
    unsaved: AtomicBool,
    /// The window is on screen.
    open: AtomicBool,
    /// Scan that was released while the window is hidden. Changed only while `tree` is locked.
    /// `open` is set while this is locked, so that a scan is never released under an open window.
    resting: Mutex<Option<u64>>,
    /// Newer version, once found.
    pub update: Mutex<Option<String>>,
    /// This start follows an update. Reported to the window once.
    updated: AtomicBool,
    updating: AtomicBool,
    /// Folder last dropped on the window, held here so the window does not send paths.
    pub dropped: Mutex<Option<PathBuf>>,
    /// Page the window was asked to open, until it does.
    pub visit: Mutex<Option<Visit>>,
    pub glance: glance::State,
    /// Kept while the scan is released.
    spare: Mutex<Option<Spare>>,
    pub texts: Mutex<Texts>,
}

fn guard_for(keep: &[Keep]) -> Arc<Guard> {
    Arc::new(Guard::new().keep(keep.iter().map(|k| PathBuf::from(&k.path))))
}

impl Belly {
    pub fn new(dir: PathBuf) -> Self {
        let store = Store::open(dir.join("state.json"));
        let b = Belly {
            guard: Mutex::new(guard_for(&store.data.keep)),
            store: Mutex::new(store),
            undo: Mutex::new(std::fs::read(dir.join("undo.json")).map(|b| undo::read(&b)).unwrap_or_default()),
            refills: Mutex::new(std::fs::read(dir.join("cleaned.json")).map(|b| refill::read(&b)).unwrap_or_default()),
            tree: RwLock::default(),
            clones: Mutex::default(),
            looks: Mutex::default(),
            apps: Mutex::default(),
            removing: Mutex::default(),
            cleaning: AtomicBool::new(false),
            flushing: AtomicBool::new(false),
            stopping: AtomicBool::new(false),
            refused: Mutex::default(),
            job: Mutex::default(),
            moving: Mutex::default(),
            places: Mutex::new(Places::open(&dir)),
            unsaved: AtomicBool::new(false),
            open: AtomicBool::new(false),
            resting: Mutex::default(),
            update: Mutex::default(),
            updated: AtomicBool::new(false),
            updating: AtomicBool::new(false),
            dropped: Mutex::default(),
            visit: Mutex::default(),
            glance: glance::State::default(),
            spare: Mutex::default(),
            texts: Mutex::default(),
            plan: Mutex::default(),
            scanning: Mutex::default(),
            hunting: Mutex::default(),
            dir,
        };
        b.finish_undo();
        b
    }
    fn journal_file(&self) -> PathBuf {
        self.dir.join("undo.part")
    }
    /// Adds a cleanup that was cut off to the undo list, and marks its items in the scan.
    fn finish_undo(&self) {
        let Some(batch) = Journal::read(&self.journal_file()) else { return };
        let mut all = self.undo.lock().unwrap();
        let known = all.iter().flat_map(|b| &b.items).any(|m| batch.items.iter().any(|n| n.to == m.to && n.stamp == m.stamp));
        if !known && !batch.items.is_empty() {
            let (scan, ids) = (batch.scan, batch.items.iter().filter_map(|m| m.id).collect::<Vec<_>>());
            undo::push(&mut all, batch);
            if !self.save_undo(&mut all) {
                return;
            }
            let places = self.places.lock().unwrap();
            if let Some(mut t) = places.load(scan) {
                for id in ids {
                    if t.get(id).is_some() {
                        t.remove(id);
                    }
                }
                let _ = places.rewrite(&t);
            }
        }
        let _ = std::fs::remove_file(self.journal_file());
    }
    /// Returns true while quitting would cut off something this app is doing to files.
    pub fn working(&self) -> bool {
        self.cleaning.load(Relaxed) && !self.flushing.load(Relaxed)
    }
    /// Ends a cleanup or a move after the current item. What is left stays where it is.
    pub fn stop_work(&self) {
        self.stopping.store(true, Relaxed);
        if let Some(p) = &*self.moving.lock().unwrap() {
            p.cancel.store(true, Relaxed);
        }
    }
    fn moving_file(&self) -> PathBuf {
        self.dir.join("moving.json")
    }
    /// Removes the unfinished copy of a move that was cut off, once its disk is connected.
    pub fn sweep_unfinished(&self) {
        let Some(id) = std::fs::read(self.moving_file()).ok().and_then(|b| serde_json::from_slice::<String>(&b).ok()) else { return };
        let Some(disk) = disks::list().into_iter().find(|d| d.id() == id) else { return };
        // A new move cleans up by itself.
        let Ok(_busy) = Busy::start(&self.cleaning) else { return };
        if relocate::sweep(&disk).is_ok() {
            let _ = std::fs::remove_file(self.moving_file());
        }
    }
    fn history_file(&self) -> PathBuf {
        self.dir.join("history.json")
    }
    fn guard(&self) -> Arc<Guard> {
        self.guard.lock().unwrap().clone()
    }
    /// Personal folders can move while the app runs, for example when OneDrive backup is
    /// turned on. Called before scans, plans and removals, not for every item.
    fn refresh_guard(&self) {
        let s = self.store.lock().unwrap();
        *self.guard.lock().unwrap() = guard_for(&s.data.keep);
    }
    /// Folders to leave out when scanning `root`.
    fn skips(&self, root: &Path) -> Vec<PathBuf> {
        let s = self.store.lock().unwrap();
        let mut out: Vec<PathBuf> = s.data.keep.iter().filter(|k| k.skip).map(|k| PathBuf::from(&k.path)).collect();
        if let Some(chosen) = s.data.only.as_ref().filter(|_| guard::home().is_some_and(|h| h == root)) {
            out.extend(not_chosen(root, chosen));
        }
        out
    }
    pub fn scanned(&self) -> Option<(PathBuf, u64)> {
        self.tree.read().unwrap().as_ref().map(|t| (t.root_path.clone(), t.scanned_at))
    }
    /// Returns true if no scan, search or cleanup is running.
    pub fn idle(&self) -> bool {
        self.scanning.lock().unwrap().is_none() && self.hunting.lock().unwrap().is_none() && !self.cleaning.load(Relaxed)
    }

    /// Runs `f` once no scan, cleanup or move is running, and lets no cleanup or move start
    /// until it returns. Calls `waiting` if it has to wait.
    pub fn pause_for_update<T>(&self, waiting: impl FnOnce(), f: impl FnOnce() -> Res<T>) -> Res<T> {
        let mut waiting = Some(waiting);
        let _busy = loop {
            if self.idle() {
                if let Ok(busy) = Busy::start(&self.cleaning) {
                    break busy;
                }
            }
            if let Some(tell) = waiting.take() {
                tell();
            }
            std::thread::sleep(Duration::from_millis(300));
        };
        // Before the next lock: putting files back locks the tree first.
        self.save_scan();
        // Held while files are put back.
        let _undo = self.undo.lock().unwrap();
        f()
    }
    /// Remembers which version is being installed, for the next start.
    pub fn expect_version(&self, version: &str) -> Res<()> {
        let mut s = self.store.lock().unwrap();
        s.data.installing = version.into();
        s.save()
    }
    /// Returns true if the app was restarted by an update, and then notes how it went.
    pub fn after_update(&self) -> bool {
        let version = std::mem::take(&mut self.store.lock().unwrap().data.installing);
        if version.is_empty() {
            return false;
        }
        let _ = self.expect_version("");
        self.updated.store(version == env!("CARGO_PKG_VERSION"), Relaxed);
        *self.update.lock().unwrap() = update::newer(&version, env!("CARGO_PKG_VERSION"));
        true
    }

    /// Releases the scan while the window is hidden. It is the largest part of the memory in
    /// use, and loading it again takes a fraction of a second.
    pub fn rest(&self) {
        if self.open.load(Relaxed) || !self.idle() || self.moving.lock().unwrap().is_some() {
            return;
        }
        self.save_scan();
        let spare = self.spare();
        let places = self.places.lock().unwrap();
        let mut slot = self.tree.write().unwrap();
        let Some(id) = slot.as_ref().map(|t| t.scanned_at) else { return };
        let mut resting = self.resting.lock().unwrap();
        // Only a scan that is safely on disk. The window may also have been opened in the meantime.
        if self.open.load(Relaxed) || self.unsaved.load(Relaxed) || !places.has(id) {
            return;
        }
        *slot = None;
        *self.spare.lock().unwrap() = spare;
        *resting = Some(id);
    }
    fn spare(&self) -> Option<Spare> {
        let slot = self.tree.read().unwrap();
        let t = slot.as_ref()?;
        let guard = self.guard();
        let found = rules::suggest(t, &guard, guard::home().as_deref(), t.scanned_at);
        let size = room::make(t, &guard, found, u64::MAX, &Running::now(), &self.refused_paths(), now_secs()).size;
        Some(Spare { root: t.root_path.clone(), scanned: t.scanned_at, size })
    }
    /// Bytes that can be removed safely from the disk mounted at `mount`. `None` without a
    /// recent scan of it. Does not load a released scan.
    pub fn removable(&self, mount: &str) -> Option<u64> {
        // The scan is locked during a cleanup, and the number is about to change.
        if self.cleaning.load(Relaxed) {
            return None;
        }
        let known = if self.is_resting() { self.spare.lock().unwrap().clone() } else { self.recall().then(|| self.spare()).flatten() }?;
        (now_secs().saturating_sub(known.scanned) < RECENT && watch::belongs(&known.root, mount)).then_some(known.size)
    }
    pub fn is_resting(&self) -> bool {
        self.resting.lock().unwrap().is_some()
    }
    /// Loads the released scan again. Node ids in the window stay valid, because the
    /// file keeps the order of the nodes.
    pub fn wake(&self) {
        // A search or cleanup can hold the scan for minutes, so it is locked only if needed.
        if !self.is_resting() {
            return;
        }
        let places = self.places.lock().unwrap();
        let mut slot = self.tree.write().unwrap();
        let Some(id) = self.resting.lock().unwrap().take() else { return };
        if slot.is_none() {
            *slot = places.load(id);
        }
    }
    /// Called before the window appears or after it is hidden.
    pub fn set_open(&self, open: bool) {
        {
            let _resting = self.resting.lock().unwrap();
            self.open.store(open, Relaxed);
        }
        if open {
            self.wake();
        }
    }

    /// Loads the last scan. Never replaces a scan made in the meantime.
    pub fn recall(&self) -> bool {
        self.wake();
        if self.tree.read().unwrap().is_some() {
            return true;
        }
        let Some(t) = self.places.lock().unwrap().last(&disks::list()) else { return false };
        // Not listed yet if it comes from the file of an older version.
        if !self.places.lock().unwrap().list().iter().any(|p| p.id == t.scanned_at) {
            self.unsaved.store(true, Relaxed);
        }
        self.tree.write().unwrap().get_or_insert(t);
        true
    }
    /// Saves the current scan on a background thread.
    fn remember(self: &Arc<Self>) {
        self.unsaved.store(true, Relaxed);
        let b = self.clone();
        std::thread::spawn(move || b.save_scan());
    }
    pub fn save_scan(&self) {
        let mut places = self.places.lock().unwrap();
        let tree = self.tree.read().unwrap();
        let Some(t) = tree.as_ref().filter(|_| self.unsaved.swap(false, Relaxed)) else { return };
        if places.save(t, &disks::list()).is_err() {
            self.unsaved.store(true, Relaxed);
        }
    }
    fn refused_paths(&self) -> Vec<PathBuf> {
        self.refused.lock().unwrap().iter().map(|f| PathBuf::from(&f.path)).collect()
    }
    /// Remembers what stayed, so that the same space is not offered again right away.
    fn note_refused(&self, plan: &Plan, out: &Outcome) {
        let mut all = self.refused.lock().unwrap();
        all.retain(|f| !plan.items.iter().any(|i| i.path == f.path));
        all.extend(out.failed.iter().cloned());
    }
    /// Returns false if the list could not be written.
    fn save_undo(&self, all: &mut Vec<undo::Batch>) -> bool {
        let file = self.dir.join("undo.json");
        all.retain(|b| !b.items.is_empty());
        match serde_json::to_vec(all) {
            Ok(json) if !all.is_empty() => history::write_atomic(&file, &json).is_ok(),
            _ => std::fs::remove_file(&file).is_ok() || !file.exists(),
        }
    }
    fn change_refills(&self, f: impl FnOnce(&mut Vec<refill::Cleaned>)) {
        let mut all = self.refills.lock().unwrap();
        f(&mut all);
        if let Ok(json) = serde_json::to_vec(&*all) {
            let _ = history::write_atomic(&self.dir.join("cleaned.json"), &json);
        }
    }
    /// Blocks removal while the contents of the "hands off" list are unknown.
    fn list_known(&self) -> Res<()> {
        if self.store.lock().unwrap().data.keep_lost { Err("keep_lost".into()) } else { Ok(()) }
    }

    /// Scans and installs the result. Returns the scan number, or `None` if cancelled.
    pub fn run_scan(self: &Arc<Self>, root: PathBuf, auto: bool, mut on_tick: impl FnMut(&Progress)) -> Res<Option<u64>> {
        self.refresh_guard();
        let progress = Arc::new(Progress::default());
        for tries in 0.. {
            let mut s = self.scanning.lock().unwrap();
            match &*s {
                None => {
                    *s = Some((progress.clone(), auto));
                    break;
                }
                // A user scan has priority: cancel an automatic scan and wait for it.
                Some((p, true)) if !auto && tries < 200 => p.cancel.store(true, Relaxed),
                _ => return Err("busy".into()),
            }
            drop(s);
            std::thread::sleep(Duration::from_millis(50));
        }
        let appetite = if auto { Appetite::Nibble } else { self.store.lock().unwrap().data.settings.appetite };
        let opts = ScanOptions { appetite, skip: self.skips(&root), root };
        let result = std::thread::scope(|s| {
            let job = s.spawn(|| belly_core::scan(&opts, &progress));
            while !job.is_finished() {
                on_tick(&progress);
                std::thread::sleep(Duration::from_millis(80));
            }
            job.join()
        });
        let done = match result {
            Err(_) => Err("scan_crashed".to_string()),
            Ok(Err(e)) if e.kind() == std::io::ErrorKind::Interrupted => Ok(None),
            Ok(Err(e)) => Err(err(e)),
            Ok(Ok(tree)) => Ok(Some(self.install(tree, auto))),
        };
        *self.scanning.lock().unwrap() = None;
        done
    }

    fn install(self: &Arc<Self>, mut tree: Tree, auto: bool) -> u64 {
        let disk = disk_of(&tree);
        let mut snap = Snapshot::take(&tree, now_secs(), disk.as_ref().map_or(0, |d| d.used));
        tree.balance = disk.as_ref().filter(|d| tree.root_path == *d.mount || guard::home().is_some_and(|h| h == tree.root_path)).map(|d| Balance::new(tree.node(ROOT).size, tree.shared, d.used, d.occupied()));
        snap.disk = disk.map(|d| d.id()).unwrap_or_default();
        let _ = history::append(&self.history_file(), snap);
        // An automatic scan of another place must not change what is on screen.
        self.wake();
        let shown = self.scanned();
        if let Some((_, id)) = shown.filter(|(root, _)| auto && *root != tree.root_path) {
            self.save_scan();
            let mut places = self.places.lock().unwrap();
            tree.scanned_at = tree.scanned_at.max(places.next_id());
            let _ = places.save(&tree, &disks::list());
            places.touch(id);
            return tree.scanned_at;
        }
        // Old node ids are now invalid, so cancel any search that uses them.
        if let Some(h) = &*self.hunting.lock().unwrap() {
            h.cancel.store(true, Relaxed);
        }
        // A change to the old scan may still be waiting to be saved.
        self.save_scan();
        // The window sends this number back to show which scan its ids come from.
        tree.scanned_at = tree.scanned_at.max(self.places.lock().unwrap().next_id());
        let at = tree.scanned_at;
        self.refused.lock().unwrap().clear();
        self.put_in_place(tree);
        self.remember();
        at
    }
    /// Replaces the current scan and discards everything that refers to it.
    fn put_in_place(&self, tree: Tree) {
        let mut slot = self.tree.write().unwrap();
        self.clones.lock().unwrap().clear();
        self.looks.lock().unwrap().clear();
        *self.plan.lock().unwrap() = None;
        *slot = Some(tree);
    }
    /// Bytes gained since the previous comparable scan, and what grew, largest first.
    pub fn growth(&self) -> (u64, Vec<(String, u64)>) {
        let all = history::load(&self.history_file());
        let Some((last, before)) = all.split_last() else { return (0, vec![]) };
        let Some(old) = before.iter().rev().find(|s| s.comparable(last)) else { return (0, vec![]) };
        let grown = history::diff(old, last).into_iter().filter(|c| c.after > c.before).map(|c| (history::short_name(&c.path), c.after - c.before));
        (last.total.saturating_sub(old.total), grown.collect())
    }

    /// Cancels a running search first. It reads the tree until it ends, which can take minutes.
    fn tree_to_change(&self) -> std::sync::RwLockWriteGuard<'_, Option<Tree>> {
        if let Some(h) = &*self.hunting.lock().unwrap() {
            h.cancel.store(true, Relaxed);
        }
        self.tree.write().unwrap()
    }
    fn with_tree<T>(&self, f: impl FnOnce(&Tree) -> Res<T>) -> Res<T> {
        f(self.tree.read().unwrap().as_ref().ok_or("no_scan")?)
    }
}

/// Runs blocking work off the UI thread.
async fn work<T: Send + 'static>(app: &App<'_>, f: impl FnOnce(&Belly) -> Res<T> + Send + 'static) -> Res<T> {
    let app = app.inner().clone();
    tauri::async_runtime::spawn_blocking(move || f(&app)).await.map_err(|e| format!("crashed: {e}"))?
}

/// Like `work`, for jobs that need the `Arc` to spawn further work.
async fn work_arc<T: Send + 'static>(app: &App<'_>, f: impl FnOnce(&Arc<Belly>) -> Res<T> + Send + 'static) -> Res<T> {
    let app = app.inner().clone();
    tauri::async_runtime::spawn_blocking(move || f(&app)).await.map_err(|e| format!("crashed: {e}"))?
}

fn err(e: std::io::Error) -> String {
    trouble::describe(&e)
}

#[derive(Serialize)]
pub struct Boot {
    saved: Saved,
    disks: Vec<Disk>,
    os: &'static str,
    version: &'static str,
    now: u64,
    /// The settings file was damaged and has been recovered.
    rescued: bool,
    update: Option<String>,
    updated: bool,
}

#[tauri::command]
pub async fn bootstrap(app: App<'_>) -> Res<Boot> {
    work(&app, |b| {
        let mut store = b.store.lock().unwrap();
        // The UI receives the previous `last_open` time.
        let saved = store.data.clone();
        store.data.last_open = now_secs();
        let _ = store.save();
        // Reported only once.
        let rescued = std::mem::take(&mut store.rescued);
        Ok(Boot { update: b.update.lock().unwrap().clone(), updated: b.updated.swap(false, Relaxed), rescued, saved, disks: disks::list(), os: std::env::consts::OS, version: env!("CARGO_PKG_VERSION"), now: now_secs() })
    })
    .await
}

#[tauri::command]
pub async fn list_disks(app: App<'_>) -> Res<Vec<Disk>> {
    work(&app, |_| Ok(disks::list())).await
}

#[tauri::command]
pub async fn save_settings(app: App<'_>, settings: Settings) -> Res<()> {
    work(&app, move |b| {
        let mut s = b.store.lock().unwrap();
        // `watch` also affects login items and the menu bar, so only `set_watch` changes it.
        s.data.settings = Settings { watch: s.data.settings.watch, ..settings };
        s.save()
    })
    .await
}

/// Returns true the first time only.
#[tauri::command]
pub async fn unlock(app: App<'_>, id: String) -> Res<bool> {
    if !is_key(&id) {
        return Err("bad id".into());
    }
    work(&app, move |b| {
        let mut s = b.store.lock().unwrap();
        if s.data.achievements.contains_key(&id) || s.data.achievements.len() >= 200 {
            return Ok(false);
        }
        s.data.achievements.insert(id, now_secs());
        s.save()?;
        Ok(true)
    })
    .await
}

#[tauri::command]
pub async fn tally(app: App<'_>, values: BTreeMap<String, u64>) -> Res<()> {
    work(&app, move |b| {
        let mut s = b.store.lock().unwrap();
        s.data.raise(values);
        s.save()
    })
    .await
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase", tag = "type", content = "mount")]
pub enum Target {
    Disk(String),
    Home,
    /// Opens the system folder picker.
    Pick,
    /// The previously scanned folder.
    Again,
    /// The folder dropped on the window.
    Dropped,
}

#[derive(Clone, Serialize)]
pub struct Tick {
    files: u64,
    bytes: u64,
    denied: u64,
    current: String,
}

/// Returns false if the user cancelled.
#[tauri::command]
pub async fn scan(handle: AppHandle, app: App<'_>, target: Target, on_tick: Channel<Tick>) -> Res<bool> {
    work_arc(&app, move |b| {
        let root = match target {
            Target::Again => b.scanned().ok_or("no_scan")?.0,
            Target::Dropped => b.dropped.lock().unwrap().take().filter(|p| p.is_dir()).ok_or("not_folder")?,
            Target::Disk(m) => {
                PathBuf::from(disks::list().into_iter().find(|d| d.mount == m).ok_or("no_disk")?.mount)
            }
            Target::Home => guard::home().ok_or("no_home")?,
            Target::Pick => match handle.dialog().file().blocking_pick_folder() {
                Some(p) => p.into_path().map_err(|_| "not_folder")?,
                None => return Ok(false),
            },
        };
        let done = b.run_scan(root, false, |p| {
            let _ = on_tick.send(Tick {
                files: p.files.load(Relaxed),
                bytes: p.bytes.load(Relaxed),
                denied: p.denied.load(Relaxed),
                current: p.current.lock().unwrap().clone(),
            });
        })?;
        Ok(done.is_some())
    })
    .await
}

/// Loads the previous scan. Returns false if there is none.
#[tauri::command]
pub async fn recall(app: App<'_>) -> Res<bool> {
    work(&app, |b| Ok(b.recall())).await
}

#[derive(Serialize)]
pub struct PlaceInfo {
    /// Scan number, also the time of the scan.
    id: u64,
    root: String,
    size: u64,
    /// The disk is connected.
    online: bool,
}

/// Saved scans, oldest use first.
#[tauri::command]
pub async fn places(app: App<'_>) -> Res<Vec<PlaceInfo>> {
    work(&app, |b| {
        // A scan that has just finished may still be waiting to be saved.
        b.save_scan();
        let disks = disks::list();
        let info = |p: &crate::places::Place| PlaceInfo { id: p.id, root: p.root.to_string_lossy().into_owned(), size: p.size, online: p.online(&disks) };
        Ok(b.places.lock().unwrap().list().iter().map(info).collect())
    })
    .await
}

/// Shows another saved scan.
#[tauri::command]
pub async fn open_place(app: App<'_>, id: u64) -> Res<()> {
    work(&app, move |b| {
        if !b.idle() {
            return Err("busy".into());
        }
        b.save_scan();
        let tree = {
            let mut places = b.places.lock().unwrap();
            let place = places.list().iter().find(|p| p.id == id).ok_or("no_scan")?;
            if !place.online(&disks::list()) {
                return Err("no_disk".into());
            }
            let tree = places.load(id).ok_or("no_scan")?;
            places.touch(id);
            tree
        };
        b.put_in_place(tree);
        Ok(())
    })
    .await
}

/// Folders of the home folder that can be chosen one by one. `*` stands for all others.
const PIECES: [&str; 9] = ["Desktop", "Documents", "Downloads", "Pictures", "Movies", "Videos", "Music", "Library", "*"];

/// Every folder in the home folder that belongs to no chosen piece.
fn not_chosen(home: &Path, chosen: &[String]) -> Vec<PathBuf> {
    std::fs::read_dir(home)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter(|e| {
            let name = e.file_name();
            let piece = PIECES.iter().find(|p| name == **p).unwrap_or(&"*");
            !chosen.iter().any(|c| c == piece)
        })
        .map(|e| e.path())
        .collect()
}

#[derive(Serialize)]
pub struct Access {
    /// macOS lets the app read everything. Always true on other systems.
    full: bool,
    /// The user has already decided how much may be read.
    asked: bool,
    pieces: Vec<&'static str>,
    /// Pieces chosen last time, or `None` for the whole home folder.
    only: Option<Vec<String>>,
}

#[tauri::command]
pub async fn access(app: App<'_>) -> Res<Access> {
    work(&app, |b| {
        let home = guard::home().ok_or("no_home")?;
        // Only readable with Full Disk Access. Opening it does not show a prompt.
        let probe = std::fs::File::open(home.join("Library/Application Support/com.apple.TCC/TCC.db"));
        let full = !cfg!(target_os = "macos") || !probe.is_err_and(|e| e.kind() == std::io::ErrorKind::PermissionDenied);
        let s = b.store.lock().unwrap();
        // Checking the folders themselves could show a prompt, their names do not.
        let pieces = PIECES.into_iter().filter(|p| *p == "*" || home.join(p).symlink_metadata().is_ok()).collect();
        Ok(Access { full, asked: s.data.asked, pieces, only: s.data.only.clone() })
    })
    .await
}

/// Stores which pieces of the home folder may be scanned. `None` means all.
#[tauri::command]
pub async fn set_pieces(app: App<'_>, only: Option<Vec<String>>) -> Res<()> {
    if only.as_ref().is_some_and(|o| o.is_empty() || o.iter().any(|p| !PIECES.contains(&p.as_str()))) {
        return Err("bad id".into());
    }
    work(&app, move |b| {
        let mut s = b.store.lock().unwrap();
        s.data.asked = true;
        s.data.only = only;
        s.save()
    })
    .await
}

/// Looks for a newer version now. Returns its number.
#[tauri::command]
pub async fn check_update(app: App<'_>) -> Res<Option<String>> {
    work(&app, |b| {
        let found = update::check()?;
        b.update.lock().unwrap().clone_from(&found);
        Ok(found)
    })
    .await
}

/// Installs the latest version and restarts the app.
#[tauri::command]
pub async fn install_update(handle: AppHandle, app: App<'_>, on_tick: Channel<update::Step>) -> Res<()> {
    if !watch::settled() {
        return Err("move_first".into());
    }
    let b = app.inner().clone();
    let _busy = Busy::start(&b.updating)?;
    update::install(handle, b.clone(), move |step| drop(on_tick.send(step))).await
}

fn browse(page: &'static str) -> Res<()> {
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("/usr/bin/open").arg(page).spawn();
    #[cfg(windows)]
    let r = std::process::Command::new("explorer.exe").arg(page).spawn();
    #[cfg(not(any(windows, target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(page).spawn();
    r.map(drop).map_err(err)
}

/// Opens the release page in the browser.
#[tauri::command]
pub async fn open_releases(app: App<'_>) -> Res<()> {
    work(&app, |_| browse(update::PAGE)).await
}

/// Opens the page for reporting a problem. The address carries no details.
#[tauri::command]
pub async fn open_issues(app: App<'_>) -> Res<()> {
    work(&app, |_| browse("https://github.com/getlorian/gigabelly/issues/new/choose")).await
}

/// Version of the app and the system and the last events, for a problem report.
#[tauri::command]
pub async fn versions(app: App<'_>) -> Res<String> {
    work(&app, |_| Ok(format!("GigaBelly {}\n{} ({})", env!("CARGO_PKG_VERSION"), system_version(), std::env::consts::ARCH) + &log::recent())).await
}

/// Notes the code of an error that was shown to the user.
#[tauri::command]
pub async fn note_error(code: String) -> Res<()> {
    // A code never contains a file name.
    if code.len() <= 60 && code.bytes().all(|b| b.is_ascii_alphanumeric() || b"_- ".contains(&b)) {
        log::line(&format!("error {code}"));
    }
    Ok(())
}

fn system_version() -> String {
    #[cfg(target_os = "macos")]
    let out = std::process::Command::new("/usr/bin/sw_vers").arg("-productVersion").output();
    #[cfg(windows)]
    let out = {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("cmd").args(["/c", "ver"]).creation_flags(CREATE_NO_WINDOW).output()
    };
    #[cfg(not(any(windows, target_os = "macos")))]
    let out = std::process::Command::new("uname").arg("-sr").output();
    let text = out.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    if cfg!(target_os = "macos") || text.is_empty() {
        return format!("{} {text}", std::env::consts::OS).trim().to_string();
    }
    text
}

#[tauri::command]
pub fn cancel(app: App<'_>) {
    if let Some((p, false)) = &*app.scanning.lock().unwrap() {
        p.cancel.store(true, Relaxed);
    }
    if let Some(p) = &*app.hunting.lock().unwrap() {
        p.cancel.store(true, Relaxed);
    }
    if let Some(p) = &*app.moving.lock().unwrap() {
        p.cancel.store(true, Relaxed);
    }
}

fn disk_of(tree: &Tree) -> Option<Disk> {
    disks::list().into_iter().filter(|d| tree.root_path.starts_with(&d.mount)).max_by_key(|d| d.mount.len())
}

#[derive(Serialize)]
pub struct Item {
    id: NodeId,
    name: String,
    /// Containing folder.
    place: String,
    size: u64,
    files: u32,
    mtime: u32,
    kind: Kind,
    dir: bool,
    /// Why this cannot be removed, if it cannot.
    locked: Option<guard::Refusal>,
}

fn item(b: &Belly, t: &Tree, id: NodeId) -> Item {
    let n = t.node(id);
    let path = t.path(id);
    Item {
        id,
        name: t.name(id).to_string(),
        place: path.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
        size: n.size,
        files: n.files,
        mtime: n.mtime,
        kind: n.kind,
        dir: n.is_dir(),
        locked: if id == ROOT { Some(guard::Refusal::NotOurs) } else { b.guard().check_location(&path).err() },
    }
}

#[derive(Serialize)]
pub struct KindTotal {
    kind: Kind,
    size: u64,
    files: u32,
}
#[derive(Serialize)]
pub struct Overview {
    /// Scan number. Sent back with plan requests to identify which scan the ids are from.
    scan: u64,
    root: String,
    whole_disk: bool,
    size: u64,
    files: u32,
    folders: usize,
    denied: usize,
    /// Folders left out on request of the user.
    skipped: usize,
    /// For a whole disk or the home folder, as it was at the time of the scan.
    balance: Option<Balance>,
    disk: Option<Disk>,
    kinds: Vec<KindTotal>,
    suspects: Vec<Item>,
}

#[tauri::command]
pub async fn overview(app: App<'_>) -> Res<Overview> {
    work(&app, |b| {
        b.with_tree(|t| {
            let mut kinds: Vec<KindTotal> = t
                .by_kind(ROOT)
                .iter()
                .zip(Kind::ALL)
                .filter(|(v, k)| v.0 > 0 && *k != Kind::Folder)
                .map(|(&(size, files), kind)| KindTotal { kind, size, files })
                .collect();
            kinds.sort_by_key(|k| std::cmp::Reverse(k.size));
            let disk = disk_of(t);
            Ok(Overview {
                scan: t.scanned_at,
                root: t.root_path.to_string_lossy().into_owned(),
                whole_disk: disk.as_ref().is_some_and(|d| t.root_path == *d.mount),
                size: t.node(ROOT).size,
                files: t.node(ROOT).files,
                folders: t.iter().filter(|(_, n)| n.flags & F_DIR != 0).count(),
                denied: t.iter().filter(|(_, n)| n.flags & F_DENIED != 0).count(),
                skipped: t.skipped.len(),
                balance: t.balance,
                disk,
                kinds,
                suspects: suspects(t).into_iter().map(|i| item(b, t, i)).collect(),
            })
        })
    })
    .await
}

/// Returns up to six large folders or files outside of the trash, descending into folders whose size is
/// concentrated deeper, so the list names what actually takes the space.
fn suspects(t: &Tree) -> Vec<NodeId> {
    let kids = |id| t.children_by_size(id).into_iter().filter(|&c| !guard::is_trash(t.name(c)));
    let mut list: Vec<NodeId> = kids(ROOT).take(40).collect();
    for _ in 0..60 {
        // Expand the first large folder that mostly wraps a large child.
        let Some(at) = list.iter().take(8).position(|&id| {
            let n = t.node(id);
            let top = t.children(id).map(|c| t.node(c).size).max().unwrap_or(0);
            let depth = t.ancestry(id).len();
            n.is_dir() && !guard::is_package(t.name(id)) && (depth < 4 || top > n.size / 2) && top > n.size / 5
        }) else {
            break;
        };
        let id = list.remove(at);
        list.extend(kids(id).take(20));
        list.sort_unstable_by_key(|&i| std::cmp::Reverse(t.node(i).size));
        list.truncate(40);
    }
    list.truncate(6);
    list
}

#[derive(Deserialize)]
pub struct Query {
    text: String,
    kind: Option<Kind>,
    min_mb: u64,
    /// Positive: not changed for this many days. Negative: changed within them.
    days: i64,
}

#[tauri::command]
pub async fn search(app: App<'_>, query: Query) -> Res<Contents> {
    work(&app, move |b| {
        let edge = u32::try_from(now_secs().saturating_sub(query.days.unsigned_abs().min(36_500) * 86_400)).unwrap_or(u32::MAX);
        let f = Filter {
            text: query.text.chars().take(200).collect(),
            kind: query.kind,
            min_size: query.min_mb.min(1 << 30) * 1_000_000,
            before: (query.days > 0).then_some(edge),
            after: (query.days < 0).then_some(edge),
        };
        b.with_tree(|t| {
            let ids = t.search(&f);
            let items: Vec<Item> = ids.iter().take(200).map(|&i| item(b, t, i)).collect();
            Ok(Contents { more: ids.len() - items.len(), items })
        })
    })
    .await
}

#[derive(Serialize)]
pub struct Contents {
    items: Vec<Item>,
    /// Number of smaller items left out of the list.
    more: usize,
}

#[derive(Serialize)]
pub struct Basket {
    /// Selected items, largest first. What is inside another selected item is left out.
    items: Vec<Item>,
    size: u64,
    /// Can no longer be selected, because it was removed or is protected now.
    gone: Vec<NodeId>,
}

impl Belly {
    fn basket(&self, ids: Vec<NodeId>, scan: u64) -> Res<Basket> {
        self.with_tree(|t| {
            if t.scanned_at != scan {
                return Err("stale_plan".into());
            }
            let guard = self.guard();
            let free = |&i: &NodeId| t.get(i).is_some() && !t.is_gone(i) && guard.check_location(&t.path(i)).is_ok();
            let (kept, gone): (Vec<NodeId>, Vec<NodeId>) = ids.into_iter().partition(free);
            let picked: HashSet<NodeId> = kept.iter().copied().collect();
            let inner = |i: NodeId| t.ancestry(i).iter().any(|a| *a != i && picked.contains(a));
            let mut items: Vec<Item> = picked.iter().filter(|&&i| !inner(i)).map(|&i| item(self, t, i)).collect();
            items.sort_by_key(|i| (std::cmp::Reverse(i.size), i.id));
            Ok(Basket { size: items.iter().map(|i| i.size).sum(), items, gone })
        })
    }
}

/// Describes a selection that was made on several pages.
#[tauri::command]
pub async fn basket(app: App<'_>, ids: Vec<NodeId>, scan: u64) -> Res<Basket> {
    work(&app, move |b| b.basket(ids, scan)).await
}

/// Direct children of a folder, largest first.
#[tauri::command]
pub async fn folder(app: App<'_>, id: NodeId) -> Res<Contents> {
    work(&app, move |b| {
        b.with_tree(|t| {
            t.get(id).ok_or("no_node")?;
            let kids = t.children_by_size(id);
            let items: Vec<Item> = kids.iter().take(500).map(|&i| item(b, t, i)).collect();
            Ok(Contents { more: kids.len() - items.len(), items })
        })
    })
    .await
}

#[derive(Serialize)]
pub struct NodeInfo {
    item: Item,
    crumbs: Vec<(NodeId, String)>,
}

#[tauri::command]
pub async fn node_info(app: App<'_>, id: NodeId) -> Res<NodeInfo> {
    work(&app, move |b| {
        b.with_tree(|t| {
            t.get(id).ok_or("no_node")?;
            let crumbs = t.ancestry(id).into_iter().map(|i| (i, t.name(i).to_string())).collect();
            Ok(NodeInfo { item: item(b, t, id), crumbs })
        })
    })
    .await
}

#[tauri::command]
pub async fn big_boys(app: App<'_>, kind: Option<Kind>) -> Res<Vec<Item>> {
    work(&app, move |b| {
        b.with_tree(|t| {
            let ids = t.biggest(200, |_, n| kind.is_none_or(|k| k == n.kind));
            Ok(ids.into_iter().map(|i| item(b, t, i)).collect())
        })
    })
    .await
}

#[tauri::command]
pub async fn fossils(app: App<'_>, years: u32) -> Res<Vec<Item>> {
    work(&app, move |b| {
        let guard = b.guard();
        b.with_tree(|t| {
            let limit = now_secs().saturating_sub(years.clamp(1, 50) as u64 * 31_557_600) as u32;
            // An mtime of 0 means unknown. Protected files and new arrivals are excluded.
            let now = now_secs();
            let ids = t.biggest(200, |i, n| {
                n.mtime > 86_400 && n.mtime < limit && n.size > 1_000_000 && guard.check_location(&t.path(i)).is_ok() && arrived::settled(&t.path(i), now)
            });
            Ok(ids.into_iter().map(|i| item(b, t, i)).collect())
        })
    })
    .await
}

#[derive(Serialize)]
pub struct Forgotten {
    /// `None` if the scan does not cover the folder.
    downloads: Option<Vec<Item>>,
    screenshots: Option<Vec<Item>>,
}

/// What has been in the download folder and among the screenshots for long.
#[tauri::command]
pub async fn forgotten(app: App<'_>, months: u32) -> Res<Forgotten> {
    const MONTH: u64 = 31_557_600 / 12;
    work(&app, move |b| {
        let guard = b.guard();
        let home = guard::home().ok_or("no_home")?;
        b.with_tree(|t| {
            let (now, age) = (now_secs(), u64::from(months.clamp(1, 120)) * MONTH);
            let items = |ids: Vec<NodeId>| ids.into_iter().filter(|&i| guard.check_location(&t.path(i)).is_ok()).take(500).map(|i| item(b, t, i)).collect();
            Ok(Forgotten { downloads: forgotten::downloads(t, &home, now, age).map(items), screenshots: forgotten::screenshots(t, &home, now, age).map(items) })
        })
    })
    .await
}

#[tauri::command]
pub async fn startup_list(app: App<'_>) -> Res<Vec<startup::Starter>> {
    work(&app, |_| Ok(startup::list())).await
}

#[tauri::command]
pub async fn open_startup_settings(app: App<'_>) -> Res<()> {
    work(&app, |_| {
        #[cfg(target_os = "macos")]
        std::process::Command::new("/usr/bin/open").arg("x-apple.systempreferences:com.apple.LoginItems-Settings.extension").spawn().map_err(err)?;
        #[cfg(windows)]
        std::process::Command::new("explorer.exe").arg("ms-settings:startupapps").spawn().map_err(err)?;
        Ok(())
    })
    .await
}

/// Saves the summary card, which the window sends as a PNG. Returns false if the user cancels.
#[tauri::command]
pub async fn save_card(handle: AppHandle, app: App<'_>, request: tauri::ipc::Request<'_>) -> Res<bool> {
    let tauri::ipc::InvokeBody::Raw(png) = request.body() else { return Err("no_picture".into()) };
    if !png.starts_with(b"\x89PNG\r\n\x1a\n") || png.len() > 20_000_000 {
        return Err("no_picture".into());
    }
    let png = png.clone();
    work(&app, move |_| {
        let Some(file) = handle.dialog().file().set_file_name("gigabelly.png").add_filter("png", &["png"]).blocking_save_file() else { return Ok(false) };
        std::fs::write(file.into_path().map_err(|_| "not_folder")?, png).map_err(err)?;
        Ok(true)
    })
    .await
}

#[derive(Serialize)]
pub struct Suggestion {
    #[serde(flatten)]
    finding: Finding,
    details: Vec<Item>,
    /// How much came back after the last cleanup.
    refill: Option<refill::Refill>,
}

#[tauri::command]
pub async fn suggestions(app: App<'_>) -> Res<Vec<Suggestion>> {
    work(&app, |b| {
        b.with_tree(|t| {
            Ok(rules::suggest(t, &b.guard(), guard::home().as_deref(), t.scanned_at)
                .into_iter()
                .map(|f| suggestion(b, t, f))
                .collect())
        })
    })
    .await
}

#[derive(Serialize)]
pub struct Room {
    picked: Vec<Suggestion>,
    yours: Vec<Suggestion>,
    stuck: Vec<Stuck>,
    size: u64,
}

/// A safe item that cannot be moved at the moment.
#[derive(Serialize)]
pub struct Stuck {
    id: NodeId,
    path: String,
    size: u64,
    error: String,
    /// A cleanup has already failed to move it.
    tried: bool,
}

/// Suggests what to remove to gain `bytes`. Nothing is planned yet.
#[tauri::command]
pub async fn make_room(app: App<'_>, bytes: u64) -> Res<Room> {
    work(&app, move |b| {
        b.with_tree(|t| {
            let guard = b.guard();
            let found = rules::suggest(t, &guard, guard::home().as_deref(), t.scanned_at);
            let r = room::make(t, &guard, found, bytes, &Running::now(), &b.refused_paths(), now_secs());
            let view = |f: Vec<Finding>| f.into_iter().map(|f| suggestion(b, t, f)).collect();
            let refused = b.refused.lock().unwrap();
            let stuck = r.stuck.iter().map(|&i| {
                let path = t.path(i).to_string_lossy().into_owned();
                let before = refused.iter().find(|f| f.path == path);
                Stuck { id: i, size: t.node(i).size, tried: before.is_some(), error: before.map_or("Running".into(), |f| f.error.clone()), path }
            });
            Ok(Room { size: r.size, picked: view(r.picked), yours: view(r.yours), stuck: stuck.collect() })
        })
    })
    .await
}

fn suggestion(b: &Belly, t: &Tree, f: Finding) -> Suggestion {
    Suggestion { refill: refill::of(&b.refills.lock().unwrap(), t, &f.items), details: f.items.iter().take(300).map(|&i| item(b, t, i)).collect(), finding: f }
}

#[derive(Clone, Serialize)]
pub struct HuntTick {
    stage: u64,
    done: u64,
    total: u64,
}
#[derive(Serialize)]
pub struct Army {
    size: u64,
    waste: u64,
    files: Vec<Item>,
}

#[tauri::command]
pub async fn find_clones(app: App<'_>, min_mb: u64, on_tick: Channel<HuntTick>) -> Res<Vec<Army>> {
    let min = min_mb.clamp(1, 100_000) * 1_000_000;
    work(&app, move |b| Ok(hunt(b, &b.clones, on_tick, |t, g, n, p| dupes::find(t, g, min, n, p))?.0)).await
}

#[derive(Serialize)]
pub struct Looks {
    groups: Vec<Army>,
    /// HEIC photos that could not be opened and are missing from the comparison.
    unread: u64,
}

/// Similar photos. Files under 50 KB are skipped as likely icons.
#[tauri::command]
pub async fn find_looks(app: App<'_>, on_tick: Channel<HuntTick>) -> Res<Looks> {
    work(&app, move |b| {
        let (groups, unread) = hunt(b, &b.looks, on_tick, |t, g, n, p| similar::find(t, g, 50_000, n, p))?;
        Ok(Looks { groups, unread })
    })
    .await
}

/// Returns the groups and the number of photos that could not be opened.
fn hunt(
    b: &Belly, slot: &Mutex<Vec<CloneGroup>>, on_tick: Channel<HuntTick>,
    find: impl Fn(&Tree, &Guard, usize, &DupeProgress) -> Vec<CloneGroup> + Sync,
) -> Res<(Vec<Army>, u64)> {
    {
        let p = Arc::new(DupeProgress::default());
        {
            let mut h = b.hunting.lock().unwrap();
            if h.is_some() {
                return Err("busy".into());
            }
            *h = Some(p.clone());
        }
        let threads = b.store.lock().unwrap().data.settings.appetite.threads();
        let guard = b.guard();
        let found = b.with_tree(|t| {
            std::thread::scope(|s| {
                let job = s.spawn(|| find(t, &guard, threads, &p));
                while !job.is_finished() {
                    let _ = on_tick.send(HuntTick {
                        stage: p.stage.load(Relaxed),
                        done: p.done.load(Relaxed),
                        total: p.total.load(Relaxed),
                    });
                    std::thread::sleep(Duration::from_millis(100));
                }
                let mut groups = job.join().map_err(|_| "hunt_crashed")?;
                // The page may still show the earlier groups, so they stay protected.
                if p.cancel.load(Relaxed) {
                    return Err("hunt_stopped".into());
                }
                groups.truncate(300);
                let view = groups
                    .iter()
                    .map(|g| Army { size: g.size, waste: g.waste, files: g.files.iter().map(|&i| item(b, t, i)).collect() })
                    .collect();
                *slot.lock().unwrap() = groups;
                Ok((view, p.unread.load(Relaxed)))
            })
        });
        *b.hunting.lock().unwrap() = None;
        found
    }
}

/// Which groups must keep at least one member.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Groups {
    None,
    Clones,
    Looks,
}

#[tauri::command]
pub async fn make_plan(app: App<'_>, ids: Vec<NodeId>, groups: Groups, scan: u64) -> Res<Plan> {
    work(&app, move |b| {
        b.list_known()?;
        b.refresh_guard();
        b.with_tree(|t| {
            // Ids from an earlier scan would refer to other files.
            if t.scanned_at != scan {
                return Err("stale_plan".into());
            }
            let groups = match groups {
                Groups::None => None,
                Groups::Clones => Some(b.clones.lock().unwrap()),
                Groups::Looks => Some(b.looks.lock().unwrap()),
            };
            // The same folders are left out as in the scan, or sizes would differ.
            let skip: Vec<PathBuf> = t.skipped.iter().map(PathBuf::from).collect();
            let look = |p: &std::path::Path| {
                let o = ScanOptions { root: p.into(), appetite: Appetite::Normal, skip: skip.clone() };
                belly_core::scan(&o, &Progress::default()).ok().map(|t| (t.node(ROOT).size, t.node(ROOT).files, t.node(ROOT).mtime))
            };
            let old = now_secs().saturating_sub(t.scanned_at) > FRESH;
            let mut plan = diet::plan(t, &b.guard(), &ids, groups.as_ref().map(|g| g.as_slice()), old.then_some(&look));
            cloud::Places::now().mark(&mut plan);
            sensitive::Places::now().mark(&mut plan, Some(t));
            unsent::mark(&mut plan, t);
            *b.plan.lock().unwrap() = Some(plan.clone());
            Ok(plan)
        })
    })
    .await
}

#[derive(Serialize)]
pub struct Done {
    #[serde(flatten)]
    out: Outcome,
    /// Number used to undo this cleanup.
    undo: Option<u64>,
}

#[tauri::command]
pub async fn execute_plan(app: App<'_>, token: String, on_tick: Channel<(usize, u64)>) -> Res<Done> {
    work_arc(&app, move |b| {
        // Held until the undo list is saved, because the app may quit right after.
        let _busy = Busy::start(&b.cleaning)?;
        b.refresh_guard();
        // A plan runs once, and only if its token matches the one the user saw.
        let plan = b.plan.lock().unwrap().take_if(|p| p.token == token).ok_or("stale_plan")?;
        let mut slot = b.tree_to_change();
        let scan = slot.as_ref().map_or(0, |t| t.scanned_at);
        let journal = std::cell::RefCell::new(Journal::start(&b.journal_file(), scan));
        let known: HashMap<&Path, &diet::PlanItem> = plan.items.iter().map(|i| (Path::new(&i.path), i)).collect();
        let bin = |p: &Path| {
            if b.stopping.load(Relaxed) {
                return Err(std::io::ErrorKind::Interrupted.into());
            }
            if let (Some(j), Some(i)) = (&mut *journal.borrow_mut(), known.get(p)) {
                j.announce(i);
            }
            trash::move_to_trash(p)
        };
        let mut out = diet::execute(slot.as_mut(), &b.guard(), &plan, bin, |n, bytes, moved| {
            if let (Some(j), Some(m)) = (&mut *journal.borrow_mut(), moved) {
                j.add(m);
            }
            let _ = on_tick.send((n, bytes));
        });
        drop(slot);
        // Windows does not remove an open file.
        drop(journal);
        b.note_refused(&plan, &out);
        let trail = std::mem::take(&mut out.trail);
        b.change_refills(|all| refill::add(all, &trail, now_secs()));
        let undo = (!trail.is_empty()).then(|| {
            let mut all = b.undo.lock().unwrap();
            let ts = undo::push(&mut all, undo::Batch { ts: now_secs(), scan, items: trail });
            (ts, b.save_undo(&mut all))
        });
        // Otherwise it is read at the next start.
        if undo.is_none_or(|(_, saved)| saved) {
            let _ = std::fs::remove_file(b.journal_file());
        }
        let undo = undo.map(|(ts, _)| ts);
        if !out.moved.is_empty() {
            b.remember();
        }
        let mut s = b.store.lock().unwrap();
        s.data.count_cleaned(out.bytes, now_secs());
        let _ = s.save();
        Ok(Done { out, undo })
    })
    .await
}

/// Record of the running cleanup. The undo list is saved only at its end, and without this
/// file the app would not know what it moved if it were cut off. Each item has a line before
/// it is moved, without its new location, and one after.
struct Journal(std::fs::File);
impl Journal {
    fn start(file: &Path, scan: u64) -> Option<Self> {
        let mut f = std::fs::File::create(file).ok()?;
        writeln!(f, "{}", serde_json::to_string(&(now_secs(), scan)).ok()?).ok()?;
        Some(Journal(f))
    }
    fn announce(&mut self, i: &diet::PlanItem) {
        let from = PathBuf::from(&i.path);
        let Ok(stamp) = guard::Stamp::of(&from) else { return };
        self.add(&undo::Moved { from, to: PathBuf::new(), stamp, size: i.size, files: i.files.into(), id: i.id, copy: None, volume: None });
    }
    fn add(&mut self, m: &undo::Moved) {
        if let Ok(line) = serde_json::to_string(m) {
            let _ = self.0.write_all(format!("{line}\n").as_bytes());
        }
    }
    fn read(file: &Path) -> Option<undo::Batch> {
        let text = std::fs::read_to_string(file).ok()?;
        let mut lines = text.lines();
        let (ts, scan) = serde_json::from_str(lines.next()?).ok()?;
        let mut items: Vec<undo::Moved> = vec![];
        let mut open: Option<undo::Moved> = None;
        // The last line may be cut off.
        for m in lines.filter_map(|l| serde_json::from_str::<undo::Moved>(l).ok()) {
            if m.to.as_os_str().is_empty() {
                open = Some(m);
            } else {
                open = None;
                items.push(m);
            }
        }
        // Cut off after the move, but before that was noted.
        if let Some(mut m) = open.filter(|m| std::fs::symlink_metadata(&m.from).is_err()) {
            if let Some(to) = trash::find(&m.from, &m.stamp, ts) {
                m.volume = disks::volume(&to);
                m.to = to;
                items.push(m);
            }
        }
        Some(undo::Batch { ts, scan, items })
    }
}

/// Set while files are moved or erased, so that nothing else changes them.
struct Busy<'a>(&'a AtomicBool);
impl<'a> Busy<'a> {
    fn start(flag: &'a AtomicBool) -> Res<Self> {
        if flag.swap(true, Relaxed) { Err("busy".into()) } else { Ok(Busy(flag)) }
    }
}
impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.store(false, Relaxed);
    }
}

/// Erases the given cleanups from the trash for good. Everything else in it stays.
#[tauri::command]
pub async fn erase_ours(app: App<'_>, batches: Vec<u64>, on_tick: Channel<usize>) -> Res<Erased> {
    work(&app, move |b| {
        b.list_known()?;
        let _busy = Busy::start(&b.cleaning)?;
        let guard = b.guard();
        let mut total = Erased::default();
        for ts in batches {
            if b.stopping.load(Relaxed) {
                break;
            }
            let (scan, items) = {
                let mut all = b.undo.lock().unwrap();
                let Some(batch) = all.iter_mut().find(|u| u.ts == ts) else { continue };
                let taken = (batch.scan, std::mem::take(&mut batch.items));
                b.save_undo(&mut all);
                taken
            };
            let before = total.count;
            let (done, left) = erase::erase(items, &guard, |n| drop(on_tick.send(before + n)));
            total.count += done.count;
            total.bytes += done.bytes;
            total.failed.extend(done.failed);
            if !left.is_empty() {
                let mut all = b.undo.lock().unwrap();
                all.push(undo::Batch { ts, scan, items: left });
                all.sort_by_key(|u| u.ts);
                b.save_undo(&mut all);
            }
        }
        Ok(total)
    })
    .await
}

/// Disks that something from the current scan could be moved to.
#[tauri::command]
pub async fn move_targets(app: App<'_>) -> Res<Vec<Disk>> {
    work(&app, |b| {
        b.with_tree(|t| {
            let Some(from) = disk_of(t) else { return Ok(vec![]) };
            Ok(disks::list().into_iter().filter(|d| relocate::suitable(&from, d)).collect())
        })
    })
    .await
}

#[tauri::command]
pub async fn plan_move(app: App<'_>, ids: Vec<NodeId>, scan: u64, mount: String) -> Res<relocate::Job> {
    work(&app, move |b| {
        b.list_known()?;
        if b.cleaning.load(Relaxed) {
            return Err("busy".into());
        }
        b.refresh_guard();
        let plan = b.with_tree(|t| {
            if t.scanned_at != scan {
                return Err("stale_plan".into());
            }
            Ok(diet::plan(t, &b.guard(), &ids, None, None))
        });
        let mut plan = plan?;
        let from = b.with_tree(|t| disk_of(t).ok_or("no_disk".into()))?;
        let to = disks::list().into_iter().find(|d| d.mount == mount && relocate::suitable(&from, d)).ok_or("no_disk")?;
        relocate::sweep(&to).map_err(err)?;
        cloud::Places::now().mark(&mut plan);
        let job = relocate::prepare(plan, &to);
        *b.job.lock().unwrap() = Some(job.clone());
        Ok(job)
    })
    .await
}

/// Something that was moved to another disk.
#[derive(Clone, Serialize, Deserialize)]
pub struct Away {
    ts: u64,
    from: PathBuf,
    size: u64,
    copy: relocate::Copy,
}
#[derive(Serialize)]
pub struct AwayInfo {
    ts: u64,
    from: String,
    path: String,
    disk: String,
    size: u64,
    /// The copy can be reached right now.
    online: bool,
}
#[derive(Clone, Serialize)]
pub struct MoveTick {
    /// Copying and checking both count, so this ends at twice the size.
    done: u64,
    item: usize,
}
#[derive(Default, Serialize)]
pub struct MoveDone {
    count: usize,
    bytes: u64,
    failed: Vec<diet::Failure>,
    /// Number used to undo it, while the originals are in the trash.
    undo: Option<u64>,
    stopped: bool,
}

#[tauri::command]
pub async fn execute_move(app: App<'_>, token: String, on_tick: Channel<MoveTick>) -> Res<MoveDone> {
    work_arc(&app, move |b| {
        let job = b.job.lock().unwrap().take_if(|j| j.token == token).ok_or("stale_plan")?;
        b.list_known()?;
        if !job.fits {
            return Err("full".into());
        }
        // Another disk may have been connected at the same place since.
        if !disks::list().iter().any(|d| d.mount == job.disk.mount && d.id() == job.disk.id()) {
            return Err("no_disk".into());
        }
        let _busy = Busy::start(&b.cleaning)?;
        let progress = Arc::new(relocate::Progress::default());
        *b.moving.lock().unwrap() = Some(progress.clone());
        let _ = serde_json::to_vec(&job.disk.id()).map(|j| history::write_atomic(&b.moving_file(), &j));
        let at = std::sync::atomic::AtomicUsize::new(0);
        let done = std::thread::scope(|s| {
            let run = s.spawn(|| b.move_all(&job, &progress, &at));
            while !run.is_finished() {
                let _ = on_tick.send(MoveTick { done: progress.done.load(Relaxed), item: at.load(Relaxed) });
                std::thread::sleep(Duration::from_millis(150));
            }
            run.join().map_err(|_| "move_crashed".to_string())
        });
        *b.moving.lock().unwrap() = None;
        // After a crash of the thread the unfinished copy may still be there.
        if done.is_ok() {
            let _ = std::fs::remove_file(b.moving_file());
        }
        done
    })
    .await
}

impl Belly {
    fn moves_file(&self) -> PathBuf {
        self.dir.join("moves.json")
    }
    fn moves(&self) -> Vec<Away> {
        std::fs::read(self.moves_file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    /// Each original goes to the trash as soon as its copy is verified, so that stopping
    /// halfway leaves nothing in between.
    fn move_all(self: &Arc<Self>, job: &relocate::Job, progress: &relocate::Progress, at: &std::sync::atomic::AtomicUsize) -> MoveDone {
        let mut out = MoveDone::default();
        for (n, item) in job.items.iter().enumerate() {
            at.store(n, Relaxed);
            let fail = |error: String| diet::Failure { path: item.path.clone(), error };
            let path = PathBuf::from(&item.path);
            let mount = disks::list().into_iter().filter(|d| path.starts_with(&d.mount)).max_by_key(|d| d.mount.len()).map(|d| d.mount).unwrap_or_default();
            let copy = match relocate::copy(item, &mount, &job.disk, progress) {
                Ok(c) => c,
                Err(_) if progress.cancel.load(Relaxed) => {
                    out.stopped = true;
                    break;
                }
                Err(e) => {
                    out.failed.push(fail(err(e)));
                    continue;
                }
            };
            let loose = diet::Loose { path: path.clone(), size: item.size, files: item.files, stamp: item.stamp.clone(), app: None };
            let guard = self.guard();
            let mut slot = self.tree_to_change();
            let plan = diet::plan_loose(slot.as_ref(), &guard, &[loose]);
            let scan = slot.as_ref().map_or(0, |t| t.scanned_at);
            let mut done = diet::execute(slot.as_mut(), &guard, &plan, trash::move_to_trash, |_, _, _| {});
            drop(slot);
            // The copy is complete either way, so the user can always find it.
            let mut all = self.moves();
            all.push(Away { ts: now_secs(), from: path, size: item.size, copy: copy.clone() });
            let extra = all.len().saturating_sub(300);
            all.drain(..extra);
            let _ = serde_json::to_vec(&all).map(|j| history::write_atomic(&self.moves_file(), &j));
            if done.count == 0 {
                out.failed.push(fail("move_stayed".into()));
                continue;
            }
            out.count += 1;
            out.bytes += item.size;
            done.trail.iter_mut().for_each(|m| m.copy = Some(copy.clone()));
            let mut all = self.undo.lock().unwrap();
            match all.iter_mut().find(|u| Some(u.ts) == out.undo && u.scan == scan) {
                Some(batch) => batch.items.append(&mut done.trail),
                None if done.trail.is_empty() => {}
                None => out.undo = Some(undo::push(&mut all, undo::Batch { ts: now_secs(), scan, items: done.trail })),
            }
            self.save_undo(&mut all);
        }
        if out.count > 0 {
            self.remember();
            let mut s = self.store.lock().unwrap();
            s.data.count_cleaned(out.bytes, now_secs());
            let _ = s.save();
        }
        out
    }

    fn named(&self, changes: Vec<Change>, root: &str) -> Vec<Grown> {
        let tree = self.tree.read().unwrap();
        let tree = tree.as_ref().filter(|t| t.root_path.to_string_lossy() == root);
        changes.into_iter().map(|c| Grown { name: history::short_name(&c.path), id: tree.and_then(|t| t.find(Path::new(&c.path))), change: c }).collect()
    }
}

/// What has been moved to other disks, newest first.
#[tauri::command]
pub async fn moved_list(app: App<'_>) -> Res<Vec<AwayInfo>> {
    work(&app, |b| {
        let info = |a: Away| AwayInfo {
            ts: a.ts, size: a.size, online: std::fs::symlink_metadata(&a.copy.path).is_ok(),
            from: a.from.to_string_lossy().into_owned(), path: a.copy.path.to_string_lossy().into_owned(), disk: a.copy.name,
        };
        Ok(b.moves().into_iter().rev().map(info).collect())
    })
    .await
}

/// `index` counts from the newest, as in `moved_list`.
#[tauri::command]
pub async fn reveal_moved(app: App<'_>, index: usize) -> Res<()> {
    work(&app, move |b| {
        let path = b.moves().into_iter().rev().nth(index).map(|a| a.copy.path);
        show_in_folder(path.filter(|p| std::fs::symlink_metadata(p).is_ok()).ok_or("no_disk")?)
    })
    .await
}

#[derive(Serialize)]
pub struct Undoable {
    ts: u64,
    count: usize,
    bytes: u64,
}

/// Cleanups with items still in the trash, newest first.
#[tauri::command]
pub async fn undo_list(app: App<'_>) -> Res<Vec<Undoable>> {
    work(&app, |b| {
        let all = b.undo.lock().unwrap().clone();
        Ok(all
            .iter()
            .rev()
            .filter_map(|u| {
                let left: Vec<_> = u.items.iter().filter(|m| undo::in_trash(m)).collect();
                (!left.is_empty()).then(|| Undoable { ts: u.ts, count: left.len(), bytes: left.iter().map(|m| m.size).sum() })
            })
            .collect())
    })
    .await
}

#[tauri::command]
pub async fn undo_batch(app: App<'_>, ts: u64) -> Res<undo::Restored> {
    work_arc(&app, move |b| {
        let _busy = Busy::start(&b.cleaning)?;
        // Lock order as in `execute_plan`: the tree first.
        let mut slot = b.tree_to_change();
        let mut all = b.undo.lock().unwrap();
        let at = all.iter().position(|u| u.ts == ts).ok_or("undo_lost")?;
        let (batch, newer) = all[at..].split_first_mut().ok_or("undo_lost")?;
        let before: Vec<PathBuf> = batch.items.iter().map(|m| m.from.clone()).collect();
        let done = undo::restore(batch, newer);
        if done.count > 0 {
            // A path that failed to return is forgotten too, which only loses a remark.
            b.change_refills(|all| refill::forget(all, before.iter().map(PathBuf::as_path)));
        }
        // Ids from another scan would restore the wrong nodes.
        let scan = batch.scan;
        let shown = slot.as_mut().filter(|t| t.scanned_at == scan);
        let other = shown.is_none();
        if let Some(t) = shown {
            done.ids.iter().for_each(|&i| t.restore(i));
        }
        drop(slot);
        b.save_undo(&mut all);
        // Released first: `places` is locked before the tree elsewhere.
        drop(all);
        // The cleanup may belong to a saved scan that is not the current one.
        if other && !done.ids.is_empty() {
            let places = b.places.lock().unwrap();
            if let Some(mut t) = places.load(scan) {
                done.ids.iter().for_each(|&i| t.restore(i));
                let _ = places.rewrite(&t);
            }
        }
        if done.count > 0 {
            b.remember();
            let mut s = b.store.lock().unwrap();
            s.data.uncount_cleaned(done.bytes, ts);
            let _ = s.save();
        }
        Ok(done)
    })
    .await
}

/// Installed apps with their files. Measuring takes a few seconds, so the list is
/// cached; `fresh` measures again.
#[tauri::command]
pub async fn list_apps(app: App<'_>, fresh: bool, on_tick: Channel<HuntTick>) -> Res<Apps> {
    work(&app, move |b| {
        let appetite = b.store.lock().unwrap().data.settings.appetite;
        // Held while refreshing. Otherwise two calls could list the same leftovers under
        // different keys.
        let mut slot = b.apps.lock().unwrap();
        if let Some(l) = slot.as_mut().filter(|_| !fresh) {
            l.refresh(&b.guard(), appetite);
            return Ok(l.clone());
        }
        drop(slot);
        let mut list = apps::list(&b.guard(), appetite, &|done, total| {
            let _ = on_tick.send(HuntTick { stage: 0, done, total });
        });
        let mut slot = b.apps.lock().unwrap();
        if let Some(mut old) = slot.take() {
            old.refresh(&b.guard(), appetite);
            list.inherit(old);
        }
        *slot = Some(list.clone());
        Ok(list)
    })
    .await
}

/// Starts the uninstaller of a Windows program from the last list, or asks the store that
/// manages the app. Returns false if the elevation prompt was declined.
#[tauri::command]
pub async fn uninstall_app(handle: AppHandle, app: App<'_>, key: u32) -> Res<bool> {
    #[cfg(windows)]
    let window = tauri::Manager::get_webview_window(&handle, "main").and_then(|w| w.hwnd().ok()).map_or(0, |h| h.0 as isize);
    #[cfg(not(windows))]
    let window = {
        let _ = handle;
        0
    };
    work(&app, move |b| {
        b.list_known()?;
        let (entry, managed) = {
            let list = b.apps.lock().unwrap();
            let found = list.as_ref().and_then(|l| l.apps.iter().find(|a| a.parts.first().is_some_and(|p| p.key == key)));
            found.map(|a| (a.entry.clone(), a.managed.clone())).ok_or("stale_plan")?
        };
        if let Some(m) = managed {
            if apps::held(&m, &b.guard()) {
                return Err("app_kept".into());
            }
            open_store(&m)?;
            *b.removing.lock().unwrap() = Some(Removing::Managed(m));
            return Ok(true);
        }
        let entry = entry.ok_or("stale_plan")?;
        let mut slot = b.removing.lock().unwrap();
        // Its window is still open. A second one would get in its way.
        if slot.as_ref().is_some_and(|r| matches!(r, Removing::Program(p) if p.entry == entry) && r.open()) {
            return Ok(true);
        }
        let started = programs::uninstall(&entry, &b.guard(), window).map_err(err)?;
        let yes = started.is_some();
        if yes {
            *slot = started.map(Removing::Program);
        }
        Ok(yes)
    })
    .await
}

/// Fails if nothing on this computer opens the address of the store.
fn open_store(m: &stores::Managed) -> Res<()> {
    #[cfg(target_os = "macos")]
    let opened = std::process::Command::new("/usr/bin/open").arg(m.removal()).status().is_ok_and(|s| s.success());
    // Explorer reports failure even when it opens an address.
    #[cfg(not(target_os = "macos"))]
    let opened = std::process::Command::new("explorer.exe").arg(m.removal()).spawn().is_ok();
    if opened { Ok(()) } else { Err("no_store".into()) }
}

#[derive(Serialize)]
pub struct Removal {
    /// The program is no longer registered.
    gone: bool,
    /// The uninstaller still runs. It may also continue in a process of its own.
    open: bool,
}

/// State of the last started uninstaller. Cheap enough to be polled.
#[tauri::command]
pub async fn uninstall_state(app: App<'_>) -> Res<Removal> {
    work(&app, |b| {
        let slot = b.removing.lock().unwrap();
        let r = slot.as_ref().ok_or("stale_plan")?;
        Ok(Removal { gone: r.gone(), open: r.open() })
    })
    .await
}

/// What the program removed last has left behind. Fails while it is still installed.
#[tauri::command]
pub async fn uninstall_rest(app: App<'_>) -> Res<Vec<apps::Part>> {
    work_arc(&app, |b| {
        let slot = b.removing.lock().unwrap();
        let removed = slot.as_ref().ok_or("stale_plan")?;
        if !removed.gone() {
            return Err("app_stayed".into());
        }
        let appetite = b.store.lock().unwrap().data.settings.appetite;
        let (folder, left) = {
            let mut slot = b.apps.lock().unwrap();
            let list = slot.as_mut().ok_or("stale_plan")?;
            let app = list.apps.iter().find(|a| removed.is(a));
            let folder = app.and_then(|a| a.parts.first()).map(|p| p.path.clone());
            // Shortcuts to a managed app keep their keys when they become leftovers.
            let keys: Vec<u32> = app.iter().flat_map(|a| &a.parts).map(|p| p.key).collect();
            list.refresh(&b.guard(), appetite);
            let mine = |o: &&apps::Orphan| match removed {
                Removing::Program(r) => o.of.as_ref() == Some(&r.entry),
                Removing::Managed(_) => o.parts.iter().any(|p| keys.contains(&p.key)),
            };
            (folder, list.orphans.iter().filter(mine).flat_map(|o| o.parts.clone()).collect())
        };
        // The scan still counts the folder of the program.
        if let Some(dir) = folder.filter(|d| d.is_absolute() && std::fs::symlink_metadata(d).is_err()) {
            let mut slot = b.tree_to_change();
            if let Some((t, id)) = slot.as_mut().and_then(|t| t.find(&dir).filter(|&i| i != ROOT).map(|i| (t, i))) {
                t.remove(id);
                drop(slot);
                b.remember();
            }
        }
        Ok(left)
    })
    .await
}

/// The list of apps in Windows Settings, for Store apps and for programs whose
/// uninstaller cannot be started from here.
#[tauri::command]
pub async fn open_app_settings(app: App<'_>) -> Res<()> {
    work(&app, |_| {
        #[cfg(windows)]
        std::process::Command::new("explorer.exe").arg("ms-settings:appsfeatures").spawn().map_err(err)?;
        Ok(())
    })
    .await
}

/// Installed apps without sizes. Returns quickly.
#[tauri::command]
pub async fn glance_apps(app: App<'_>) -> Res<Vec<apps::Glance>> {
    work(&app, |_| Ok(apps::glance())).await
}

/// The path is only used to return an icon, and only for an installed app. On Windows it
/// is the `id` of the program.
#[tauri::command]
pub async fn app_icon(app: App<'_>, path: PathBuf) -> Res<tauri::ipc::Response> {
    work(&app, move |_| {
        #[cfg(target_os = "macos")]
        if apps::glance().iter().any(|a| a.path == path) {
            return apps::face(&path).and_then(|f| crate::icon::png(&f, 160.0)).map(tauri::ipc::Response::new).ok_or("no_picture".into());
        }
        #[cfg(windows)]
        {
            let managed = || {
                let m = stores::installed().into_iter().find(|m| path.to_str() == Some(m.key().as_str()))?;
                programs::file_icon(&m.program?)
            };
            if let Some(png) = path.to_str().and_then(programs::icon).or_else(managed) {
                return Ok(tauri::ipc::Response::new(png));
            }
        }
        let _ = path;
        Err("no_picture".into())
    })
    .await
}

#[tauri::command]
pub async fn plan_apps(app: App<'_>, keys: Vec<u32>) -> Res<Plan> {
    work(&app, move |b| {
        b.list_known()?;
        b.refresh_guard();
        let list = b.apps.lock().unwrap().clone().ok_or("stale_plan")?;
        let parts = list.pick(&keys);
        let tree = b.tree.read().unwrap();
        let mut plan = diet::plan_loose(tree.as_ref(), &b.guard(), &parts);
        cloud::Places::now().mark(&mut plan);
        sensitive::Places::now().mark(&mut plan, tree.as_ref());
        *b.plan.lock().unwrap() = Some(plan.clone());
        Ok(plan)
    })
    .await
}

#[tauri::command]
pub async fn reveal_part(app: App<'_>, key: u32) -> Res<()> {
    work(&app, move |b| {
        let path = b.apps.lock().unwrap().as_ref().and_then(|l| l.parts().find(|p| p.key == key).map(|p| p.path.clone()));
        show_in_folder(path.filter(|p| std::fs::symlink_metadata(p).is_ok()).ok_or("gone")?)
    })
    .await
}

/// Adds an item to the "hands off" list. `skip` also excludes it from scans.
#[tauri::command]
pub async fn keep(app: App<'_>, id: NodeId, skip: bool, scan: u64) -> Res<Vec<Keep>> {
    work(&app, move |b| {
        let path = b.with_tree(|t| {
            if t.scanned_at != scan {
                return Err("stale_plan".into());
            }
            let n = t.get(id).filter(|_| id != ROOT).ok_or("no_node")?;
            Ok((t.path(id).to_string_lossy().into_owned(), n.is_dir()))
        })?;
        change_keep(b, |list| {
            list.retain(|k| k.path != path.0);
            list.push(Keep { skip: skip && path.1, path: path.0 });
        })
    })
    .await
}
/// Only removes a list entry, so accepting a path from the window is safe.
#[tauri::command]
pub async fn unkeep(app: App<'_>, path: String) -> Res<Vec<Keep>> {
    work(&app, move |b| change_keep(b, |list| list.retain(|k| k.path != path))).await
}
/// Records that the user has seen the list was lost and has restored what matters.
#[tauri::command]
pub async fn accept_keep(app: App<'_>) -> Res<()> {
    work(&app, |b| {
        let mut s = b.store.lock().unwrap();
        s.data.keep_lost = false;
        s.save()
    })
    .await
}
fn change_keep(b: &Belly, f: impl FnOnce(&mut Vec<Keep>)) -> Res<Vec<Keep>> {
    let mut s = b.store.lock().unwrap();
    f(&mut s.data.keep);
    *b.guard.lock().unwrap() = guard_for(&s.data.keep);
    // Discard plans made under the old list.
    *b.plan.lock().unwrap() = None;
    s.save()?;
    Ok(s.data.keep.clone())
}

fn path_of(b: &Belly, id: NodeId) -> Res<PathBuf> {
    let path = b.with_tree(|t| {
        t.get(id).ok_or("no_node")?;
        Ok(t.path(id))
    })?;
    if std::fs::symlink_metadata(&path).is_err() {
        return Err("gone".into());
    }
    Ok(path)
}

/// Shows a file in Quick Look.
#[tauri::command]
pub async fn preview(handle: AppHandle, app: App<'_>, id: NodeId) -> Res<()> {
    work(&app, move |b| {
        let path = path_of(b, id)?;
        #[cfg(target_os = "macos")]
        {
            let h = handle.clone();
            handle.run_on_main_thread(move || crate::preview::toggle(&h, &path)).map_err(|e| e.to_string())
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = (handle, path);
            Err("unknown: no preview here".into())
        }
    })
    .await
}

/// Thumbnail of an image, as BMP.
#[tauri::command]
pub async fn thumb(app: App<'_>, id: NodeId) -> Res<tauri::ipc::Response> {
    work(&app, move |b| {
        let path = path_of(b, id)?;
        similar::thumb(&path, 320).map(tauri::ipc::Response::new).ok_or("no_picture".into())
    })
    .await
}

#[tauri::command]
pub async fn local_snapshots(app: App<'_>) -> Res<usize> {
    work(&app, |_| Ok(rules::local_snapshots())).await
}

#[tauri::command]
pub async fn health(app: App<'_>) -> Res<belly_core::health::Health> {
    work(&app, |_| Ok(belly_core::health::read())).await
}

#[tauri::command]
pub async fn open_backup_settings(app: App<'_>) -> Res<()> {
    work(&app, |_| {
        #[cfg(target_os = "macos")]
        std::process::Command::new("/usr/bin/open").arg("x-apple.systempreferences:com.apple.Time-Machine-Settings.extension").spawn().map_err(err)?;
        #[cfg(windows)]
        std::process::Command::new("explorer.exe").arg("ms-settings:backup").spawn().map_err(err)?;
        Ok(())
    })
    .await
}

/// The page to open, if the window was asked for one. Each request is handed out once.
#[tauri::command]
pub async fn take_visit(app: App<'_>) -> Res<Option<Visit>> {
    Ok(app.visit.lock().unwrap().take())
}

#[derive(Serialize)]
pub struct Glimpse {
    settings: Settings,
    os: &'static str,
    disk: Option<Disk>,
    /// Other connected disks.
    others: Vec<Disk>,
    /// Time and size of the last scan.
    scanned: Option<u64>,
    size: u64,
    /// Growth since the scan before, and what grew most.
    more: u64,
    grown: Vec<(String, u64)>,
    /// A scan, search or cleanup is running.
    busy: bool,
    /// Bytes that can be removed safely, if that is worth mentioning.
    spare: Option<u64>,
}

/// Growth in bytes that is worth a line in the small window.
const NOTABLE: u64 = 100_000_000;

/// Contents of the small window at the menu bar icon.
#[tauri::command]
pub async fn glance(app: App<'_>) -> Res<Glimpse> {
    work(&app, |b| {
        let mut others = disks::list();
        let disk = (!others.is_empty()).then(|| others.remove(0));
        // Leaves out mounted disk images of installers.
        others.retain(|d| d.total >= 10_000_000_000);
        others.truncate(2);
        let spare = disk.as_ref().and_then(|d| b.removable(&d.mount)).filter(|&s| s >= watch::WORTH);
        let (more, mut grown) = b.growth();
        grown.retain(|g| g.1 >= NOTABLE);
        grown.truncate(3);
        let (scanned, size) = b.places.lock().unwrap().latest().map_or((None, 0), |p| (Some(p.id), p.size));
        Ok(Glimpse { settings: b.store.lock().unwrap().data.settings.clone(), os: std::env::consts::OS, disk, others, scanned, size, more, grown, busy: !b.idle(), spare })
    })
    .await
}

/// Adapts the small window to its contents once they are drawn, and shows it if `open` is
/// set. `height` is in logical pixels.
#[tauri::command]
pub async fn glance_fit(handle: AppHandle, height: f64, open: bool) -> Res<()> {
    let h = handle.clone();
    handle.run_on_main_thread(move || drop(glance::fit(&h, height, open))).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn glance_close(handle: AppHandle) -> Res<()> {
    glance::hide(&handle);
    Ok(())
}

/// Scans the last place again without opening the main window. If that is open, it does the
/// scan, because it would otherwise lose what it shows.
#[tauri::command]
pub async fn glance_scan(handle: AppHandle, app: App<'_>, on_tick: Channel<u64>) -> Res<()> {
    if !watch::hidden(&handle) {
        return glance_go(handle, Visit::Again).await;
    }
    work_arc(&app, move |b| {
        let root = {
            let places = b.places.lock().unwrap();
            let place = places.latest().ok_or("no_scan")?;
            place.online(&disks::list()).then(|| place.root.clone()).ok_or("no_disk")?
        };
        if b.run_scan(root, false, |p| drop(on_tick.send(p.bytes.load(Relaxed))))?.is_some() {
            // The windows must discard all data from the old scan.
            let _ = handle.emit("rescanned", ());
        }
        Ok(())
    })
    .await
}

/// Continues in the main window.
#[tauri::command]
pub async fn glance_go(handle: AppHandle, page: Visit) -> Res<()> {
    let h = handle.clone();
    handle.run_on_main_thread(move || watch::visit(&h, page)).map_err(|e| e.to_string())
}

/// Sets the localized strings for the menu bar and notifications.
#[tauri::command]
pub async fn set_texts(handle: AppHandle, app: App<'_>, texts: Texts) -> Res<()> {
    texts.publish();
    *app.texts.lock().unwrap() = texts;
    watch::refresh_soon(&handle)
}

#[tauri::command]
pub async fn set_watch(handle: AppHandle, app: App<'_>, on: bool) -> Res<()> {
    watch::start_with_computer(&handle, on)?;
    if on {
        notices::ask();
    }
    {
        let mut s = app.store.lock().unwrap();
        s.data.settings.watch = on;
        s.save()?;
    }
    watch::refresh_soon(&handle)
}

#[tauri::command]
pub async fn reveal(app: App<'_>, id: NodeId) -> Res<()> {
    work(&app, move |b| show_in_folder(path_of(b, id)?)).await
}
fn show_in_folder(path: PathBuf) -> Res<()> {
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("/usr/bin/open").arg("-R").arg(path).spawn();
    #[cfg(windows)]
    let r = {
        use std::os::windows::process::CommandExt;
        // Explorer has its own quoting rules. `"` cannot appear in a Windows path.
        std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", path.display())).spawn()
    };
    #[cfg(not(any(windows, target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(path.parent().unwrap_or(&path)).spawn();
    r.map(drop).map_err(err)
}

#[tauri::command]
pub async fn toilet_size(app: App<'_>) -> Res<Option<u64>> {
    work(&app, |_| Ok(trash::trash_size())).await
}

/// Whether the trash holds anything that was not put there by this app. True if that
/// cannot be told.
#[tauri::command]
pub async fn toilet_mixed(app: App<'_>) -> Res<bool> {
    work(&app, |b| {
        let ours = b.undo.lock().unwrap().iter().flat_map(|u| &u.items).filter(|m| undo::in_trash(m)).count() as u64;
        Ok(trash::trash_count() != Some(ours))
    })
    .await
}

#[tauri::command]
pub async fn toilet_open(app: App<'_>) -> Res<()> {
    work(&app, |_| {
        #[cfg(windows)]
        let r = std::process::Command::new("explorer.exe").arg("shell:RecycleBinFolder").spawn();
        #[cfg(not(windows))]
        let r = std::process::Command::new("/usr/bin/open").arg(guard::home().ok_or("no_home")?.join(".Trash")).spawn();
        r.map(drop).map_err(err)
    })
    .await
}

#[tauri::command]
pub async fn toilet_flush(app: App<'_>) -> Res<()> {
    work(&app, |b| {
        // Something moved to the trash or put back meanwhile could be erased with the rest.
        let _flushing = Busy::start(&b.flushing)?;
        let _busy = Busy::start(&b.cleaning)?;
        trash::flush().map_err(err)?;
        let mut all = b.undo.lock().unwrap();
        // The trash of a disk that is not connected was not emptied.
        all.iter_mut().for_each(|u| u.items.retain(|m| undo::place(m) == undo::Place::Away));
        b.save_undo(&mut all);
        Ok(())
    })
    .await
}

#[derive(Serialize)]
pub struct Weigh {
    points: Vec<Point>,
    changes: Vec<Grown>,
    root: Option<String>,
    recent: Option<Recent>,
}
/// Growth over about a week.
#[derive(Serialize)]
pub struct Recent {
    /// Unix seconds of the scan compared with.
    since: u64,
    more: u64,
    /// Only what grew, largest first.
    grown: Vec<Grown>,
}
#[derive(Serialize)]
pub struct Point {
    ts: u64,
    size: u64,
    files: u64,
    /// Used bytes on the whole disk; 0 if unknown.
    used: u64,
}

#[derive(Serialize)]
pub struct Grown {
    #[serde(flatten)]
    change: Change,
    /// Short name, such as the app the folder belongs to.
    name: String,
    /// Node in the current scan, if it is there.
    id: Option<NodeId>,
}

/// History of the last scanned folder, with changes since the scan before it.
#[tauri::command]
pub async fn weight_history(app: App<'_>) -> Res<Weigh> {
    work(&app, |b| {
        let all = history::load(&b.history_file());
        // The history of the place on screen, or of the last scan if none is open.
        let shown = b.tree.read().unwrap().as_ref().and_then(|t| {
            let root = t.root_path.to_string_lossy();
            let disk = disk_of(t).map(|d| d.id()).unwrap_or_default();
            all.iter().rev().find(|s| s.root == root && s.skipped == t.skipped && (s.disk == disk || s.disk.is_empty()))
        });
        let Some(last) = shown.or(all.last()) else {
            return Ok(Weigh { points: vec![], changes: vec![], root: None, recent: None });
        };
        let same: Vec<&Snapshot> = all.iter().filter(|s| s.comparable(last)).collect();
        let changes = match same.as_slice() {
            [.., a, z] => history::diff(a, z),
            _ => vec![],
        };
        let recent = history::week_before(&same).map(|old| Recent {
            since: old.ts,
            more: last.total.saturating_sub(old.total),
            grown: b.named(history::diff(old, last).into_iter().filter(|c| c.after > c.before).collect(), &last.root),
        });
        Ok(Weigh {
            recent,
            points: same.iter().map(|s| Point { ts: s.ts, size: s.total, files: s.files, used: s.disk_used }).collect(),
            changes: b.named(changes, &last.root),
            root: Some(last.root.clone()),
        })
    })
    .await
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Html,
    Csv,
    Json,
}

#[tauri::command]
pub async fn save_report(handle: AppHandle, app: App<'_>, format: Format, private: bool, style: Style) -> Res<bool> {
    work(&app, move |b| {
        let (ext, body) = b.with_tree(|t| {
            let r = Report::build(t, disk_of(t), 100, private);
            Ok(match format {
                Format::Html => ("html", r.html(&style)),
                // Excel reads UTF-8 only with a byte order mark.
                Format::Csv => ("csv", format!("\u{feff}{}", r.csv(&style))),
                Format::Json => ("json", r.json()),
            })
        })?;
        let Some(file) = handle.dialog().file().set_file_name(format!("disk-report.{ext}")).add_filter(ext, &[ext]).blocking_save_file() else {
            return Ok(false);
        };
        std::fs::write(file.into_path().map_err(|_| "not_folder")?, body).map_err(err)?;
        Ok(true)
    })
    .await
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Privacy {
    /// macOS hides many folders until the user grants Full Disk Access.
    Disk,
    /// Emptying the trash needs permission to control Finder.
    Finder,
}

#[tauri::command]
pub async fn open_privacy_settings(app: App<'_>, page: Privacy) -> Res<()> {
    work(&app, move |_| {
        let page = match page {
            Privacy::Disk => "Privacy_AllFiles",
            Privacy::Finder => "Privacy_Automation",
        };
        #[cfg(not(target_os = "macos"))]
        let _ = page;
        #[cfg(target_os = "macos")]
        std::process::Command::new("/usr/bin/open")
            .arg(format!("x-apple.systempreferences:com.apple.preference.security?{page}"))
            .spawn()
            .map_err(err)?;
        Ok(())
    })
    .await
}

#[cfg(test)]
mod rest_tests {
    use super::*;

    #[test]
    fn a_released_scan_comes_back_with_the_same_ids() {
        let (data, d) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        for name in ["a", "b", "c"] {
            std::fs::write(d.path().join(name), vec![1; 9000]).unwrap();
        }
        let b = Arc::new(Belly::new(data.path().into()));
        b.run_scan(d.path().into(), false, |_| {}).unwrap().unwrap();
        let before = b.scanned().unwrap();
        // A removal that has not been saved yet must survive.
        let gone = {
            let mut slot = b.tree.write().unwrap();
            let t = slot.as_mut().unwrap();
            let id = t.child_named(belly_core::tree::ROOT, "b").unwrap();
            t.remove(id);
            id
        };
        b.unsaved.store(true, Relaxed);

        b.set_open(true);
        b.rest();
        assert!(b.scanned().is_some(), "kept while the window is open");

        b.set_open(false);
        b.rest();
        assert!(b.is_resting() && b.scanned().is_none());
        b.set_open(true);
        assert!(!b.is_resting());
        assert_eq!(b.scanned().unwrap(), before);
        assert!(b.tree.read().unwrap().as_ref().unwrap().is_gone(gone));

        // Without its file the scan has to stay in memory.
        b.set_open(false);
        std::fs::remove_dir_all(data.path().join("scans")).unwrap();
        b.rest();
        assert!(b.scanned().is_some());
    }

    #[test]
    fn a_selection_counts_nothing_twice_and_drops_what_is_gone() {
        let (data, d) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        for name in ["dir/a", "b", "c"] {
            let file = d.path().join(name);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, vec![1; 9000]).unwrap();
        }
        let b = Arc::new(Belly::new(data.path().into()));
        let scan = b.run_scan(d.path().into(), false, |_| {}).unwrap().unwrap();
        let (dir, a, other, gone) = {
            let mut slot = b.tree.write().unwrap();
            let t = slot.as_mut().unwrap();
            let at = |t: &Tree, from, name| t.child_named(from, name).unwrap();
            let dir = at(t, ROOT, "dir");
            let ids = (dir, at(t, dir, "a"), at(t, ROOT, "b"), at(t, ROOT, "c"));
            t.remove(ids.3);
            ids
        };
        let basket = b.basket(vec![a, dir, other, gone], scan).unwrap();
        let mut shown: Vec<_> = basket.items.iter().map(|i| i.id).collect();
        shown.sort_unstable();
        let mut want = vec![dir, other];
        want.sort_unstable();
        assert_eq!((shown, basket.gone), (want, vec![gone]));
        assert_eq!(basket.size, basket.items.iter().map(|i| i.size).sum::<u64>());
        assert!(b.basket(vec![a], scan + 1).is_err());
    }

    #[test]
    fn an_update_waits_for_running_work_and_is_noted_once() {
        let data = tempfile::tempdir().unwrap();
        let b = Belly::new(data.path().into());
        let waited = AtomicBool::new(false);
        let moving = Busy::start(&b.cleaning).unwrap();
        std::thread::scope(|s| {
            let update = s.spawn(|| b.pause_for_update(|| waited.store(true, Relaxed), || Ok(Busy::start(&b.cleaning).is_err())));
            while !waited.load(Relaxed) {
                std::thread::yield_now();
            }
            assert!(!update.is_finished());
            drop(moving);
            assert_eq!(update.join().unwrap(), Ok(true), "nothing else can start meanwhile");
        });
        assert!(b.idle());

        for (version, updated, still_new) in [(env!("CARGO_PKG_VERSION"), true, None), ("999.0.0", false, Some("999.0.0"))] {
            b.expect_version(version).unwrap();
            let next = Belly::new(data.path().into());
            assert!(next.after_update());
            assert_eq!((next.updated.load(Relaxed), next.update.lock().unwrap().as_deref()), (updated, still_new));
            assert!(!Belly::new(data.path().into()).after_update());
        }
    }

    fn belly(files: &[&str]) -> (tempfile::TempDir, tempfile::TempDir, Arc<Belly>, u64) {
        let (data, d) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        for name in files {
            std::fs::write(d.path().join(name), vec![1; 9000]).unwrap();
        }
        let b = Arc::new(Belly::new(data.path().into()));
        let scan = b.run_scan(d.path().into(), false, |_| {}).unwrap().unwrap();
        (data, d, b, scan)
    }

    #[test]
    fn the_window_opens_while_the_scan_is_in_use() {
        let (_data, _d, b, _) = belly(&["a"]);
        let search = b.tree.read().unwrap();
        let (tell, told) = std::sync::mpsc::channel();
        let other = b.clone();
        std::thread::spawn(move || {
            other.set_open(true);
            let _ = tell.send(other.recall() && other.scanned().is_some());
        });
        assert_eq!(told.recv_timeout(Duration::from_secs(10)), Ok(true));
        drop(search);
    }

    #[test]
    fn a_cleanup_does_not_wait_for_a_search() {
        let (_data, _d, b, _) = belly(&["a", "b"]);
        let ids = b.with_tree(|t| Ok(t.children(ROOT).collect::<Vec<_>>())).unwrap();
        let group = || CloneGroup { size: 9000, files: ids.clone(), waste: 9000 };
        let quiet = || Channel::new(|_| Ok(()));
        assert_eq!(hunt(&b, &b.clones, quiet(), |_, _, _, _| vec![group()]).unwrap().0.len(), 1);

        let (tell, told) = std::sync::mpsc::channel();
        let other = b.clone();
        let search = std::thread::spawn(move || {
            hunt(&other, &other.clones, quiet(), |_, _, _, p| {
                let _ = tell.send(());
                let end = std::time::Instant::now() + Duration::from_secs(20);
                while !p.cancel.load(Relaxed) && std::time::Instant::now() < end {
                    std::thread::sleep(Duration::from_millis(5));
                }
                assert!(p.cancel.load(Relaxed), "the search was not cancelled");
                vec![]
            })
            .map(drop)
        });
        told.recv().unwrap();
        drop(b.tree_to_change());
        assert_eq!(search.join().unwrap(), Err("hunt_stopped".into()));
        // One file of each group that is still shown has to stay.
        assert_eq!(b.clones.lock().unwrap().len(), 1);
    }

    #[test]
    fn a_cleanup_that_was_cut_off_can_be_undone() {
        let (data, d, b, scan) = belly(&["a", "b", "c"]);
        // `remember` writes the scan on another thread.
        b.save_scan();
        let ids = b.with_tree(|t| Ok(["a", "b"].map(|n| t.child_named(ROOT, n).unwrap()))).unwrap();
        let bin = data.path().join("bin");
        std::fs::create_dir(&bin).unwrap();
        let mut journal = Journal::start(&b.journal_file(), scan).unwrap();
        for (id, name) in ids.into_iter().zip(["a", "b"]) {
            let (from, to) = (std::fs::canonicalize(d.path()).unwrap().join(name), bin.join(name));
            let stamp = guard::Stamp::of(&from).unwrap();
            std::fs::rename(&from, &to).unwrap();
            journal.add(&undo::Moved { from, to, stamp, size: 9000, files: 1, id: Some(id), copy: None, volume: None });
        }
        journal.0.write_all(b"{\"from\":\"/x").unwrap();
        drop((journal, b));

        for _ in 0..2 {
            let next = Belly::new(data.path().into());
            let all = next.undo.lock().unwrap();
            assert_eq!(all.iter().map(|b| b.items.len()).collect::<Vec<_>>(), [2]);
            assert!(!next.journal_file().exists());
            let t = next.places.lock().unwrap().load(scan).unwrap();
            assert!(ids.iter().all(|&i| t.is_gone(i)) && !t.is_gone(t.child_named(ROOT, "c").unwrap()));
        }
    }

    #[test]
    fn quitting_waits_only_for_work_of_this_app() {
        let (_data, _d, b, _) = belly(&["a"]);
        assert!(!b.working());
        let flushing = Busy::start(&b.flushing).unwrap();
        let busy = Busy::start(&b.cleaning).unwrap();
        assert!(!b.working() && !b.idle() && b.removable("/").is_none());
        drop(flushing);
        assert!(b.working());
        drop(busy);
        assert!(!b.working());
    }
}
