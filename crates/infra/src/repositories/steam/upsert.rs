use gaming_core::error::{CoreError, CoreResult};
use gaming_core::models::game::Game;
use gaming_core::models::game_source::GameSource;
use gaming_core::models::installation::{Installation, InstallationStatus};
use sqlx::{Row, SqlitePool};

/// Inserts or updates a Steam game by `(platform_id, external_id)`.
/// Matches existing installations on the same `disk_id` so remounting a drive
/// under a different letter or mount path updates `install_path` without duplicating.
/// Returns `true` if a new game was created, `false` if an existing one was updated.
pub async fn upsert_steam_game(
    pool: &SqlitePool,
    game: &Game,
    source: &GameSource,
    installation: &Installation,
) -> CoreResult<bool> {
    let external_id = source
        .external_id
        .as_deref()
        .ok_or_else(|| CoreError::Validation("Steam external_id is required".into()))?;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| CoreError::Storage(e.to_string()))?;

    let existing_source = sqlx::query(
        r#"
        SELECT id, game_id
        FROM game_sources
        WHERE platform_id = ? AND external_id = ?
        LIMIT 1
        "#,
    )
    .bind(&source.platform_id)
    .bind(external_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    let (source_id, inserted_new) = if let Some(row) = existing_source {
        let existing_source_id: String = row
            .try_get("id")
            .map_err(|e| CoreError::Storage(e.to_string()))?;
        let existing_game_id: String = row
            .try_get("game_id")
            .map_err(|e| CoreError::Storage(e.to_string()))?;

        sqlx::query(
            r#"
            UPDATE games
            SET title = ?, updated_at = ?
            WHERE id = ?
            "#,
        )
        .bind(&game.title)
        .bind(&game.updated_at)
        .bind(&existing_game_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| CoreError::Storage(e.to_string()))?;

        (existing_source_id, false)
    } else {
        sqlx::query(
            r#"
            INSERT INTO games (
                id, title, description, developer, publisher, release_date,
                genre, cover_path, banner_path, rating, is_protected, created_at, updated_at
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&game.id)
        .bind(&game.title)
        .bind(&game.description)
        .bind(&game.developer)
        .bind(&game.publisher)
        .bind(&game.release_date)
        .bind(&game.genre)
        .bind(&game.cover_path)
        .bind(&game.banner_path)
        .bind(game.rating)
        .bind(if game.is_protected { 1_i64 } else { 0_i64 })
        .bind(&game.created_at)
        .bind(&game.updated_at)
        .execute(&mut *tx)
        .await
        .map_err(|e| CoreError::Storage(e.to_string()))?;

        sqlx::query(
            r#"
            INSERT INTO game_sources (id, game_id, platform_id, external_id, edition, created_at)
            VALUES (?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&source.id)
        .bind(&source.game_id)
        .bind(&source.platform_id)
        .bind(&source.external_id)
        .bind(&source.edition)
        .bind(&source.created_at)
        .execute(&mut *tx)
        .await
        .map_err(|e| CoreError::Storage(e.to_string()))?;

        (source.id.clone(), true)
    };

    let existing_inst = sqlx::query(
        r#"
        SELECT id
        FROM installations
        WHERE game_source_id = ? AND (disk_id = ? OR disk_id IS NULL)
        ORDER BY CASE WHEN disk_id = ? THEN 0 ELSE 1 END
        LIMIT 1
        "#,
    )
    .bind(&source_id)
    .bind(&installation.disk_id)
    .bind(&installation.disk_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    let args_json = serde_json::to_string(&installation.launch_args)
        .map_err(|e| CoreError::Storage(e.to_string()))?;

    if let Some(inst_row) = existing_inst {
        let inst_id: String = inst_row
            .try_get("id")
            .map_err(|e| CoreError::Storage(e.to_string()))?;

        sqlx::query(
            r#"
            UPDATE installations
            SET
                install_path = ?,
                launch_uri = ?,
                disk_id = ?,
                status = ?,
                last_verified_at = ?,
                updated_at = ?
            WHERE id = ?
            "#,
        )
        .bind(&installation.install_path)
        .bind(&installation.launch_uri)
        .bind(&installation.disk_id)
        .bind(installation.status.as_str())
        .bind(&installation.last_verified_at)
        .bind(&installation.updated_at)
        .bind(inst_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| CoreError::Storage(e.to_string()))?;
    } else {
        sqlx::query(
            r#"
            INSERT INTO installations (
                id, game_source_id, install_path, executable_path, launch_args,
                working_dir, launch_uri, disk_id, status, last_verified_at, created_at, updated_at
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&installation.id)
        .bind(&source_id)
        .bind(&installation.install_path)
        .bind(&installation.executable_path)
        .bind(args_json)
        .bind(&installation.working_dir)
        .bind(&installation.launch_uri)
        .bind(&installation.disk_id)
        .bind(installation.status.as_str())
        .bind(&installation.last_verified_at)
        .bind(&installation.created_at)
        .bind(&installation.updated_at)
        .execute(&mut *tx)
        .await
        .map_err(|e| CoreError::Storage(e.to_string()))?;
    }

    tx.commit()
        .await
        .map_err(|e| CoreError::Storage(e.to_string()))?;

    Ok(inserted_new)
}

pub async fn mark_missing_steam_installations_on_disk(
    pool: &SqlitePool,
    disk_id: &str,
    active_app_ids: &[String],
    updated_at: &str,
) -> CoreResult<usize> {
    let rows = sqlx::query(
        r#"
        SELECT i.id, gs.external_id
        FROM installations i
        INNER JOIN game_sources gs ON gs.id = i.game_source_id
        WHERE i.disk_id = ? AND i.status = ?
        "#,
    )
    .bind(disk_id)
    .bind(InstallationStatus::Installed.as_str())
    .fetch_all(pool)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    let mut marked = 0_usize;
    for row in rows {
        let inst_id: String = row
            .try_get("id")
            .map_err(|e| CoreError::Storage(e.to_string()))?;
        let app_id: Option<String> = row
            .try_get("external_id")
            .map_err(|e| CoreError::Storage(e.to_string()))?;

        let still_present = app_id
            .as_deref()
            .map(|id| active_app_ids.iter().any(|active| active == id))
            .unwrap_or(false);

        if !still_present {
            sqlx::query(
                r#"
                UPDATE installations
                SET status = ?, last_verified_at = ?, updated_at = ?
                WHERE id = ?
                "#,
            )
            .bind(InstallationStatus::NotInstalled.as_str())
            .bind(updated_at)
            .bind(updated_at)
            .bind(inst_id)
            .execute(pool)
            .await
            .map_err(|e| CoreError::Storage(e.to_string()))?;
            marked += 1;
        }
    }

    Ok(marked)
}
