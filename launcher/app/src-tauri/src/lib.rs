//! BountyLab desktop app entry point.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::default_labs_dir,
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
        ])
        .run(tauri::generate_context!())
        .expect("error while running the BountyLab app");
}

mod commands;
