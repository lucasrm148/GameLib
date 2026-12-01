use std::sync::Arc;

use gaming_core::models::access::AccessScope;
use gaming_core::ports::appearance_port::{ExtensionRepository, SettingsRepository};
use gaming_core::ports::game_repository::GameRepository;
use gaming_core::ports::os_adapter::OsAdapter;
use gaming_core::ports::steam_port::{SteamLibraryScanner, SteamMetadataProvider};

pub struct AppState {
    pub game_repo: Arc<dyn GameRepository>,
    pub os_adapter: Arc<dyn OsAdapter>,
    pub steam_scanner: Arc<dyn SteamLibraryScanner>,
    pub steam_metadata: Arc<dyn SteamMetadataProvider>,
    pub extension_repo: Arc<dyn ExtensionRepository>,
    pub settings_repo: Arc<dyn SettingsRepository>,
}

impl AppState {
    pub fn new(
        game_repo: Arc<dyn GameRepository>,
        os_adapter: Arc<dyn OsAdapter>,
        steam_scanner: Arc<dyn SteamLibraryScanner>,
        steam_metadata: Arc<dyn SteamMetadataProvider>,
        extension_repo: Arc<dyn ExtensionRepository>,
        settings_repo: Arc<dyn SettingsRepository>,
    ) -> Self {
        Self {
            game_repo,
            os_adapter,
            steam_scanner,
            steam_metadata,
            extension_repo,
            settings_repo,
        }
    }

    /// In P0/early P1, the Protected Library unlock workflow is not active yet; all calls default to PublicOnly.
    pub fn current_scope(&self) -> AccessScope {
        AccessScope::PublicOnly
    }
}
