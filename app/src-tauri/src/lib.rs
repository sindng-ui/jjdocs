pub mod analyzer;
pub mod cleaner;
pub mod commands;
pub mod scanner;
pub mod win;

use commands::scan::ScanState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    win::elevation::configure_webview_data_dir();

    tauri::Builder::default()
        .manage(ScanState::default())
        .invoke_handler(tauri::generate_handler![
            commands::system::get_system_status,
            commands::system::relaunch_admin,
            commands::system::list_relocate_targets,
            commands::system::apply_relocation,
            commands::system::run_dism_cleanup,
            commands::system::open_in_explorer,
            commands::system::open_virtual_memory_settings,
            commands::system::get_snapshot_diff,
            commands::scan::start_scan,
            commands::scan::cancel_scan,
            commands::clean::dry_run_clean,
            commands::clean::execute_clean,
            commands::clean::list_quarantine,
            commands::clean::restore_quarantine,
            commands::clean::purge_quarantine,
            commands::clean::get_audit_log,
        ])
        .run(tauri::generate_context!())
        .expect("error while running SafeCleanC Tauri application");
}
