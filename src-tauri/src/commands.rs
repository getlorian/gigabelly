//! Commands exposed to the window. Files are referred to by node id, part key or
//! plan token. Only `unkeep` and `app_icon` take a path, and neither removes files.

use crate::store::{Keep, Saved, Settings, Store};
use crate::watch::{self, Texts};
use belly_core::{
    apps::{self, Apps, Orphan},
    cache, cloud,
    diet::{self, Outcome, Plan},
    disks::{self, Disk},
    dupes::{self, CloneGroup, DupeProgress},
    guard::{self, Guard},
    history::{self, Change, Snapshot},
    kind::Kind,
    now_secs,
    report::Report,
    rules::{self, Finding},
    similar,
    tree::{Filter, F_DENIED, F_DIR, ROOT},
    trash, trouble, undo, Appetite, NodeId, Progress, ScanOptions, Tree,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;
use tauri::{ipc::Channel, AppHandle, State};
use tauri_plugin_dialog::DialogExt;

type Res<T> = Result<T, String>;
type App<'a> = State<'a, Arc<Belly>>;

/// Seconds. Folders from an older scan are measured again before removal.
const FRESH: u64 = 600;

pub struct Belly {
    dir: PathBuf,
    guard: Mutex<Arc<Guard>>,
    pub store: Mutex<Store>,
    tree: RwLock<Option<Tree>>,
    clones: Mutex<Vec<CloneGroup>>,
    looks: Mutex<Vec<CloneGroup>>,
    apps: Mutex<Option<Apps>>,
    plan: Mutex<Option<Plan>>,
    /// Cleanups that can be undone, oldest first.
    undo: Mutex<Vec<undo::Batch>>,
    /// Running scan, and whether it was started automatically.
    scanning: Mutex<Option<(Arc<Progress>, bool)>>,
    hunting: Mutex<Option<Arc<DupeProgress>>>,
    cleaning: AtomicBool,
    /// Serializes writes of the saved scan.
    saving: Mutex<()>,
    /// Folder last dropped on the window, held here so the window does not send paths.
    pub dropped: Mutex<Option<PathBuf>>,
    pub texts: Mutex<Texts>,
}

fn guard_for(keep: &[Keep]) -> Arc<Guard> {
    Arc::new(Guard::new().keep(keep.iter().map(|k| PathBuf::from(&k.path))))
}

impl Belly {
    pub fn new(dir: PathBuf) -> Self {
        let store = Store::open(dir.join("state.json"));
        Belly {
            guard: Mutex::new(guard_for(&store.data.keep)),
            store: Mutex::new(store),
            undo: Mutex::new(std::fs::read(dir.join("undo.json")).map(|b| undo::read(&b)).unwrap_or_default()),
            dir,
            tree: RwLock::default(),
            clones: Mutex::default(),
            looks: Mutex::default(),
            apps: Mutex::default(),
            cleaning: AtomicBool::new(false),
            saving: Mutex::default(),
            dropped: Mutex::default(),
            texts: Mutex::default(),
            plan: Mutex::default(),
            scanning: Mutex::default(),
            hunting: Mutex::default(),
        }
    }
    fn history_file(&self) -> PathBuf {
        self.dir.join("history.json")
    }
    fn guard(&self) -> Arc<Guard> {
        self.guard.lock().unwrap().clone()
    }
    fn skips(&self) -> Vec<PathBuf> {
        self.store.lock().unwrap().data.keep.iter().filter(|k| k.skip).map(|k| PathBuf::from(&k.path)).collect()
    }
    pub fn scanned(&self) -> Option<(PathBuf, u64)> {
        self.tree.read().unwrap().as_ref().map(|t| (t.root_path.clone(), t.scanned_at))
    }
    /// Returns true if no scan, search or cleanup is running.
    pub fn idle(&self) -> bool {
        self.scanning.lock().unwrap().is_none() && self.hunting.lock().unwrap().is_none() && !self.cleaning.load(Relaxed)
    }

    /// Loads the last scan. Never replaces a scan made in the meantime.
    pub fn recall(&self) -> bool {
        if self.tree.read().unwrap().is_some() {
            return true;
        }
        // If the disk is unplugged, keep the file; the disk may return.
        let Some(t) = cache::load(&self.dir.join("scan.bin")).filter(|t| t.root_path.is_dir()) else { return false };
        self.tree.write().unwrap().get_or_insert(t);
        true
    }
    /// Saves the current scan on a background thread.
    fn remember(self: &Arc<Self>) {
        let b = self.clone();
        std::thread::spawn(move || {
            let _one = b.saving.lock().unwrap();
            let Some(Ok(data)) = b.tree.read().unwrap().as_ref().map(cache::encode) else { return };
            let _ = history::write_atomic(&b.dir.join("scan.bin"), &data);
        });
    }
    fn save_undo(&self, all: &mut Vec<undo::Batch>) {
        let file = self.dir.join("undo.json");
        all.retain(|b| !b.items.is_empty());
        match serde_json::to_vec(all) {
            Ok(json) if !all.is_empty() => drop(history::write_atomic(&file, &json)),
            _ => drop(std::fs::remove_file(&file)),
        }
    }
    /// Blocks removal while the contents of the "hands off" list are unknown.
    fn list_known(&self) -> Res<()> {
        if self.store.lock().unwrap().data.keep_lost { Err("keep_lost".into()) } else { Ok(()) }
    }

    /// Scans and installs the result. Returns the scan number, or `None` if cancelled.
    pub fn run_scan(self: &Arc<Self>, root: PathBuf, auto: bool, mut on_tick: impl FnMut(&Progress)) -> Res<Option<u64>> {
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
        let opts = ScanOptions { root, appetite, skip: self.skips() };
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
            Ok(Ok(tree)) => Ok(Some(self.install(tree))),
        };
        *self.scanning.lock().unwrap() = None;
        done
    }

    fn install(self: &Arc<Self>, mut tree: Tree) -> u64 {
        let used = disk_of(&tree).map_or(0, |d| d.used);
        let _ = history::append(&self.history_file(), Snapshot::take(&tree, now_secs(), used));
        // Old node ids are now invalid, so cancel any search that uses them.
        if let Some(h) = &*self.hunting.lock().unwrap() {
            h.cancel.store(true, Relaxed);
        }
        let mut slot = self.tree.write().unwrap();
        self.clones.lock().unwrap().clear();
        self.looks.lock().unwrap().clear();
        *self.plan.lock().unwrap() = None;
        // The window sends this number back to show which scan its ids come from.
        if let Some(old) = &*slot {
            tree.scanned_at = tree.scanned_at.max(old.scanned_at + 1);
        }
        let at = tree.scanned_at;
        *slot = Some(tree);
        drop(slot);
        self.remember();
        at
    }
    /// Bytes gained since the previous comparable scan.
    pub fn growth(&self) -> u64 {
        let all = history::load(&self.history_file());
        let Some((last, before)) = all.split_last() else { return 0 };
        before.iter().rev().find(|s| s.comparable(last)).map_or(0, |s| last.total.saturating_sub(s.total))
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
        Ok(Boot { rescued, saved, disks: disks::list(), os: std::env::consts::OS, version: env!("CARGO_PKG_VERSION"), now: now_secs() })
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
    if id.len() > 32 || !id.bytes().all(|c| c.is_ascii_lowercase() || c == b'_') {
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

#[tauri::command]
pub fn cancel(app: App<'_>) {
    if let Some((p, false)) = &*app.scanning.lock().unwrap() {
        p.cancel.store(true, Relaxed);
    }
    if let Some(p) = &*app.hunting.lock().unwrap() {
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
                disk,
                kinds,
                suspects: suspects(t).into_iter().map(|i| item(b, t, i)).collect(),
            })
        })
    })
    .await
}

/// Returns up to six large folders or files, descending into folders whose size is
/// concentrated deeper, so the list names what actually takes the space.
fn suspects(t: &Tree) -> Vec<NodeId> {
    let mut list = t.children_by_size(ROOT);
    list.truncate(40);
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
        list.extend(t.children_by_size(id).into_iter().take(20));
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
            // An mtime of 0 means unknown. Protected files are excluded.
            let ids = t.biggest(200, |i, n| {
                n.mtime > 86_400 && n.mtime < limit && n.size > 1_000_000 && guard.check_location(&t.path(i)).is_ok()
            });
            Ok(ids.into_iter().map(|i| item(b, t, i)).collect())
        })
    })
    .await
}

#[derive(Serialize)]
pub struct Suggestion {
    #[serde(flatten)]
    finding: Finding,
    details: Vec<Item>,
}

#[tauri::command]
pub async fn suggestions(app: App<'_>) -> Res<Vec<Suggestion>> {
    work(&app, |b| {
        b.with_tree(|t| {
            Ok(rules::suggest(t, &b.guard(), guard::home().as_deref(), t.scanned_at)
                .into_iter()
                .map(|f| Suggestion { details: f.items.iter().take(300).map(|&i| item(b, t, i)).collect(), finding: f })
                .collect())
        })
    })
    .await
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
    work(&app, move |b| hunt(b, &b.clones, on_tick, |t, g, n, p| dupes::find(t, g, min, n, p))).await
}

/// Similar photos. Files under 50 KB are skipped as likely icons.
#[tauri::command]
pub async fn find_looks(app: App<'_>, on_tick: Channel<HuntTick>) -> Res<Vec<Army>> {
    work(&app, move |b| hunt(b, &b.looks, on_tick, |t, g, n, p| similar::find(t, g, 50_000, n, p))).await
}

fn hunt(
    b: &Belly, slot: &Mutex<Vec<CloneGroup>>, on_tick: Channel<HuntTick>,
    find: impl Fn(&Tree, &Guard, usize, &DupeProgress) -> Vec<CloneGroup> + Sync,
) -> Res<Vec<Army>> {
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
                groups.truncate(300);
                let view = groups
                    .iter()
                    .map(|g| Army { size: g.size, waste: g.waste, files: g.files.iter().map(|&i| item(b, t, i)).collect() })
                    .collect();
                *slot.lock().unwrap() = groups;
                Ok(view)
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
            let skip = b.skips();
            let look = |p: &std::path::Path| {
                let o = ScanOptions { root: p.into(), appetite: Appetite::Normal, skip: skip.clone() };
                belly_core::scan(&o, &Progress::default()).ok().map(|t| (t.node(ROOT).size, t.node(ROOT).files, t.node(ROOT).mtime))
            };
            let old = now_secs().saturating_sub(t.scanned_at) > FRESH;
            let mut plan = diet::plan(t, &b.guard(), &ids, groups.as_ref().map(|g| g.as_slice()), old.then_some(&look));
            cloud::Places::now().mark(&mut plan);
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
        // A plan runs once, and only if its token matches the one the user saw.
        let plan = b.plan.lock().unwrap().take_if(|p| p.token == token).ok_or("stale_plan")?;
        let mut slot = b.tree.write().unwrap();
        b.cleaning.store(true, Relaxed);
        let scan = slot.as_ref().map_or(0, |t| t.scanned_at);
        let mut out = diet::execute(slot.as_mut(), &b.guard(), &plan, trash::move_to_trash, |n, bytes| {
            let _ = on_tick.send((n, bytes));
        });
        drop(slot);
        b.cleaning.store(false, Relaxed);
        let trail = std::mem::take(&mut out.trail);
        let undo = (!trail.is_empty()).then(|| {
            let mut all = b.undo.lock().unwrap();
            let ts = undo::push(&mut all, undo::Batch { ts: now_secs(), scan, items: trail });
            b.save_undo(&mut all);
            ts
        });
        if !out.moved.is_empty() {
            b.remember();
        }
        let mut s = b.store.lock().unwrap();
        s.data.cleaned += out.bytes;
        let _ = s.save();
        Ok(Done { out, undo })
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
        // Lock order as in `execute_plan`: the tree first.
        let mut slot = b.tree.write().unwrap();
        let mut all = b.undo.lock().unwrap();
        let at = all.iter().position(|u| u.ts == ts).ok_or("undo_lost")?;
        let (batch, newer) = all[at..].split_first_mut().ok_or("undo_lost")?;
        let done = undo::restore(batch, newer);
        // Ids from another scan would restore the wrong nodes.
        if let Some(t) = slot.as_mut().filter(|t| t.scanned_at == batch.scan) {
            done.ids.iter().for_each(|&i| t.restore(i));
        }
        drop(slot);
        b.save_undo(&mut all);
        drop(all);
        if done.count > 0 {
            b.remember();
            let mut s = b.store.lock().unwrap();
            s.data.cleaned = s.data.cleaned.saturating_sub(done.bytes);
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
        let old = b.apps.lock().unwrap().clone().filter(|_| !fresh);
        let list = match old {
            Some(mut l) => {
                let there = |p: &apps::Part| std::fs::symlink_metadata(&p.path).is_ok();
                l.orphans.iter_mut().for_each(|o| o.parts.retain(there));
                l.apps.retain_mut(|a| {
                    a.parts.retain(there);
                    if a.parts.first().is_some_and(|p| p.what == apps::What::App) {
                        return true;
                    }
                    // The app was removed but some of its data was deliberately kept.
                    l.orphans.push(Orphan { id: a.name.clone(), parts: std::mem::take(&mut a.parts) });
                    false
                });
                l.orphans.retain(|o| !o.parts.is_empty());
                l
            }
            None => {
                let appetite = b.store.lock().unwrap().data.settings.appetite;
                apps::list(&b.guard(), appetite, &|done, total| {
                    let _ = on_tick.send(HuntTick { stage: 0, done, total });
                })
            }
        };
        *b.apps.lock().unwrap() = Some(list.clone());
        Ok(list)
    })
    .await
}

/// Installed apps without sizes. Returns quickly.
#[tauri::command]
pub async fn glance_apps(app: App<'_>) -> Res<Vec<apps::Glance>> {
    work(&app, |_| Ok(apps::glance())).await
}

/// The path is only used to return an icon, and only for an installed app.
#[tauri::command]
pub async fn app_icon(app: App<'_>, path: PathBuf) -> Res<tauri::ipc::Response> {
    work(&app, move |_| {
        #[cfg(target_os = "macos")]
        if apps::glance().iter().any(|a| a.path == path) {
            return crate::icon::png(&path, 160.0).map(tauri::ipc::Response::new).ok_or("no_picture".into());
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
        let list = b.apps.lock().unwrap().clone().ok_or("stale_plan")?;
        let parts: Vec<_> = list
            .parts()
            .filter(|p| keys.contains(&p.key))
            .map(|p| diet::Loose { path: p.path.clone(), size: p.size, files: p.files, stamp: p.stamp.clone(), app: p.app.clone() })
            .collect();
        let tree = b.tree.read().unwrap();
        let mut plan = diet::plan_loose(tree.as_ref(), &b.guard(), &parts);
        cloud::Places::now().mark(&mut plan);
        *b.plan.lock().unwrap() = Some(plan.clone());
        Ok(plan)
    })
    .await
}

#[tauri::command]
pub async fn reveal_part(app: App<'_>, key: u32) -> Res<()> {
    work(&app, move |b| {
        let path = b.apps.lock().unwrap().as_ref().and_then(|l| l.parts().find(|p| p.key == key).map(|p| p.path.clone()));
        show_in_folder(path.ok_or("gone")?)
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

/// Sets the localized strings for the menu bar and notifications.
#[tauri::command]
pub async fn set_texts(handle: AppHandle, app: App<'_>, texts: Texts) -> Res<()> {
    *app.texts.lock().unwrap() = texts;
    watch::refresh_soon(&handle)
}

#[tauri::command]
pub async fn set_watch(handle: AppHandle, app: App<'_>, on: bool) -> Res<()> {
    watch::start_with_computer(&handle, on)?;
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
        trash::flush().map_err(err)?;
        let mut all = b.undo.lock().unwrap();
        all.clear();
        b.save_undo(&mut all);
        Ok(())
    })
    .await
}

#[derive(Serialize)]
pub struct Weigh {
    points: Vec<Point>,
    changes: Vec<Change>,
    root: Option<String>,
}
#[derive(Serialize)]
pub struct Point {
    ts: u64,
    size: u64,
    files: u64,
}

/// History of the last scanned folder, with changes since the scan before it.
#[tauri::command]
pub async fn weight_history(app: App<'_>) -> Res<Weigh> {
    work(&app, |b| {
        let all = history::load(&b.history_file());
        let Some(last) = all.last() else {
            return Ok(Weigh { points: vec![], changes: vec![], root: None });
        };
        let same: Vec<&Snapshot> = all.iter().filter(|s| s.comparable(last)).collect();
        let changes = match same.as_slice() {
            [.., a, z] => history::diff(a, z),
            _ => vec![],
        };
        Ok(Weigh {
            points: same.iter().map(|s| Point { ts: s.ts, size: s.total, files: s.files }).collect(),
            changes,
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
pub async fn save_report(handle: AppHandle, app: App<'_>, format: Format, private: bool) -> Res<bool> {
    work(&app, move |b| {
        let (ext, body) = b.with_tree(|t| {
            let r = Report::build(t, disk_of(t), 100, private);
            Ok(match format {
                Format::Html => ("html", r.html()),
                Format::Csv => ("csv", r.csv()),
                Format::Json => ("json", r.json()),
            })
        })?;
        let Some(file) = handle.dialog().file().set_file_name(format!("chonk-report.{ext}")).add_filter(ext, &[ext]).blocking_save_file() else {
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
