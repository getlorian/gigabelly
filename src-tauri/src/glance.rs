//! The small window at the menu bar or tray icon. It is created on the first click and
//! released again when it has not been used for a while.

use crate::commands::Belly;
use crate::store::Theme;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::window::{Effect, EffectState, EffectsBuilder};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, Rect, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const LABEL: &str = "glance";
const WIDTH: f64 = 340.0;
/// Corner radius on macOS. Windows rounds the window itself.
const RADIUS: f64 = 26.0;
/// Distance to the icon and to the edges of the screen, in logical pixels.
const GAP: f64 = 8.0;
const RELEASE: Duration = Duration::from_secs(300);
/// The click that takes the focus away is also reported by the icon, right after it.
const SAME_CLICK: Duration = Duration::from_millis(300);

#[derive(Default)]
pub struct State {
    icon: Mutex<Option<Rect>>,
    hidden: Mutex<Option<Instant>>,
}

fn window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(LABEL)
}

/// The icon was clicked.
pub fn toggle(app: &AppHandle, icon: Rect) {
    let b = app.state::<Arc<Belly>>();
    let just_now = b.glance.hidden.lock().unwrap().is_some_and(|t| t.elapsed() < SAME_CLICK);
    *b.glance.icon.lock().unwrap() = Some(icon);
    match window(app) {
        Some(w) if w.is_visible().unwrap_or(false) => hide(app),
        _ if just_now => {}
        // The page loads its data, then calls `fit`, which shows the window.
        Some(_) => drop(app.emit_to(LABEL, "glance", ())),
        // On Windows, creating a web view inside an event handler blocks the event loop it
        // waits for. On macOS it has to happen on the main thread.
        None if cfg!(windows) => {
            let app = app.clone();
            std::thread::spawn(move || create(&app));
        }
        None => drop(create(app)),
    }
}

fn create(app: &AppHandle) -> tauri::Result<()> {
    let w = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("glance.html".into()))
        .title("GigaBelly")
        .inner_size(WIDTH, 300.0)
        .visible(false)
        .resizable(false)
        .minimizable(false)
        .maximizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .accept_first_mouse(true)
        .disable_drag_drop_handler()
        .decorations(false)
        .shadow(true)
        .transparent(true)
        // The first effect the system supports is used: glass from macOS 26, the material of
        // popovers before that, and acrylic on Windows.
        .effects(EffectsBuilder::new().effects([Effect::LiquidGlassRegular, Effect::Popover, Effect::Acrylic]).state(EffectState::Active).radius(RADIUS).build());
    #[cfg(target_os = "macos")]
    let w = w.visible_on_all_workspaces(true);
    w.build().map(drop)
}

/// Call on the main thread.
#[cfg(target_os = "macos")]
fn native(w: &WebviewWindow) -> Option<&objc2_app_kit::NSWindow> {
    // SAFETY: a valid NSWindow that lives as long as `w`.
    w.ns_window().ok().map(|p| unsafe { &*p.cast() })
}

/// Makes the glass light or dark according to the settings.
fn paint(app: &AppHandle, w: &WebviewWindow) {
    let theme = app.state::<Arc<Belly>>().store.lock().unwrap().data.settings.theme;
    // `set_theme` would change all windows on macOS.
    #[cfg(target_os = "macos")]
    if let Some(w) = native(w) {
        use objc2_app_kit::{NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua};
        // SAFETY: constants of the system.
        let name = unsafe {
            match theme {
                Theme::System => None,
                Theme::Light => Some(NSAppearanceNameAqua),
                Theme::Dark => Some(NSAppearanceNameDarkAqua),
            }
        };
        w.setAppearance(name.and_then(NSAppearance::appearanceNamed).as_deref());
    }
    #[cfg(not(target_os = "macos"))]
    let _ = w.set_theme(match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    });
}

/// Places the window at the icon with the height its contents need. `open` also shows it.
pub fn fit(app: &AppHandle, height: f64, open: bool) -> tauri::Result<()> {
    let Some(w) = window(app) else { return Ok(()) };
    let Some(icon) = *app.state::<Arc<Belly>>().glance.icon.lock().unwrap() else { return Ok(()) };
    let (at, size) = (icon.position.to_physical::<f64>(1.0), icon.size.to_physical::<f64>(1.0));
    let middle = (at.x + size.width / 2.0, at.y + size.height / 2.0);
    let Some(screen) = app.monitor_from_point(middle.0, middle.1)?.or(app.primary_monitor()?) else { return Ok(()) };
    let scale = screen.scale_factor();
    let area = screen.work_area();
    let area = (f64::from(area.position.x), f64::from(area.position.y), f64::from(area.size.width), f64::from(area.size.height));
    let height = height.clamp(120.0, 640.0);
    let (x, y) = place(middle, (WIDTH * scale, height * scale), area, GAP * scale);
    paint(app, &w);
    w.set_size(LogicalSize::new(WIDTH, height))?;
    w.set_position(PhysicalPosition::new(x, y))?;
    if open && !w.is_visible()? {
        w.show()?;
        w.set_focus()?;
    }
    #[cfg(target_os = "macos")]
    if let Some(w) = native(&w) {
        // Glass draws a shadow of its own up to the edges of the window. Clipping it to the
        // round corners also makes the shadow of the window follow them.
        if let Some(view) = w.contentView() {
            use objc2::{msg_send, runtime::AnyObject};
            view.setWantsLayer(true);
            // SAFETY: a view with `wantsLayer` has a CALayer, which has these properties.
            unsafe {
                let layer: *mut AnyObject = msg_send![&*view, layer];
                let _: () = msg_send![layer, setCornerRadius: RADIUS];
                let _: () = msg_send![layer, setCornerCurve: objc2_foundation::ns_string!("continuous")];
                let _: () = msg_send![layer, setMasksToBounds: true];
            }
        }
        w.invalidateShadow();
    }
    Ok(())
}

/// Top left corner of a window next to the icon, inside `area` (x, y, width, height), which
/// excludes the menu bar and the taskbar.
fn place(icon: (f64, f64), size: (f64, f64), area: (f64, f64, f64, f64), gap: f64) -> (f64, f64) {
    let last = area.0 + area.2 - size.0 - gap;
    let x = (icon.0 - size.0 / 2.0).min(last).max(area.0 + gap);
    let above = icon.1 < area.1 + area.3 / 2.0;
    let y = if above { area.1 + gap } else { area.1 + area.3 - size.1 - gap };
    (x, y)
}

pub fn hide(app: &AppHandle) {
    if let Some(w) = window(app).filter(|w| w.is_visible().unwrap_or(false)) {
        let _ = w.hide();
        *app.state::<Arc<Belly>>().glance.hidden.lock().unwrap() = Some(Instant::now());
    }
}

/// Frees the memory of the web view.
pub fn release(app: &AppHandle, now: bool) {
    let Some(w) = window(app) else { return };
    let unused = app.state::<Arc<Belly>>().glance.hidden.lock().unwrap().is_some_and(|t| t.elapsed() > RELEASE);
    // It shows the progress of a scan when it is opened again.
    let idle = app.state::<Arc<Belly>>().idle();
    if now || unused && idle && !w.is_visible().unwrap_or(true) {
        let _ = w.destroy();
    }
}

#[cfg(test)]
mod tests {
    use super::place;
    #[test]
    fn stays_next_to_the_icon() {
        let size = (320.0, 300.0);
        // Menu bar at the top, icon in the middle and at the right edge.
        assert_eq!(place((800.0, 12.0), size, (0.0, 25.0, 1440.0, 875.0), 8.0), (640.0, 33.0));
        assert_eq!(place((1430.0, 12.0), size, (0.0, 25.0, 1440.0, 875.0), 8.0), (1112.0, 33.0));
        // Taskbar at the bottom.
        assert_eq!(place((1800.0, 1060.0), size, (0.0, 0.0, 1920.0, 1040.0), 8.0), (1592.0, 732.0));
        // A screen to the left of the main one.
        assert_eq!(place((-1900.0, 1060.0), size, (-1920.0, 0.0, 1920.0, 1040.0), 8.0), (-1912.0, 732.0));
    }
}
