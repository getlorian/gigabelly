//! Background features: menu bar icon, periodic disk checks and automatic scans
//! while the window is hidden, all off by default, and the daily update check.

use crate::commands::Belly;
use crate::{glance, notices};
use crate::store::Every;
use crate::update;
use belly_core::{disks, health, now_secs, power, report::human, trash};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::ManagerExt;

const TRAY: &str = "belly";
const ROUND: Duration = Duration::from_secs(600);
/// Minimum growth in bytes that triggers a notification.
const FEAST: u64 = 10_000_000_000;
/// Smallest amount in bytes that is worth offering for removal.
pub const WORTH: u64 = 1_000_000_000;

/// What the window opens when it is asked for from outside.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Visit {
    Check,
    /// The cleanup list.
    Room,
    Weight,
    Health,
    Prefs,
    Apps,
    Toilet,
    /// Scans the last place again.
    Again,
    /// Scans the folder in `Belly::dropped`.
    Dropped,
}
/// macOS returns a clicked notification by its name.
#[cfg(any(test, not(windows)))]
impl Visit {
    /// The pages a notification can be about.
    const NOTICES: [(&'static str, Visit); 6] =
        [("check", Visit::Check), ("room", Visit::Room), ("weight", Visit::Weight), ("health", Visit::Health), ("prefs", Visit::Prefs), ("toilet", Visit::Toilet)];
    pub fn name(self) -> &'static str {
        Self::NOTICES.iter().find(|n| n.1 == self).map_or("check", |n| n.0)
    }
    pub fn named(name: &str) -> Option<Visit> {
        Self::NOTICES.iter().find(|n| n.0 == name).map(|n| n.1)
    }
}
/// Shows the window and lets it open a page. It may still be loading, so it fetches the
/// request itself.
pub fn visit(app: &AppHandle, page: Visit) {
    *app.state::<Arc<Belly>>().visit.lock().unwrap() = Some(page);
    glance::hide(app);
    show(app);
    let _ = app.emit_to("main", "visit", ());
}

/// `{p}` is a percentage and `{a}` a size.
#[derive(Clone, Deserialize)]
pub struct Texts {
    /// Entry in the context menu of Explorer.
    scan: String,
    open: String,
    quit: String,
    /// Asked before quitting in the middle of a cleanup or a move.
    pub leave_title: String,
    pub leave_body: String,
    pub leave_yes: String,
    pub leave_no: String,
    free: String,
    percent: String,
    full_title: String,
    full_body: String,
    /// Added to `full_body`. `{a}` is what can be removed safely.
    full_more: String,
    /// Added to `full_body`. `{a}` is the size of the trash.
    full_trash: String,
    /// For disks other than the main one. `{n}` is the name.
    full_other: String,
    full_other_body: String,
    grew_title: String,
    grew_body: String,
    /// Added to `grew_body`. `{n}` is what grew most.
    grew_most: String,
    /// For sudden growth when automatic scans are off.
    jump_body: String,
    failing_title: String,
    failing_body: String,
    backup_title: String,
    backup_body: String,
    /// `{v}` is the version number.
    update_title: String,
    update_body: String,
}
impl Texts {
    /// Applies the language outside of the app.
    pub fn publish(&self) {
        #[cfg(windows)]
        belly_core::explorer::rename(&self.scan);
        #[cfg(not(windows))]
        let _ = &self.scan;
    }
}
impl Default for Texts {
    fn default() -> Self {
        let s = String::from;
        Texts {
            scan: s("Scan with GigaBelly"),
            open: s("Open GigaBelly"),
            quit: s("Quit"),
            leave_title: s("GigaBelly is still working"),
            leave_body: s("If you quit now, it stops after the current item. The rest stays where it is."),
            leave_yes: s("Stop and quit"),
            leave_no: s("Keep going"),
            free: s("{a} free"),
            percent: s("{p}%"),
            full_title: s("Your disk is {p}% full"),
            full_body: s("{a} is still free."),
            full_more: s("About {a} can go right away."),
            full_trash: s("{a} is waiting in the trash."),
            full_other: s("{n} is {p}% full"),
            full_other_body: s("{a} is still free."),
            grew_title: s("Belly has grown"),
            grew_body: s("{a} more than at the previous scan."),
            grew_most: s("Mostly {n}: {a}."),
            jump_body: s("{a} more since yesterday. A scan shows where it went."),
            failing_title: s("Your disk may fail soon"),
            failing_body: s("Copy your important files to another disk now."),
            backup_title: s("Your last backup is old"),
            backup_body: s("It is more than 30 days old. Connect your backup disk."),
            update_title: s("GigaBelly {v} is out"),
            update_body: s("Open the app to update."),
        }
    }
}

pub fn show(app: &AppHandle) {
    app.state::<Arc<Belly>>().set_open(true);
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}
/// Hides the window and the Dock icon. The menu bar icon remains.
pub fn hide(app: &AppHandle) {
    app.state::<Arc<Belly>>().set_open(false);
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
}

#[cfg(not(windows))]
fn icon() -> tauri::image::Image<'static> {
    tauri::include_image!("icons/tray.png")
}
/// In color, readable on light and dark taskbars. Made by ui/icon.mjs.
#[cfg(windows)]
fn icon() -> tauri::image::Image<'static> {
    tauri::include_image!("icons/tray-windows.png")
}

/// Updates the menu bar to match the settings and language.
pub fn refresh(app: &AppHandle) -> tauri::Result<()> {
    let b = app.state::<Arc<Belly>>();
    let on = b.store.lock().unwrap().data.settings.watch;
    let t = b.texts.lock().unwrap().clone();
    if !on {
        app.remove_tray_by_id(TRAY);
        glance::release(app, true);
        return Ok(());
    }
    let menu = Menu::with_items(app, &[
        &MenuItem::with_id(app, "open", &t.open, true, None::<&str>)?,
        &MenuItem::with_id(app, "quit", &t.quit, true, None::<&str>)?,
    ])?;
    match app.tray_by_id(TRAY) {
        Some(tray) => tray.set_menu(Some(menu))?,
        None => {
            TrayIconBuilder::with_id(TRAY)
                // macOS colors a template like the other icons of the menu bar.
                .icon_templated(icon())
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { rect, button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        glance::toggle(tray.app_handle(), rect);
                    }
                })
                .on_menu_event(|app, e| match e.id().as_ref() {
                    "open" => show(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;
        }
    }
    look_at_disk(app, false);
    Ok(())
}
/// Runs `refresh` on the main thread, which owns the menu bar.
pub fn refresh_soon(app: &AppHandle) -> Result<(), String> {
    let a = app.clone();
    app.run_on_main_thread(move || drop(refresh(&a))).map_err(|e| e.to_string())
}

/// macOS runs an app that was never moved from its download location from a
/// temporary path (App Translocation). A login item pointing there, or into a disk
/// image, would soon break, and an update could not replace the app there.
pub fn settled() -> bool {
    std::env::current_exe().is_ok_and(|p| {
        let p = p.to_string_lossy().into_owned();
        !(cfg!(target_os = "macos") && (p.contains("/AppTranslocation/") || p.starts_with("/Volumes/")))
    })
}
pub fn start_with_computer(app: &AppHandle, on: bool) -> Result<(), String> {
    let auto = app.autolaunch();
    if !on {
        // A missing entry is as good as a removed one, so errors are ignored.
        let _ = auto.disable();
        return Ok(());
    }
    if !settled() {
        return Err("move_first".into());
    }
    // Debug builds must not be added to login items.
    if cfg!(debug_assertions) {
        return Ok(());
    }
    auto.enable().map_err(|e| format!("unknown: {e}"))
}

pub fn start(app: &AppHandle) {
    let auto = app.autolaunch();
    // If autostart was disabled in system settings, leave it off. If enabled,
    // update it to the app's current path.
    if !cfg!(debug_assertions) && settled() && auto.is_enabled().unwrap_or(false) {
        let _ = auto.enable();
    }
    let app = app.clone();
    let (other, small) = (app.clone(), app.clone());
    let belly = app.state::<Arc<Belly>>().inner().clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(60));
        belly.rest();
        glance::release(&small, false);
    });
    std::thread::spawn(move || {
        // Let the window open first.
        std::thread::sleep(Duration::from_secs(8));
        loop {
            check_for_update(&other);
            std::thread::sleep(ROUND);
        }
    });
    std::thread::spawn(move || {
        // Wait for system startup to finish.
        std::thread::sleep(Duration::from_secs(60));
        let mut usage = Usage::default();
        loop {
            if app.state::<Arc<Belly>>().store.lock().unwrap().data.settings.watch {
                look_at_disk(&app, true);
                look_at_health(&app);
                scan_if_due(&app);
                look_for_jump(&app, &mut usage);
            }
            std::thread::sleep(ROUND);
        }
    });
}

fn fill(text: &str, percent: u64, amount: u64) -> String {
    text.replace("{p}", &percent.to_string()).replace("{a}", &human(amount))
}

/// Free bytes below which a disk is about to fail its programs.
const LAST: u64 = 5_000_000_000;

/// How urgent a full disk is, from 0 to 3. The first step is the threshold of the user.
fn urgency(percent: u64, free: u64, line: u8) -> u8 {
    let line = u64::from(line);
    if line == 0 || percent < line {
        0
    } else if free < LAST {
        3
    } else if percent > line.max(94) {
        2
    } else {
        1
    }
}
/// Returns (notify, new state). Notifies once per step, and again only after usage has
/// dropped below it.
fn crossed(percent: u64, free: u64, line: u8, last: u8) -> (bool, u8) {
    let now = urgency(percent, free, line);
    if now > last {
        return (true, now);
    }
    // Some slack prevents repeated notifications near a step.
    (false, last.min(urgency(percent + 1, free / 2, line)))
}

fn percent(d: &disks::Disk) -> u64 {
    (u128::from(d.used) * 100 / u128::from(d.total.max(1))) as u64
}

/// `speak` is false during startup, before the UI has sent the language strings.
fn look_at_disk(app: &AppHandle, speak: bool) {
    let b = app.state::<Arc<Belly>>();
    let all = disks::list();
    let Some((main, others)) = all.split_first() else { return };
    let t = b.texts.lock().unwrap().clone();
    let line = b.store.lock().unwrap().data.settings.alert;
    if let Some(tray) = app.tray_by_id(TRAY) {
        // Show the percentage only above the threshold.
        let full = line > 0 && percent(main) >= u64::from(line);
        let _ = tray.set_title(full.then(|| fill(&t.percent, percent(main), 0)));
        let _ = tray.set_tooltip(Some(fill(&t.free, percent(main), main.free)));
    }
    if !speak {
        return;
    }
    // Other disks count once the user has scanned something on them. Backup disks fill
    // up by design.
    let known: Vec<_> = {
        let places = b.places.lock().unwrap();
        others.iter().filter(|d| places.knows(d)).collect()
    };
    let mut tell = vec![];
    {
        let mut s = b.store.lock().unwrap();
        let before = s.data.alerts.clone();
        for d in std::iter::once(main).chain(known) {
            let id = d.id();
            let (now, state) = crossed(percent(d), d.free, line, before.get(&id).copied().unwrap_or(0));
            if state > 0 {
                s.data.alerts.insert(id, state);
            } else {
                s.data.alerts.remove(&id);
            }
            if now {
                let other = || t.full_other.replace("{n}", if d.name.is_empty() { &d.mount } else { &d.name });
                tell.push((d, if d.mount == main.mount { t.full_title.clone() } else { other() }));
            }
        }
        if before != s.data.alerts {
            let _ = s.save();
        }
    }
    for (d, title) in tell {
        let first = d.mount == main.mount;
        let mut body = fill(if first { &t.full_body } else { &t.full_other_body }, percent(d), d.free);
        let safe = if first { b.removable(&d.mount).unwrap_or(0) } else { 0 };
        if safe >= WORTH {
            body = format!("{body} {}", fill(&t.full_more, 0, safe));
        }
        let binned = if first { trash::trash_size().unwrap_or(0) } else { 0 };
        if binned >= WORTH {
            body = format!("{body} {}", fill(&t.full_trash, 0, binned));
        }
        let page = match (safe >= WORTH, binned >= WORTH) {
            (true, _) => Visit::Room,
            (_, true) => Visit::Toilet,
            _ => Visit::Check,
        };
        notices::send(app, &fill(&title, percent(d), d.free), &body, page);
    }
}

/// Returns (notify, new state) for a problem. Notifies once, and again only after it was
/// gone. `None` means that nothing is known, which changes nothing.
fn appeared(now: Option<bool>, told: bool) -> (bool, bool) {
    let state = now.unwrap_or(told);
    (state && !told, state)
}

/// Checks once a day for a failing disk and for backups that have stopped. Having no
/// backup at all is the choice of the user and not reported.
fn look_at_health(app: &AppHandle) {
    let b = app.state::<Arc<Belly>>();
    {
        let mut s = b.store.lock().unwrap();
        if !due(Every::Day, s.data.health_checked, now_secs()) {
            return;
        }
        s.data.health_checked = now_secs();
        let _ = s.save();
    }
    let h = health::read();
    let failing = (h.drive.state != health::State::Unknown).then_some(h.drive.state == health::State::Failing);
    let old = (h.backup.on == Some(false) || h.backup.last.is_some()).then(|| h.backup.is_old(now_secs()));
    let (tell_disk, tell_backup) = {
        let mut s = b.store.lock().unwrap();
        let disk = appeared(failing, s.data.disk_failing);
        s.data.disk_failing = disk.1;
        // Notifications about the same page replace each other. The disk is more urgent, and
        // the backup waits for the next check.
        let backup = if disk.0 { (false, s.data.backup_old) } else { appeared(old, s.data.backup_old) };
        s.data.backup_old = backup.1;
        let _ = s.save();
        (disk.0, backup.0)
    };
    let t = b.texts.lock().unwrap().clone();
    if tell_disk {
        notices::send(app, &t.failing_title, &t.failing_body, Visit::Health);
    }
    if tell_backup {
        notices::send(app, &t.backup_title, &t.backup_body, Visit::Health);
    }
}

/// Used bytes of the main disk over the last day.
#[derive(Default)]
struct Usage(Vec<(u64, u64)>);
impl Usage {
    /// Returns how much more is in use than at the lowest point of the last day.
    fn add(&mut self, now: u64, used: u64) -> u64 {
        // Times in the future come from a clock that was set back.
        self.0.retain(|(t, _)| *t <= now && now - t <= 86_400);
        self.0.push((now, used));
        self.0.iter().map(|(_, u)| used.saturating_sub(*u)).max().unwrap_or(0)
    }
}

/// Looks for the cause when the disk fills up quickly, without waiting for the next
/// regular scan.
fn look_for_jump(app: &AppHandle, usage: &mut Usage) {
    let Some(d) = disks::list().into_iter().next() else { return };
    let more = usage.add(now_secs(), d.used);
    if more < FEAST || !hidden(app) {
        return;
    }
    let b = app.state::<Arc<Belly>>().inner().clone();
    let never = matches!(b.store.lock().unwrap().data.settings.every, Every::Never);
    if never {
        let t = b.texts.lock().unwrap().clone();
        notices::send(app, &t.grew_title, &fill(&t.jump_body, 0, more), Visit::Check);
    } else if !scan_latest(app, |root, _| belongs(root, &d.mount)) {
        // Busy or on battery. Try again in the next round.
        return;
    }
    usage.0.clear();
}
/// Whether `root` is on the disk mounted at `mount`, and not on one mounted below it.
pub fn belongs(root: &std::path::Path, mount: &str) -> bool {
    disks::list().iter().filter(|d| root.starts_with(&d.mount)).max_by_key(|d| d.mount.len()).is_some_and(|d| d.mount == mount)
}

fn due(every: Every, last: u64, now: u64) -> bool {
    const HOUR: u64 = 3600;
    let gap = match every {
        Every::Never => return false,
        // Slightly less than a full period, so the time does not drift later.
        Every::Day => 20 * HOUR,
        Every::Week => 6 * 24 * HOUR + 20 * HOUR,
    };
    now.saturating_sub(last) >= gap
}

/// Tells the window about a new version, or the system if the window is hidden.
fn check_for_update(app: &AppHandle) {
    let b = app.state::<Arc<Belly>>();
    {
        let mut s = b.store.lock().unwrap();
        if !s.data.settings.updates || !due(Every::Day, s.data.checked, now_secs()) {
            return;
        }
        // Set before the request, so that a failure is not retried until the next day.
        s.data.checked = now_secs();
        let _ = s.save();
    }
    // Offline is normal and not worth a message.
    let Ok(Some(version)) = update::check() else { return };
    *b.update.lock().unwrap() = Some(version.clone());
    let _ = app.emit("update", &version);
    let first = {
        let mut s = b.store.lock().unwrap();
        let first = s.data.announced != version;
        s.data.announced.clone_from(&version);
        let _ = s.save();
        first
    };
    if first && hidden(app) {
        let t = b.texts.lock().unwrap().clone();
        notices::send(app, &t.update_title.replace("{v}", &version), &t.update_body, Visit::Prefs);
    }
}

pub fn hidden(app: &AppHandle) -> bool {
    app.get_webview_window("main").is_none_or(|w| !w.is_visible().unwrap_or(true))
}

fn scan_if_due(app: &AppHandle) {
    let every = app.state::<Arc<Belly>>().store.lock().unwrap().data.settings.every;
    scan_latest(app, |_, last| due(every, last, now_secs()));
}

/// Scans the place the user scanned last, if `wanted` agrees, and reports growth.
/// Returns true if a scan was made. Looking at another saved scan does not change the
/// place.
fn scan_latest(app: &AppHandle, wanted: impl Fn(&std::path::Path, u64) -> bool) -> bool {
    let b = app.state::<Arc<Belly>>().inner().clone();
    // Only while the window is hidden.
    if !hidden(app) || !(b.is_resting() || b.recall()) {
        return false;
    }
    b.save_scan();
    let latest = b.places.lock().unwrap().latest().filter(|p| p.online(&disks::list())).map(|p| (p.root.clone(), p.id));
    let Some((root, last)) = latest else { return false };
    if !wanted(&root, last) || !b.idle() || power::on_battery() {
        return false;
    }
    let Ok(Some(_)) = b.run_scan(root, true, |_| {}) else { return false };
    // The window must discard all data from the old scan.
    let _ = app.emit("rescanned", ());
    let (more, most) = b.growth();
    if more >= FEAST {
        let t = b.texts.lock().unwrap().clone();
        let mut body = fill(&t.grew_body, 0, more);
        // Only the name of the folder or app: notifications can be seen by others.
        if let Some((name, size)) = most.into_iter().next() {
            body = format!("{body} {}", fill(&t.grew_most, 0, size).replace("{n}", &name));
        }
        notices::send(app, &fill(&t.grew_title, 0, more), &body, Visit::Weight);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rings_once() {
        const GB: u64 = 1_000_000_000;
        assert_eq!(crossed(89, 50 * GB, 90, 0), (false, 0));
        assert_eq!(crossed(90, 50 * GB, 90, 0), (true, 1));
        assert_eq!(crossed(91, 50 * GB, 90, 1), (false, 1));
        assert_eq!(crossed(89, 50 * GB, 90, 1), (false, 1));
        assert_eq!(crossed(88, 50 * GB, 90, 1), (false, 0));
        assert_eq!(crossed(99, 1, 0, 1), (false, 0));
    }
    #[test]
    fn rings_again_when_it_gets_worse() {
        const GB: u64 = 1_000_000_000;
        assert_eq!(crossed(95, 25 * GB, 90, 1), (true, 2));
        assert_eq!(crossed(94, 30 * GB, 90, 2), (false, 2));
        assert_eq!(crossed(93, 35 * GB, 90, 2), (false, 1));
        assert_eq!(crossed(99, 4 * GB, 90, 2), (true, 3));
        assert_eq!(crossed(98, 8 * GB, 90, 3), (false, 3));
        assert_eq!(crossed(97, 12 * GB, 90, 3), (false, 2));
        // A threshold of 95 is the first step, not the second.
        assert_eq!(crossed(95, 25 * GB, 95, 0), (true, 1));
        // A small disk with room left is not urgent.
        assert_eq!(crossed(50, 4 * GB, 90, 0), (false, 0));
    }
    #[test]
    fn a_problem_is_told_once() {
        assert_eq!(appeared(Some(true), false), (true, true));
        assert_eq!(appeared(Some(true), true), (false, true));
        assert_eq!(appeared(Some(false), true), (false, false));
        // A failed check must not lead to a second notification.
        assert_eq!((appeared(None, true), appeared(None, false)), ((false, true), (false, false)));
    }
    #[test]
    fn notices_name_their_page() {
        for (name, page) in Visit::NOTICES {
            assert_eq!((page.name(), Visit::named(name)), (name, Some(page)));
        }
        // These start a scan, which a notification must not do.
        assert_eq!((Visit::named("again"), Visit::named("dropped")), (None, None));
    }
    #[test]
    fn notices_a_jump() {
        let mut u = Usage::default();
        assert_eq!((u.add(1000, 50), u.add(2000, 40), u.add(3000, 70)), (0, 0, 30));
        // A day later only the recent past counts.
        assert_eq!(u.add(3000 + 86_400, 75), 5);
        assert_eq!(u.add(500, 100), 0);
    }
    #[test]
    fn waits_for_its_day() {
        assert!(!due(Every::Never, 0, u64::MAX));
        assert!(due(Every::Day, 0, 21 * 3600) && !due(Every::Day, 0, 19 * 3600));
        assert!(due(Every::Week, 0, 7 * 86_400) && !due(Every::Week, 0, 6 * 86_400));
        // A clock set back must not start a scan.
        assert!(!due(Every::Day, 100, 50));
    }
}
