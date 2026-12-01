use gaming_core::error::{CoreError, CoreResult};
use gaming_core::models::access::AccessScope;
use sqlx::SqlitePool;

pub async fn delete_game(pool: &SqlitePool, game_id: &str, scope: AccessScope) -> CoreResult<bool> {
    let include_protected = matches!(scope, AccessScope::IncludeProtected);

    let result = sqlx::query(
        r#"
        DELETE FROM games
        WHERE id = ? AND (? = 1 OR is_protected = 0)
        "#,
    )
    .bind(game_id)
    .bind(if include_protected { 1_i64 } else { 0_i64 })
    .execute(pool)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    Ok(result.rows_affected() > 0)
}
