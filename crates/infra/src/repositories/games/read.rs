use gaming_core::error::{CoreError, CoreResult};
use gaming_core::models::access::AccessScope;
use gaming_core::models::filters::GameListFilter;
use gaming_core::models::game_details::GameDetails;
use gaming_core::models::game_summary::GameSummary;
use gaming_core::models::installation::{Installation, InstallationStatus};
use sqlx::{Row, SqlitePool};

use crate::repositories::games::mappers::{
    map_game, map_game_source, map_installation, map_play_session,
};

pub async fn list_games(
    pool: &SqlitePool,
    scope: AccessScope,
    filter: &GameListFilter,
) -> CoreResult<Vec<GameSummary>> {
    let search_pattern = filter
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));

    let include_protected = matches!(scope, AccessScope::IncludeProtected);

    let rows = sqlx::query(
        r#"
        SELECT
            g.id,
            g.title,
            g.genre,
            g.developer,
            g.cover_path,
            g.rating,
            (
                SELECT i.id
                FROM installations i
                INNER JOIN game_sources gs2 ON gs2.id = i.game_source_id
                WHERE gs2.game_id = g.id
                ORDER BY i.created_at ASC
                LIMIT 1
            ) AS primary_installation_id,
            (
                SELECT i.status
                FROM installations i
                INNER JOIN game_sources gs2 ON gs2.id = i.game_source_id
                WHERE gs2.game_id = g.id
                ORDER BY i.created_at ASC
                LIMIT 1
            ) AS primary_status,
            (
                SELECT GROUP_CONCAT(DISTINCT p.name)
                FROM game_sources gs3
                INNER JOIN platforms p ON p.id = gs3.platform_id
                WHERE gs3.game_id = g.id
            ) AS platform_names,
            (
                SELECT COUNT(*)
                FROM game_sources gs4
                WHERE gs4.game_id = g.id
            ) AS source_count,
            (
                SELECT MAX(ps.started_at)
                FROM play_sessions ps
                WHERE ps.game_id = g.id
            ) AS last_played_at
        FROM games g
        WHERE (? = 1 OR g.is_protected = 0)
          AND (
              ? IS NULL
              OR LOWER(g.title) LIKE ?
              OR LOWER(COALESCE(g.genre, '')) LIKE ?
              OR LOWER(COALESCE(g.developer, '')) LIKE ?
          )
        ORDER BY LOWER(g.title) ASC
        "#,
    )
    .bind(if include_protected { 1_i64 } else { 0_i64 })
    .bind(&search_pattern)
    .bind(&search_pattern)
    .bind(&search_pattern)
    .bind(&search_pattern)
    .fetch_all(pool)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    let mut summaries = Vec::with_capacity(rows.len());
    for row in rows {
        let status_raw: Option<String> = row
            .try_get("primary_status")
            .map_err(|e| CoreError::Storage(e.to_string()))?;
        let primary_status = status_raw
            .as_deref()
            .map(InstallationStatus::from_db)
            .unwrap_or(InstallationStatus::NotInstalled);

        if let Some(expected_status) = filter.status {
            if primary_status != expected_status {
                continue;
            }
        }

        let platform_csv: Option<String> = row
            .try_get("platform_names")
            .map_err(|e| CoreError::Storage(e.to_string()))?;
        let platform_names = platform_csv
            .map(|csv| csv.split(',').map(str::to_string).collect())
            .unwrap_or_default();
        let source_count: i64 = row
            .try_get("source_count")
            .map_err(|e| CoreError::Storage(e.to_string()))?;

        summaries.push(GameSummary {
            id: row
                .try_get("id")
                .map_err(|e| CoreError::Storage(e.to_string()))?,
            title: row
                .try_get("title")
                .map_err(|e| CoreError::Storage(e.to_string()))?,
            genre: row
                .try_get("genre")
                .map_err(|e| CoreError::Storage(e.to_string()))?,
            developer: row
                .try_get("developer")
                .map_err(|e| CoreError::Storage(e.to_string()))?,
            cover_path: row
                .try_get("cover_path")
                .map_err(|e| CoreError::Storage(e.to_string()))?,
            rating: row
                .try_get("rating")
                .map_err(|e| CoreError::Storage(e.to_string()))?,
            primary_installation_id: row
                .try_get("primary_installation_id")
                .map_err(|e| CoreError::Storage(e.to_string()))?,
            primary_status,
            platform_names,
            source_count: source_count.max(0) as usize,
            last_played_at: row
                .try_get("last_played_at")
                .map_err(|e| CoreError::Storage(e.to_string()))?,
        });
    }

    Ok(summaries)
}

pub async fn get_game_details(
    pool: &SqlitePool,
    game_id: &str,
    scope: AccessScope,
) -> CoreResult<Option<GameDetails>> {
    let include_protected = matches!(scope, AccessScope::IncludeProtected);

    let game_row = sqlx::query(
        r#"
        SELECT *
        FROM games
        WHERE id = ? AND (? = 1 OR is_protected = 0)
        "#,
    )
    .bind(game_id)
    .bind(if include_protected { 1_i64 } else { 0_i64 })
    .fetch_optional(pool)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    let Some(game_row) = game_row else {
        return Ok(None);
    };
    let game = map_game(&game_row)?;

    let source_rows = sqlx::query(
        r#"
        SELECT
            gs.id, gs.game_id, gs.platform_id,
            p.slug AS platform_slug,
            p.name AS platform_name,
            gs.external_id, gs.edition, gs.created_at
        FROM game_sources gs
        INNER JOIN platforms p ON p.id = gs.platform_id
        WHERE gs.game_id = ?
        ORDER BY gs.created_at ASC
        "#,
    )
    .bind(game_id)
    .fetch_all(pool)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    let mut sources = Vec::with_capacity(source_rows.len());
    for row in &source_rows {
        sources.push(map_game_source(row)?);
    }

    let installation_rows = sqlx::query(
        r#"
        SELECT i.*
        FROM installations i
        INNER JOIN game_sources gs ON gs.id = i.game_source_id
        WHERE gs.game_id = ?
        ORDER BY i.created_at ASC
        "#,
    )
    .bind(game_id)
    .fetch_all(pool)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    let mut installations = Vec::with_capacity(installation_rows.len());
    for row in &installation_rows {
        installations.push(map_installation(row)?);
    }

    let session_rows = sqlx::query(
        r#"
        SELECT *
        FROM play_sessions
        WHERE game_id = ?
        ORDER BY started_at DESC
        LIMIT 20
        "#,
    )
    .bind(game_id)
    .fetch_all(pool)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    let mut recent_sessions = Vec::with_capacity(session_rows.len());
    for row in &session_rows {
        recent_sessions.push(map_play_session(row)?);
    }

    Ok(Some(GameDetails {
        game,
        sources,
        installations,
        recent_sessions,
    }))
}

pub async fn get_installation(
    pool: &SqlitePool,
    installation_id: &str,
    scope: AccessScope,
) -> CoreResult<Option<Installation>> {
    let include_protected = matches!(scope, AccessScope::IncludeProtected);

    let row = sqlx::query(
        r#"
        SELECT i.*
        FROM installations i
        INNER JOIN game_sources gs ON gs.id = i.game_source_id
        INNER JOIN games g ON g.id = gs.game_id
        WHERE i.id = ? AND (? = 1 OR g.is_protected = 0)
        "#,
    )
    .bind(installation_id)
    .bind(if include_protected { 1_i64 } else { 0_i64 })
    .fetch_optional(pool)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    row.as_ref().map(map_installation).transpose()
}
