#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod glance;
#[cfg(target_os = "macos")]
mod icon;
mod leave;
mod log;
#[cfg(target_os = "macos")]
mod preview;
mod notices;
mod places;
#[cfg(target_os = "macos")]
mod services;
mod store;
mod update;
mod watch;

use belly_core::explorer;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{DragDropEvent, Emitter, Manager, RunEvent, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

#[cfg(target_os = "macos")]
#[global_allocator]
static ALLOCATOR: belly_core::pages::Pages = belly_core::pages::Pages;

/// Argument passed when the app is launched at login.
const HIDDEN: &str = "--hidden";

/// Lets the window scan this folder. The path is not sent to it.
fn scan_folder(app: &tauri::AppHandle, path: PathBuf) {
    *app.state::<Arc<commands::Belly>>().dropped.lock().unwrap() = Some(path);
    watch::visit(app, watch::Visit::Dropped);
}
fn folder_argument(args: impl Iterator<Item = String>) -> Option<PathBuf> {
    explorer::folder_argument(&args.skip(1).collect::<Vec<_>>())
}

fn main() {
    belly_core::scan::dont_download_cloud_files();
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.menu(leave::menu).on_menu_event(leave::on_menu);
    builder
        .plugin(tauri_plugin_single_instance::init(|app, args, _| match folder_argument(args.into_iter()) {
            Some(path) => scan_folder(app, path),
            None => watch::show(app),
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN])))
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            log::start(&dir);
            let belly = Arc::new(commands::Belly::new(dir));
            // An update restarts the app with the arguments of the previous start.
            let updated = belly.after_update();
            let watching = belly.store.lock().unwrap().data.settings.watch;
            app.manage(belly);
            notices::prepare(app.handle());
            if watching {
                notices::ask();
            }
            watch::refresh(app.handle())?;
            watch::start(app.handle());
            let belly = app.state::<Arc<commands::Belly>>().inner().clone();
            std::thread::spawn(move || belly.sweep_unfinished());
            #[cfg(target_os = "macos")]
            services::offer(app.handle());
            if let Some(path) = folder_argument(std::env::args()) {
                scan_folder(app.handle(), path);
                return Ok(());
            }
            // Start hidden only with a menu bar icon; otherwise the app would be unreachable.
            if watching && !updated && std::env::args().any(|a| a == HIDDEN) {
                watch::hide(app.handle());
            } else {
                watch::show(app.handle());
            }
            Ok(())
        })
        .on_window_event(|w, e| {
            if w.label() == glance::LABEL {
                if let WindowEvent::Focused(false) = e {
                    glance::hide(w.app_handle());
                }
                return;
            }
            let b = w.state::<Arc<commands::Belly>>();
            match e {
                WindowEvent::CloseRequested { api, .. } if b.store.lock().unwrap().data.settings.watch => {
                    api.prevent_close();
                    watch::hide(w.app_handle());
                }
                WindowEvent::CloseRequested { api, .. } if b.working() => {
                    api.prevent_close();
                    leave::ask(w.app_handle());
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
                        scan_folder(w.app_handle(), p.clone());
                    }
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap,
            commands::take_visit,
            commands::glance,
            commands::glance_fit,
            commands::glance_close,
            commands::glance_go,
            commands::glance_scan,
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
            commands::forgotten,
            commands::startup_list,
            commands::open_startup_settings,
            commands::save_card,
            commands::suggestions,
            commands::find_clones,
            commands::basket,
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
            commands::install_update,
            commands::open_releases,
            commands::open_issues,
            commands::versions,
            commands::note_error,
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
            commands::health,
            commands::open_backup_settings,
            commands::set_texts,
            commands::set_watch,
        ])
        .build(tauri::generate_context!())
        .expect("GigaBelly could not start")
        .run(|app, event| match event {
            // An update restarts the app when it is ready.
            RunEvent::ExitRequested { api, code, .. } if code != Some(tauri::RESTART_EXIT_CODE) && app.state::<Arc<commands::Belly>>().working() => {
                api.prevent_exit();
                leave::ask(app);
            }
            RunEvent::Exit => leave::last_call(app),
            // Dock icon click, or reopening the app from Finder.
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => watch::show(app),
            _ => {}
        });
}
