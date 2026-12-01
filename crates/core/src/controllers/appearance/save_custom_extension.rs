use crate::controllers::appearance::css_sanitizer::{sanitize_theme_css, validate_extension_id};
use crate::error::{CoreError, CoreResult};
use crate::models::appearance::{LayoutManifest, LoadedLayout, LoadedTheme, ThemeManifest};
use crate::ports::appearance_port::ExtensionRepository;

pub fn save_custom_theme(
    ext_repo: &dyn ExtensionRepository,
    mut manifest: ThemeManifest,
    custom_css: Option<String>,
) -> CoreResult<LoadedTheme> {
    validate_extension_id(&manifest.id)?;
    if manifest.name.trim().is_empty() {
        return Err(CoreError::Validation("Theme name is required".to_string()));
    }
    manifest.name = manifest.name.trim().to_string();

    let sanitized = custom_css.map(|css| sanitize_theme_css(&css));
    if sanitized.as_deref().is_some_and(|s| !s.trim().is_empty()) {
        manifest.styles_file = Some("styles.css".to_string());
    }

    ext_repo.save_user_theme(&manifest, sanitized.as_deref())
}

pub fn save_custom_layout(
    ext_repo: &dyn ExtensionRepository,
    mut manifest: LayoutManifest,
) -> CoreResult<LoadedLayout> {
    validate_extension_id(&manifest.id)?;
    if manifest.name.trim().is_empty() {
        return Err(CoreError::Validation("Layout name is required".to_string()));
    }
    manifest.name = manifest.name.trim().to_string();
    manifest.grid_min_column_px = manifest.grid_min_column_px.clamp(160, 480);
    manifest.details_panel_width_px = manifest.details_panel_width_px.clamp(280, 640);
    manifest.sidebar_width_px = manifest.sidebar_width_px.clamp(180, 420);
    manifest.dialogs.modal_max_width_px = manifest.dialogs.modal_max_width_px.clamp(420, 1100);
    manifest.dialogs.modal_backdrop_blur_px = manifest.dialogs.modal_backdrop_blur_px.min(20);

    ext_repo.save_user_layout(&manifest)
}
