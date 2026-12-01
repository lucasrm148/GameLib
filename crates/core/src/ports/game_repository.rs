use async_trait::async_trait;

use crate::error::CoreResult;
use crate::models::access::AccessScope;
use crate::models::filters::GameListFilter;
use crate::models::game::Game;
use crate::models::game_details::GameDetails;
use crate::models::game_source::GameSource;
use crate::models::game_summary::GameSummary;
use crate::models::installation::{Installation, InstallationStatus};
use crate::models::play_session::PlaySession;
use crate::models::steam::{CustomLibraryPath, SteamEnrichedMetadata};

/// Persistence boundary implemented by `gaming_infra`.
/// Every read/write operation touching protectable entities requires an explicit `AccessScope`.
#[async_trait]
pub trait GameRepository: Send + Sync {
    async fn create_local_game(
        &self,
        game: &Game,
        source: &GameSource,
        installation: &Installation,
    ) -> CoreResult<()>;

    async fn upsert_steam_game(
        &self,
        game: &Game,
        source: &GameSource,
        installation: &Installation,
    ) -> CoreResult<bool>;

    async fn mark_missing_steam_installations_on_disk(
        &self,
        disk_id: &str,
        active_app_ids: &[String],
        updated_at: &str,
    ) -> CoreResult<usize>;

    async fn enrich_game_metadata(
        &self,
        game_id: &str,
        metadata: &SteamEnrichedMetadata,
        updated_at: &str,
    ) -> CoreResult<()>;

    async fn list_steam_games_needing_enrichment(
        &self,
        scope: AccessScope,
    ) -> CoreResult<Vec<(String, String)>>;

    async fn list_custom_library_paths(
        &self,
        platform_slug: &str,
    ) -> CoreResult<Vec<CustomLibraryPath>>;

    async fn add_custom_library_path(&self, entry: &CustomLibraryPath) -> CoreResult<()>;

    async fn remove_custom_library_path(&self, id: &str) -> CoreResult<bool>;

    async fn list_games(
        &self,
        scope: AccessScope,
        filter: &GameListFilter,
    ) -> CoreResult<Vec<GameSummary>>;

    async fn get_game_details(
        &self,
        game_id: &str,
        scope: AccessScope,
    ) -> CoreResult<Option<GameDetails>>;

    async fn get_installation(
        &self,
        installation_id: &str,
        scope: AccessScope,
    ) -> CoreResult<Option<Installation>>;

    async fn update_game(
        &self,
        game: &Game,
        installation: Option<&Installation>,
        scope: AccessScope,
    ) -> CoreResult<bool>;

    async fn delete_game(&self, game_id: &str, scope: AccessScope) -> CoreResult<bool>;

    async fn update_installation_status(
        &self,
        installation_id: &str,
        status: InstallationStatus,
        verified_at: &str,
        scope: AccessScope,
    ) -> CoreResult<Option<Installation>>;

    async fn record_play_session(&self, session: &PlaySession) -> CoreResult<()>;
}
