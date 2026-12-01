use gaming_core::models::appearance::AppearanceSettings;
use gaming_core::ports::appearance_port::SettingsRepository;
use gaming_infra::database::connection::Database;
use gaming_infra::repositories::settings::sqlite_settings_repository::SqliteSettingsRepository;

#[tokio::test]
async fn persists_and_reads_appearance_settings() {
    let db = Database::connect_in_memory().await.unwrap();
    let repo = SqliteSettingsRepository::new(db.pool().clone());

    let defaults = repo.get_appearance_settings().await.unwrap();
    assert_eq!(defaults.active_theme_id, "dark-modern");
    assert_eq!(defaults.active_layout_id, "default-grid");

    repo.save_appearance_settings(&AppearanceSettings {
        active_theme_id: "light-clean".into(),
        active_layout_id: "compact-list".into(),
    })
    .await
    .unwrap();

    let updated = repo.get_appearance_settings().await.unwrap();
    assert_eq!(updated.active_theme_id, "light-clean");
    assert_eq!(updated.active_layout_id, "compact-list");
}
