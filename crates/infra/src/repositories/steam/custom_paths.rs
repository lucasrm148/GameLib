use gaming_core::error::{CoreError, CoreResult};
use gaming_core::models::steam::CustomLibraryPath;
use sqlx::{Row, SqlitePool};

pub async fn list_custom_library_paths(
    pool: &SqlitePool,
    platform_slug: &str,
) -> CoreResult<Vec<CustomLibraryPath>> {
    let rows = sqlx::query(
        r#"
        SELECT id, platform_slug, path, disk_id, created_at
        FROM library_scan_paths
        WHERE platform_slug = ?
        ORDER BY created_at ASC
        "#,
    )
    .bind(platform_slug)
    .fetch_all(pool)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;

    let mut result = Vec::with_capacity(rows.len());
    for row in rows {
        result.push(CustomLibraryPath {
            id: row
                .try_get("id")
                .map_err(|e| CoreError::Storage(e.to_string()))?,
            platform_slug: row
                .try_get("platform_slug")
                .map_err(|e| CoreError::Storage(e.to_string()))?,
            path: row
                .try_get("path")
                .map_err(|e| CoreError::Storage(e.to_string()))?,
            disk_id: row
                .try_get("disk_id")
                .map_err(|e| CoreError::Storage(e.to_string()))?,
            created_at: row
                .try_get("created_at")
                .map_err(|e| CoreError::Storage(e.to_string()))?,
        });
    }
    Ok(result)
}

pub async fn add_custom_library_path(
    pool: &SqlitePool,
    entry: &CustomLibraryPath,
) -> CoreResult<()> {
    sqlx::query(
        r#"
        INSERT OR IGNORE INTO library_scan_paths (id, platform_slug, path, disk_id, created_at)
        VALUES (?, ?, ?, ?, ?)
        "#,
    )
    .bind(&entry.id)
    .bind(&entry.platform_slug)
    .bind(&entry.path)
    .bind(&entry.disk_id)
    .bind(&entry.created_at)
    .execute(pool)
    .await
    .map_err(|e| CoreError::Storage(e.to_string()))?;
    Ok(())
}

pub async fn remove_custom_library_path(pool: &SqlitePool, id: &str) -> CoreResult<bool> {
    let result = sqlx::query("DELETE FROM library_scan_paths WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| CoreError::Storage(e.to_string()))?;
    Ok(result.rows_affected() > 0)
}
