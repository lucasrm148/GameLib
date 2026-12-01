use gaming_core::error::{CoreError, CoreResult};
use gaming_core::models::game::Game;
use gaming_core::models::game_source::GameSource;
use gaming_core::models::installation::Installation;
use sqlx::SqlitePool;

pub async fn insert_local_game(
    pool: &SqlitePool,
    game: &Game,
    source: &GameSource,
    installation: &Installation,
) -> CoreResult<()> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| CoreError::Storage(e.to_string()))?;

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

    let args_json = serde_json::to_string(&installation.launch_args)
        .map_err(|e| CoreError::Storage(e.to_string()))?;

    sqlx::query(
        r#"
        INSERT INTO installations (
            id, game_source_id, install_path, executable_path, launch_args,
            working_dir, status, last_verified_at, created_at, updated_at
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&installation.id)
    .bind(&installation.game_source_id)
    .bind(&installation.install_path)
    .bind(&installation.executable_path)
    .bind(args_json)
    .bind(&installation.working_dir)
    .bind(installation.status.as_str())
    .bind(&installation.last_verified_at)
    .bind(&installation.created_at)
    .bind(&installation.updated_at)
    .execute(&mut *tx)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| CoreError::Storage(e.to_string()))?;

    Ok(())
}
