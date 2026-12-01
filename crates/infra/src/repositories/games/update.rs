use gaming_core::error::{CoreError, CoreResult};
use gaming_core::models::access::AccessScope;
use gaming_core::models::game::Game;
use gaming_core::models::installation::Installation;
use sqlx::SqlitePool;

pub async fn update_game(
    pool: &SqlitePool,
    game: &Game,
    installation: Option<&Installation>,
    scope: AccessScope,
) -> CoreResult<bool> {
    let include_protected = matches!(scope, AccessScope::IncludeProtected);

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| CoreError::Storage(e.to_string()))?;

    let result = sqlx::query(
        r#"
        UPDATE games
        SET
            title = ?,
            description = ?,
            developer = ?,
            publisher = ?,
            release_date = ?,
            genre = ?,
            cover_path = ?,
            banner_path = ?,
            rating = ?,
            updated_at = ?
        WHERE id = ? AND (? = 1 OR is_protected = 0)
        "#,
    )
    .bind(&game.title)
    .bind(&game.description)
    .bind(&game.developer)
    .bind(&game.publisher)
    .bind(&game.release_date)
    .bind(&game.genre)
    .bind(&game.cover_path)
    .bind(&game.banner_path)
    .bind(game.rating)
    .bind(&game.updated_at)
    .bind(&game.id)
    .bind(if include_protected { 1_i64 } else { 0_i64 })
    .execute(&mut *tx)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    if result.rows_affected() == 0 {
        tx.rollback()
            .await
            .map_err(|e| CoreError::Storage(e.to_string()))?;
        return Ok(false);
    }

    if let Some(inst) = installation {
        let args_json = serde_json::to_string(&inst.launch_args)
            .map_err(|e| CoreError::Storage(e.to_string()))?;

        sqlx::query(
            r#"
            UPDATE installations
            SET
                install_path = ?,
                executable_path = ?,
                launch_args = ?,
                working_dir = ?,
                status = ?,
                last_verified_at = ?,
                updated_at = ?
            WHERE id = ?
            "#,
        )
        .bind(&inst.install_path)
        .bind(&inst.executable_path)
        .bind(args_json)
        .bind(&inst.working_dir)
        .bind(inst.status.as_str())
        .bind(&inst.last_verified_at)
        .bind(&inst.updated_at)
        .bind(&inst.id)
        .execute(&mut *tx)
        .await
        .map_err(|e| CoreError::Storage(e.to_string()))?;
    }

    tx.commit()
        .await
        .map_err(|e| CoreError::Storage(e.to_string()))?;

    Ok(true)
}
