use gaming_core::error::{CoreError, CoreResult};
use gaming_core::models::access::AccessScope;
use gaming_core::models::installation::{Installation, InstallationStatus};
use sqlx::SqlitePool;

use crate::repositories::games::read::get_installation;

pub async fn update_installation_status(
    pool: &SqlitePool,
    installation_id: &str,
    status: InstallationStatus,
    verified_at: &str,
    scope: AccessScope,
) -> CoreResult<Option<Installation>> {
    let existing = get_installation(pool, installation_id, scope).await?;
    if existing.is_none() {
        return Ok(None);
    }

    sqlx::query(
        r#"
        UPDATE installations
        SET status = ?, last_verified_at = ?, updated_at = ?
        WHERE id = ?
        "#,
    )
    .bind(status.as_str())
    .bind(verified_at)
    .bind(verified_at)
    .bind(installation_id)
    .execute(pool)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    get_installation(pool, installation_id, scope).await
}
