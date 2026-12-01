use crate::controllers::appearance::list_extensions::get_appearance_state;
use crate::error::{CoreError, CoreResult};
use crate::models::appearance::AppearanceSettings;
use crate::ports::appearance_port::{ExtensionRepository, SettingsRepository};

pub async fn set_active_appearance(
    ext_repo: &dyn ExtensionRepository,
    settings_repo: &dyn SettingsRepository,
    theme_id: String,
    layout_id: String,
) -> CoreResult<AppearanceSettings> {
    let state = get_appearance_state(ext_repo, settings_repo).await?;

    if !state.themes.iter().any(|t| t.manifest.id == theme_id) {
        return Err(CoreError::NotFound(format!("Theme not found: {theme_id}")));
    }
    if !state.layouts.iter().any(|l| l.manifest.id == layout_id) {
        return Err(CoreError::NotFound(format!(
            "Layout not found: {layout_id}"
        )));
    }

    let next = AppearanceSettings {
        active_theme_id: theme_id,
        active_layout_id: layout_id,
    };
    settings_repo.save_appearance_settings(&next).await?;
    Ok(next)
}
