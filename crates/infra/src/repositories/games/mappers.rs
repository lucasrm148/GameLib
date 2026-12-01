use gaming_core::error::{CoreError, CoreResult};
use gaming_core::models::game::Game;
use gaming_core::models::game_source::GameSource;
use gaming_core::models::installation::{Installation, InstallationStatus};
use gaming_core::models::play_session::PlaySession;
use sqlx::sqlite::SqliteRow;
use sqlx::Row;

pub fn map_game(row: &SqliteRow) -> CoreResult<Game> {
    let is_protected: i64 = row
        .try_get("is_protected")
        .map_err(|e| CoreError::Storage(e.to_string()))?;

    Ok(Game {
        id: row
            .try_get("id")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        title: row
            .try_get("title")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        description: row
            .try_get("description")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        developer: row
            .try_get("developer")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        publisher: row
            .try_get("publisher")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        release_date: row
            .try_get("release_date")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        genre: row
            .try_get("genre")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        cover_path: row
            .try_get("cover_path")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        banner_path: row
            .try_get("banner_path")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        rating: row
            .try_get("rating")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        is_protected: is_protected != 0,
        created_at: row
            .try_get("created_at")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        updated_at: row
            .try_get("updated_at")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
    })
}

pub fn map_game_source(row: &SqliteRow) -> CoreResult<GameSource> {
    Ok(GameSource {
        id: row
            .try_get("id")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        game_id: row
            .try_get("game_id")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        platform_id: row
            .try_get("platform_id")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        platform_slug: row
            .try_get("platform_slug")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        platform_name: row
            .try_get("platform_name")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        external_id: row
            .try_get("external_id")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        edition: row
            .try_get("edition")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        created_at: row
            .try_get("created_at")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
    })
}

pub fn map_installation(row: &SqliteRow) -> CoreResult<Installation> {
    let args_json: String = row
        .try_get("launch_args")
        .map_err(|e| CoreError::Storage(e.to_string()))?;
    let launch_args: Vec<String> = serde_json::from_str(&args_json).unwrap_or_default();
    let status_raw: String = row
        .try_get("status")
        .map_err(|e| CoreError::Storage(e.to_string()))?;

    Ok(Installation {
        id: row
            .try_get("id")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        game_source_id: row
            .try_get("game_source_id")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        install_path: row
            .try_get("install_path")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        executable_path: row
            .try_get("executable_path")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        launch_args,
        working_dir: row
            .try_get("working_dir")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        launch_uri: row
            .try_get("launch_uri")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        disk_id: row
            .try_get("disk_id")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        status: InstallationStatus::from_db(&status_raw),
        last_verified_at: row
            .try_get("last_verified_at")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        created_at: row
            .try_get("created_at")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        updated_at: row
            .try_get("updated_at")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
    })
}

pub fn map_play_session(row: &SqliteRow) -> CoreResult<PlaySession> {
    Ok(PlaySession {
        id: row
            .try_get("id")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        game_id: row
            .try_get("game_id")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        installation_id: row
            .try_get("installation_id")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        started_at: row
            .try_get("started_at")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        ended_at: row
            .try_get("ended_at")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
        duration_seconds: row
            .try_get("duration_seconds")
            .map_err(|e| CoreError::Storage(e.to_string()))?,
    })
}
