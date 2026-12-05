mod accounts;
mod commands;
mod config;
mod elyby;
mod error;
mod fabric;
mod install;
mod launch;
mod microsoft;
mod mods;
mod paths;
mod skins;
mod versions;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(commands::AppState::load())
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::set_config,
            commands::add_offline,
            commands::elyby_login,
            commands::microsoft_login,
            commands::select_account,
            commands::remove_account,
            commands::account_skin,
            commands::lookup_skin,
            commands::skin_from_file,
            commands::upload_skin,
            commands::list_versions,
            commands::launch_game,
            commands::perf_pack_info,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Frine Launcher");
}
