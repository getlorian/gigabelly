//! Background features: menu bar icon, periodic disk checks and automatic scans
//! while the window is hidden, all off by default, and the daily update check.

use crate::commands::Belly;
use crate::store::Every;
use crate::update;
use belly_core::{disks, now_secs, power, report::human};
use serde::Deserialize;
use std::sync::Arc;
use std::time::Duration;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_notification::NotificationExt;

const TRAY: &str = "belly";
const ROUND: Duration = Duration::from_secs(600);
/// Minimum growth in bytes that triggers a notification.
const FEAST: u64 = 10_000_000_000;

/// `{p}` is a percentage and `{a}` a size.
#[derive(Clone, Deserialize)]
pub struct Texts {
    open: String,
    quit: String,
    free: String,
    percent: String,
    full_title: String,
    full_body: String,
    /// For disks other than the main one. `{n}` is the name.
    full_other: String,
    full_other_body: String,
    grew_title: String,
    grew_body: String,
    /// Added to `grew_body`. `{n}` is what grew most.
    grew_most: String,
    /// For sudden growth when automatic scans are off.
    jump_body: String,
    /// `{v}` is the version number.
    update_title: String,
    update_body: String,
}
impl Default for Texts {
    fn default() -> Self {
        let s = String::from;
        Texts {
            open: s("Open GigaBelly"),
            quit: s("Quit"),
            free: s("{a} free"),
            percent: s("{p}%"),
            full_title: s("Your disk is {p}% full"),
            full_body: s("{a} is still free."),
            full_other: s("{n} is {p}% full"),
            full_other_body: s("{a} is still free."),
            grew_title: s("Belly has grown"),
            grew_body: s("{a} more than at the previous scan."),
            grew_most: s("Mostly {n}: {a}."),
            jump_body: s("{a} more since yesterday. A scan shows where it went."),
            update_title: s("GigaBelly {v} is out"),
            update_body: s("Open the app to get it."),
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

/// Updates the menu bar to match the settings and language.
pub fn refresh(app: &AppHandle) -> tauri::Result<()> {
    let b = app.state::<Arc<Belly>>();
    let on = b.store.lock().unwrap().data.settings.watch;
    let t = b.texts.lock().unwrap().clone();
    if !on {
        app.remove_tray_by_id(TRAY);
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
                .icon(tauri::include_image!("icons/tray.png"))
                .menu(&menu)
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
/// image, would soon break.
fn settled() -> bool {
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
    let other = app.clone();
    let belly = app.state::<Arc<Belly>>().inner().clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(60));
        belly.rest();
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
fn notify(app: &AppHandle, title: String, body: String) {
    let _ = app.notification().builder().title(title).body(body).show();
}

/// Returns (notify, alerted). Notifies once when the threshold is crossed, and
/// again only after usage has dropped.
fn crossed(percent: u64, line: u8, alerted: bool) -> (bool, bool) {
    if line == 0 {
        return (false, false);
    }
    let line = u64::from(line);
    if percent >= line {
        (!alerted, true)
    } else {
        // 2-point hysteresis prevents repeated notifications near the threshold.
        (false, alerted && percent + 2 > line)
    }
}

/// `speak` is false during startup, before the UI has sent the language strings.
fn look_at_disk(app: &AppHandle, speak: bool) {
    let b = app.state::<Arc<Belly>>();
    let all = disks::list();
    let Some((main, others)) = all.split_first() else { return };
    let percent = |d: &disks::Disk| (u128::from(d.used) * 100 / u128::from(d.total.max(1))) as u64;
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
        let before = (s.data.alerted, s.data.alerted_disks.clone());
        let (now, alerted) = crossed(percent(main), line, s.data.alerted);
        s.data.alerted = alerted;
        if now {
            tell.push((main, t.full_title.clone()));
        }
        for d in known {
            let id = d.id();
            let (now, alerted) = crossed(percent(d), line, s.data.alerted_disks.contains(&id));
            s.data.alerted_disks.retain(|x| *x != id);
            if alerted {
                s.data.alerted_disks.push(id);
            }
            if now {
                tell.push((d, t.full_other.replace("{n}", if d.name.is_empty() { &d.mount } else { &d.name })));
            }
        }
        if before != (s.data.alerted, s.data.alerted_disks.clone()) {
            let _ = s.save();
        }
    }
    for (d, title) in tell {
        let body = if d.mount == main.mount { &t.full_body } else { &t.full_other_body };
        notify(app, fill(&title, percent(d), d.free), fill(body, percent(d), d.free));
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
        notify(app, t.grew_title, fill(&t.jump_body, 0, more));
    } else if !scan_latest(app, |root, _| belongs(root, &d.mount)) {
        // Busy or on battery. Try again in the next round.
        return;
    }
    usage.0.clear();
}
/// Whether `root` is on the disk mounted at `mount`, and not on one mounted below it.
fn belongs(root: &std::path::Path, mount: &str) -> bool {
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
        notify(app, t.update_title.replace("{v}", &version), t.update_body);
    }
}

fn hidden(app: &AppHandle) -> bool {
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
        if let Some((name, size)) = most {
            body = format!("{body} {}", fill(&t.grew_most, 0, size).replace("{n}", &name));
        }
        notify(app, fill(&t.grew_title, 0, more), body);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rings_once() {
        assert_eq!(crossed(89, 90, false), (false, false));
        assert_eq!(crossed(90, 90, false), (true, true));
        assert_eq!(crossed(91, 90, true), (false, true));
        assert_eq!(crossed(89, 90, true), (false, true));
        assert_eq!(crossed(88, 90, true), (false, false));
        assert_eq!(crossed(99, 0, true), (false, false));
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
