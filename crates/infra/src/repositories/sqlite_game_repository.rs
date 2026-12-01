use async_trait::async_trait;
use gaming_core::error::CoreResult;
use gaming_core::models::access::AccessScope;
use gaming_core::models::filters::GameListFilter;
use gaming_core::models::game::Game;
use gaming_core::models::game_details::GameDetails;
use gaming_core::models::game_source::GameSource;
use gaming_core::models::game_summary::GameSummary;
use gaming_core::models::installation::{Installation, InstallationStatus};
use gaming_core::models::play_session::PlaySession;
use gaming_core::models::steam::{CustomLibraryPath, SteamEnrichedMetadata};
use gaming_core::ports::game_repository::GameRepository;
use sqlx::SqlitePool;

use crate::repositories::games::{create, delete, read, update};
use crate::repositories::installations::update_status;
use crate::repositories::sessions::record_session;
use crate::repositories::steam::{custom_paths, enrichment, upsert};

#[derive(Debug, Clone)]
pub struct SqliteGameRepository {
    pool: SqlitePool,
}

impl SqliteGameRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl GameRepository for SqliteGameRepository {
    async fn create_local_game(
        &self,
        game: &Game,
        source: &GameSource,
        installation: &Installation,
    ) -> CoreResult<()> {
        create::insert_local_game(&self.pool, game, source, installation).await
    }

    async fn upsert_steam_game(
        &self,
        game: &Game,
        source: &GameSource,
        installation: &Installation,
    ) -> CoreResult<bool> {
        upsert::upsert_steam_game(&self.pool, game, source, installation).await
    }

    async fn mark_missing_steam_installations_on_disk(
        &self,
        disk_id: &str,
        active_app_ids: &[String],
        updated_at: &str,
    ) -> CoreResult<usize> {
        upsert::mark_missing_steam_installations_on_disk(
            &self.pool,
            disk_id,
            active_app_ids,
            updated_at,
        )
        .await
    }

    async fn enrich_game_metadata(
        &self,
        game_id: &str,
        metadata: &SteamEnrichedMetadata,
        updated_at: &str,
    ) -> CoreResult<()> {
        enrichment::enrich_game_metadata(&self.pool, game_id, metadata, updated_at).await
    }

    async fn list_steam_games_needing_enrichment(
        &self,
        scope: AccessScope,
    ) -> CoreResult<Vec<(String, String)>> {
        enrichment::list_steam_games_needing_enrichment(&self.pool, scope).await
    }

    async fn list_custom_library_paths(
        &self,
        platform_slug: &str,
    ) -> CoreResult<Vec<CustomLibraryPath>> {
        custom_paths::list_custom_library_paths(&self.pool, platform_slug).await
    }

    async fn add_custom_library_path(&self, entry: &CustomLibraryPath) -> CoreResult<()> {
        custom_paths::add_custom_library_path(&self.pool, entry).await
    }

    async fn remove_custom_library_path(&self, id: &str) -> CoreResult<bool> {
        custom_paths::remove_custom_library_path(&self.pool, id).await
    }

    async fn list_games(
        &self,
        scope: AccessScope,
        filter: &GameListFilter,
    ) -> CoreResult<Vec<GameSummary>> {
        read::list_games(&self.pool, scope, filter).await
    }

    async fn get_game_details(
        &self,
        game_id: &str,
        scope: AccessScope,
    ) -> CoreResult<Option<GameDetails>> {
        read::get_game_details(&self.pool, game_id, scope).await
    }

    async fn get_installation(
        &self,
        installation_id: &str,
        scope: AccessScope,
    ) -> CoreResult<Option<Installation>> {
        read::get_installation(&self.pool, installation_id, scope).await
    }

    async fn update_game(
        &self,
        game: &Game,
        installation: Option<&Installation>,
        scope: AccessScope,
    ) -> CoreResult<bool> {
        update::update_game(&self.pool, game, installation, scope).await
    }

    async fn delete_game(&self, game_id: &str, scope: AccessScope) -> CoreResult<bool> {
        delete::delete_game(&self.pool, game_id, scope).await
    }

    async fn update_installation_status(
        &self,
        installation_id: &str,
        status: InstallationStatus,
        verified_at: &str,
        scope: AccessScope,
    ) -> CoreResult<Option<Installation>> {
        update_status::update_installation_status(
            &self.pool,
            installation_id,
            status,
            verified_at,
            scope,
        )
        .await
    }

    async fn record_play_session(&self, session: &PlaySession) -> CoreResult<()> {
        record_session::insert_play_session(&self.pool, session).await
    }
}
