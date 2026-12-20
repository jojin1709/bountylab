//! BountyLab desktop app entry point.

use std::sync::atomic::Ordering;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(commands::ExitState::default())
        .setup(|app| {
            // Resolve the labs folder once, in Rust. The WebView never
            // chooses it.
            let dir = commands::resolve_labs_dir(app.handle());
            let state = app.state::<commands::ExitState>();
            if let Ok(mut slot) = state.labs_dir.lock() {
                *slot = dir;
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the window always quits the app. When the user asked
            // for it, running labs are stopped first (never left behind).
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<commands::ExitState>();
                let stop = state.stop_labs.load(Ordering::SeqCst);
                let dir = state
                    .labs_dir
                    .lock()
                    .map(|dir| dir.clone())
                    .unwrap_or_default();
                if stop && !dir.is_empty() && !state.stopping.swap(true, Ordering::SeqCst) {
                    api.prevent_close();
                    let app = window.app_handle().clone();
                    tauri::async_runtime::spawn(async move {
                        let _ = commands::stop_every_lab(&dir).await;
                        app.exit(0);
                    });
                } else {
                    window.app_handle().exit(0);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::labs_dir,
            commands::list_labs,
            commands::lab_detail,
            commands::engine_status,
            commands::lab_state,
            commands::start_lab,
            commands::stop_lab,
            commands::reset_lab,
            commands::lab_logs,
            commands::reveal_hint,
            commands::submit_flag,
            commands::lab_solution,
            commands::report_template,
            commands::hosts_status,
            commands::hosts_add,
            commands::hosts_remove,
            commands::update_labs,
            commands::system_status,
            commands::write_wslconfig,
            commands::install_docker,
            commands::check_app_update,
            commands::start_docker_engine,
            commands::set_exit_behavior,
            commands::stop_all_labs,
            commands::privacy_policy,
            commands::terms_of_use,
        ])
        .run(tauri::generate_context!())
        .expect("error while running the BountyLab app");
}

mod commands;
