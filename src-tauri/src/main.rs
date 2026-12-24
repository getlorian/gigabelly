#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
#[cfg(target_os = "macos")]
mod icon;
#[cfg(target_os = "macos")]
mod preview;
mod places;
mod store;
mod update;
mod watch;

use std::sync::Arc;
use tauri::{DragDropEvent, Emitter, Manager, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

#[cfg(target_os = "macos")]
#[global_allocator]
static ALLOCATOR: belly_core::pages::Pages = belly_core::pages::Pages;

/// Argument passed when the app is launched at login.
const HIDDEN: &str = "--hidden";

fn main() {
    belly_core::scan::dont_download_cloud_files();
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            watch::show(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN])))
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            let belly = Arc::new(commands::Belly::new(dir));
            let watching = belly.store.lock().unwrap().data.settings.watch;
            app.manage(belly);
            watch::refresh(app.handle())?;
            watch::start(app.handle());
            // Start hidden only with a menu bar icon; otherwise the app would be unreachable.
            if watching && std::env::args().any(|a| a == HIDDEN) {
                watch::hide(app.handle());
            } else {
                watch::show(app.handle());
            }
            Ok(())
        })
        .on_window_event(|w, e| {
            let b = w.state::<Arc<commands::Belly>>();
            match e {
                WindowEvent::CloseRequested { api, .. } if b.store.lock().unwrap().data.settings.watch => {
                    api.prevent_close();
                    watch::hide(w.app_handle());
                }
                // The window is told about hover and drop, then requests the scan itself.
                // The path is not sent to it.
                WindowEvent::DragDrop(DragDropEvent::Enter { paths, .. }) => {
                    let _ = w.emit("hover", paths.len() == 1 && paths[0].is_dir());
                }
                WindowEvent::DragDrop(DragDropEvent::Leave) => drop(w.emit("hover", false)),
                WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) => {
                    let _ = w.emit("hover", false);
                    if let [p] = paths.as_slice() {
                        *b.dropped.lock().unwrap() = Some(p.clone());
                        let _ = w.emit("dropped", ());
                    }
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap,
            commands::list_disks,
            commands::save_settings,
            commands::unlock,
            commands::tally,
            commands::scan,
            commands::cancel,
            commands::overview,
            commands::search,
            commands::node_info,
            commands::folder,
            commands::big_boys,
            commands::fossils,
            commands::suggestions,
            commands::find_clones,
            commands::make_plan,
            commands::execute_plan,
            commands::reveal,
            commands::toilet_size,
            commands::toilet_mixed,
            commands::toilet_open,
            commands::toilet_flush,
            commands::weight_history,
            commands::save_report,
            commands::open_privacy_settings,
            commands::recall,
            commands::places,
            commands::open_place,
            commands::access,
            commands::set_pieces,
            commands::check_update,
            commands::open_releases,
            commands::find_looks,
            commands::undo_list,
            commands::undo_batch,
            commands::erase_ours,
            commands::make_room,
            commands::move_targets,
            commands::plan_move,
            commands::execute_move,
            commands::moved_list,
            commands::reveal_moved,
            commands::list_apps,
            commands::plan_apps,
            commands::uninstall_app,
            commands::uninstall_state,
            commands::uninstall_rest,
            commands::open_app_settings,
            commands::reveal_part,
            commands::keep,
            commands::unkeep,
            commands::accept_keep,
            commands::preview,
            commands::thumb,
            commands::app_icon,
            commands::glance_apps,
            commands::local_snapshots,
            commands::set_texts,
            commands::set_watch,
        ])
        .build(tauri::generate_context!())
        .expect("GigaBelly could not start")
        .run(|_app, _event| {
            // Dock icon click, or reopening the app from Finder.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                watch::show(_app);
            }
        });
}
