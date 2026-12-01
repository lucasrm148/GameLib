use std::collections::BTreeMap;

use crate::controllers::appearance::presets::{builtin_layouts, builtin_themes};
use crate::error::CoreResult;
use crate::models::appearance::{AppearanceState, LoadedLayout, LoadedTheme};
use crate::ports::appearance_port::{ExtensionRepository, SettingsRepository};

pub async fn get_appearance_state(
    ext_repo: &dyn ExtensionRepository,
    settings_repo: &dyn SettingsRepository,
) -> CoreResult<AppearanceState> {
    let mut themes_by_id: BTreeMap<String, LoadedTheme> = builtin_themes()
        .into_iter()
        .map(|t| (t.manifest.id.clone(), t))
        .collect();

    for user_theme in ext_repo.list_user_themes()? {
        themes_by_id.insert(user_theme.manifest.id.clone(), user_theme);
    }

    let mut layouts_by_id: BTreeMap<String, LoadedLayout> = builtin_layouts()
        .into_iter()
        .map(|l| (l.manifest.id.clone(), l))
        .collect();

    for user_layout in ext_repo.list_user_layouts()? {
        layouts_by_id.insert(user_layout.manifest.id.clone(), user_layout);
    }

    let mut settings = settings_repo.get_appearance_settings().await?;
    if !themes_by_id.contains_key(&settings.active_theme_id) {
        settings.active_theme_id = "dark-modern".to_string();
    }
    if !layouts_by_id.contains_key(&settings.active_layout_id) {
        settings.active_layout_id = "default-grid".to_string();
    }

    Ok(AppearanceState {
        themes: themes_by_id.into_values().collect(),
        layouts: layouts_by_id.into_values().collect(),
        settings,
        extensions_root: ext_repo.extensions_root_dir().to_string_lossy().to_string(),
    })
}
