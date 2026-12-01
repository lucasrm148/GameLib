use gaming_core::error::{CoreError, CoreResult};
use gaming_core::models::play_session::PlaySession;
use sqlx::SqlitePool;

pub async fn insert_play_session(pool: &SqlitePool, session: &PlaySession) -> CoreResult<()> {
    sqlx::query(
        r#"
        INSERT INTO play_sessions (id, game_id, installation_id, started_at, ended_at, duration_seconds)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&session.id)
    .bind(&session.game_id)
    .bind(&session.installation_id)
    .bind(&session.started_at)
    .bind(&session.ended_at)
    .bind(session.duration_seconds)
    .execute(pool)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    Ok(())
}
