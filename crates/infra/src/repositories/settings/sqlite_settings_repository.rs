use async_trait::async_trait;
use chrono::Utc;
use gaming_core::error::{CoreError, CoreResult};
use gaming_core::models::appearance::AppearanceSettings;
use gaming_core::ports::appearance_port::SettingsRepository;
use sqlx::{Row, SqlitePool};

#[derive(Debug, Clone)]
pub struct SqliteSettingsRepository {
    pool: SqlitePool,
}

impl SqliteSettingsRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SettingsRepository for SqliteSettingsRepository {
    async fn get_appearance_settings(&self) -> CoreResult<AppearanceSettings> {
        let rows = sqlx::query(
            r#"
            SELECT key, value
            FROM user_settings
            WHERE key IN ('active_theme_id', 'active_layout_id')
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::Storage(e.to_string()))?;

        let mut settings = AppearanceSettings::default();
        for row in rows {
            let key: String = row
                .try_get("key")
                .map_err(|e| CoreError::Storage(e.to_string()))?;
            let value: String = row
                .try_get("value")
                .map_err(|e| CoreError::Storage(e.to_string()))?;

            match key.as_str() {
                "active_theme_id" if !value.trim().is_empty() => settings.active_theme_id = value,
                "active_layout_id" if !value.trim().is_empty() => settings.active_layout_id = value,
                _ => {}
            }
        }

        Ok(settings)
    }

    async fn save_appearance_settings(&self, settings: &AppearanceSettings) -> CoreResult<()> {
        let now = Utc::now().to_rfc3339();
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| CoreError::Storage(e.to_string()))?;

        for (key, value) in [
            ("active_theme_id", &settings.active_theme_id),
            ("active_layout_id", &settings.active_layout_id),
        ] {
            sqlx::query(
                r#"
                INSERT INTO user_settings (key, value, updated_at)
                VALUES (?, ?, ?)
                ON CONFLICT(key) DO UPDATE SET
                    value = excluded.value,
                    updated_at = excluded.updated_at
                "#,
            )
            .bind(key)
            .bind(value)
            .bind(&now)
            .execute(&mut *tx)
            .await
            .map_err(|e| CoreError::Storage(e.to_string()))?;
        }

        tx.commit()
            .await
            .map_err(|e| CoreError::Storage(e.to_string()))?;
        Ok(())
    }
}
