//! Quitting while files are being moved. The app asks first, and then ends after the
//! current item, so that everything it moved is on the undo list.

use crate::commands::Belly;
use crate::log;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

static ASKING: AtomicBool = AtomicBool::new(false);
const STEP: Duration = Duration::from_millis(100);

pub fn ask(app: &AppHandle) {
    if ASKING.swap(true, Relaxed) {
        return;
    }
    let t = app.state::<Arc<Belly>>().texts.lock().unwrap().clone();
    let handle = app.clone();
    let mut question = app
        .dialog()
        .message(t.leave_body)
        .title(t.leave_title)
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom(t.leave_yes, t.leave_no));
    // Without a window, macOS shows the question in a process of its own, where it can get
    // lost behind others.
    if let Some(w) = app.get_webview_window("main").filter(|w| w.is_visible().unwrap_or(false)) {
        let _ = w.unminimize();
        let _ = w.set_focus();
        question = question.parent(&w);
    }
    question.show(move |yes| {
        if !yes {
            ASKING.store(false, Relaxed);
            return;
        }
        if let Some(w) = handle.get_webview_window("main") {
            let _ = w.hide();
        }
        std::thread::spawn(move || {
            let b = handle.state::<Arc<Belly>>();
            b.stop_work();
            while b.working() {
                std::thread::sleep(STEP);
            }
            b.save_scan();
            handle.exit(0);
        });
    });
}

/// The app is ending and cannot be kept open, for example because the user logs out.
/// Waits a moment for the current item.
pub fn last_call(app: &AppHandle) {
    let b = app.state::<Arc<Belly>>();
    let end = Instant::now() + Duration::from_secs(20);
    if b.working() {
        b.stop_work();
        while b.working() && Instant::now() < end {
            std::thread::sleep(STEP);
        }
    }
    log::line("end");
}

/// The default menu, except for "Quit": the one of the system ends the app without asking.
#[cfg(target_os = "macos")]
pub fn menu(app: &AppHandle) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{Menu, MenuItem};
    let menu = Menu::default(app)?;
    if let Some(first) = menu.items()?.first().and_then(|m| m.as_submenu()) {
        if let Some(quit) = first.items()?.last() {
            first.remove(quit)?;
        }
        first.append(&MenuItem::with_id(app, "leave", "Quit GigaBelly", true, Some("Cmd+Q"))?)?;
    }
    Ok(menu)
}
#[cfg(target_os = "macos")]
pub fn on_menu(app: &AppHandle, e: tauri::menu::MenuEvent) {
    if e.id().as_ref() == "leave" {
        app.exit(0);
    }
}
