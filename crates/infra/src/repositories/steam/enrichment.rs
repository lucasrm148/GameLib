use gaming_core::error::{CoreError, CoreResult};
use gaming_core::models::access::AccessScope;
use gaming_core::models::platform::STEAM_PLATFORM_ID;
use gaming_core::models::steam::SteamEnrichedMetadata;
use sqlx::{Row, SqlitePool};

pub async fn list_steam_games_needing_enrichment(
    pool: &SqlitePool,
    scope: AccessScope,
) -> CoreResult<Vec<(String, String)>> {
    let include_protected = matches!(scope, AccessScope::IncludeProtected);

    let rows = sqlx::query(
        r#"
        SELECT g.id, gs.external_id
        FROM games g
        INNER JOIN game_sources gs ON gs.game_id = g.id
        WHERE gs.platform_id = ?
          AND gs.external_id IS NOT NULL
          AND (? = 1 OR g.is_protected = 0)
          AND (g.cover_path IS NULL OR g.description IS NULL)
        ORDER BY g.created_at DESC
        LIMIT 30
        "#,
    )
    .bind(STEAM_PLATFORM_ID)
    .bind(if include_protected { 1_i64 } else { 0_i64 })
    .fetch_all(pool)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    let mut pairs = Vec::with_capacity(rows.len());
    for row in rows {
        let game_id: String = row
            .try_get("id")
            .map_err(|e| CoreError::Storage(e.to_string()))?;
        let app_id: String = row
            .try_get("external_id")
            .map_err(|e| CoreError::Storage(e.to_string()))?;
        pairs.push((game_id, app_id));
    }

    Ok(pairs)
}

pub async fn enrich_game_metadata(
    pool: &SqlitePool,
    game_id: &str,
    metadata: &SteamEnrichedMetadata,
    updated_at: &str,
) -> CoreResult<()> {
    sqlx::query(
        r#"
        UPDATE games
        SET
            description = COALESCE(description, ?),
            developer = COALESCE(developer, ?),
            publisher = COALESCE(publisher, ?),
            genre = COALESCE(genre, ?),
            release_date = COALESCE(release_date, ?),
            cover_path = COALESCE(cover_path, ?),
            banner_path = COALESCE(banner_path, ?),
            updated_at = ?
        WHERE id = ?
        "#,
    )
    .bind(&metadata.description)
    .bind(&metadata.developer)
    .bind(&metadata.publisher)
    .bind(&metadata.genre)
    .bind(&metadata.release_date)
    .bind(&metadata.cover_path)
    .bind(&metadata.banner_path)
    .bind(updated_at)
    .bind(game_id)
    .execute(pool)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    Ok(())
}
