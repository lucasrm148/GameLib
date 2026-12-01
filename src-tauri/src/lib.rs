mod commands;
mod error;
mod state;

use std::sync::Arc;

use gaming_adapters::extensions::FsExtensionRepository;
use gaming_adapters::steam::metadata_client::SteamStoreMetadataClient;
use gaming_adapters::steam::scanner::LocalSteamScanner;
use gaming_adapters::NativeOsAdapter;
use gaming_infra::database::connection::Database;
use gaming_infra::repositories::settings::sqlite_settings_repository::SqliteSettingsRepository;
use gaming_infra::repositories::sqlite_game_repository::SqliteGameRepository;
use tauri::Manager;

use crate::commands::appearance::export_guide::export_customization_guide;
use crate::commands::appearance::get_state::get_appearance_state;
use crate::commands::appearance::import_ext::{import_layout, import_theme};
use crate::commands::appearance::open_folder::open_extensions_folder;
use crate::commands::appearance::save_custom::{save_custom_layout, save_custom_theme};
use crate::commands::appearance::set_active::set_active_appearance;
use crate::commands::games::create_game::create_local_game;
use crate::commands::games::delete_game::delete_game;
use crate::commands::games::get_game_details::get_game_details;
use crate::commands::games::list_games::list_games;
use crate::commands::games::update_game::update_game;
use crate::commands::installations::open_install_folder::open_install_folder;
use crate::commands::installations::verify_installation::verify_installation;
use crate::commands::launcher::launch_game::launch_game;
use crate::commands::steam::custom_paths::{
    add_custom_steam_path, list_custom_steam_paths, remove_custom_steam_path,
};
use crate::commands::steam::scan_library::scan_library;
use crate::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("Failed to resolve app data directory: {e}"))?;
            let db_path = data_dir.join("gaming_organization.db");
            let covers_dir = data_dir.join("covers");
            let extensions_dir = data_dir.join("extensions");

            let db = tauri::async_runtime::block_on(Database::connect_file(&db_path))
                .map_err(|e| format!("Database initialization failed: {e}"))?;

            let repo = Arc::new(SqliteGameRepository::new(db.pool().clone()));
            let settings_repo = Arc::new(SqliteSettingsRepository::new(db.pool().clone()));
            let os_adapter = Arc::new(NativeOsAdapter::default());
            let steam_scanner = Arc::new(LocalSteamScanner);
            let steam_metadata = Arc::new(SteamStoreMetadataClient::new(covers_dir));
            let extension_repo = Arc::new(FsExtensionRepository::new(extensions_dir));

            app.manage(AppState::new(
                repo,
                os_adapter,
                steam_scanner,
                steam_metadata,
                extension_repo,
                settings_repo,
            ));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_games,
            get_game_details,
            create_local_game,
            update_game,
            delete_game,
            verify_installation,
            open_install_folder,
            launch_game,
            scan_library,
            list_custom_steam_paths,
            add_custom_steam_path,
            remove_custom_steam_path,
            get_appearance_state,
            set_active_appearance,
            save_custom_theme,
            save_custom_layout,
            import_theme,
            import_layout,
            open_extensions_folder,
            export_customization_guide
        ])
        .run(tauri::generate_context!())
        .expect("error while running Gaming Organization");
}
