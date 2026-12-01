use std::path::Path;

use gaming_core::controllers::appearance::css_sanitizer::sanitize_theme_css;
use gaming_core::error::{CoreError, CoreResult};
use gaming_core::models::appearance::{LayoutManifest, LoadedLayout, LoadedTheme, ThemeManifest};

use crate::extensions::layout_loader::load_single_layout;
use crate::extensions::theme_loader::load_single_theme;

pub fn save_theme(
    themes_dir: &Path,
    manifest: &ThemeManifest,
    custom_css: Option<&str>,
) -> CoreResult<LoadedTheme> {
    let target_dir = themes_dir.join(&manifest.id);
    std::fs::create_dir_all(&target_dir)
        .map_err(|e| CoreError::OsAdapter(format!("Failed to create theme directory: {e}")))?;

    let manifest_json = serde_json::to_string_pretty(manifest)
        .map_err(|e| CoreError::OsAdapter(format!("Failed to serialize theme manifest: {e}")))?;
    std::fs::write(target_dir.join("manifest.json"), manifest_json)
        .map_err(|e| CoreError::OsAdapter(format!("Failed to write theme manifest.json: {e}")))?;

    if let Some(css) = custom_css {
        let sanitized = sanitize_theme_css(css);
        std::fs::write(target_dir.join("styles.css"), sanitized)
            .map_err(|e| CoreError::OsAdapter(format!("Failed to write theme styles.css: {e}")))?;
    }

    load_single_theme(&target_dir)
}

pub fn save_layout(layouts_dir: &Path, manifest: &LayoutManifest) -> CoreResult<LoadedLayout> {
    let target_dir = layouts_dir.join(&manifest.id);
    std::fs::create_dir_all(&target_dir)
        .map_err(|e| CoreError::OsAdapter(format!("Failed to create layout directory: {e}")))?;

    let manifest_json = serde_json::to_string_pretty(manifest)
        .map_err(|e| CoreError::OsAdapter(format!("Failed to serialize layout manifest: {e}")))?;
    std::fs::write(target_dir.join("manifest.json"), manifest_json)
        .map_err(|e| CoreError::OsAdapter(format!("Failed to write layout manifest.json: {e}")))?;

    load_single_layout(&target_dir)
}

pub fn import_theme(themes_dir: &Path, source_dir: &Path) -> CoreResult<LoadedTheme> {
    let loaded = load_single_theme(source_dir)?;
    let target_dir = themes_dir.join(&loaded.manifest.id);
    std::fs::create_dir_all(&target_dir)
        .map_err(|e| CoreError::OsAdapter(format!("Failed to create target theme dir: {e}")))?;

    std::fs::copy(
        source_dir.join("manifest.json"),
        target_dir.join("manifest.json"),
    )
    .map_err(|e| CoreError::OsAdapter(format!("Failed to copy manifest.json: {e}")))?;

    if let Some(css) = &loaded.sanitized_css {
        std::fs::write(target_dir.join("styles.css"), css)
            .map_err(|e| CoreError::OsAdapter(format!("Failed to write styles.css: {e}")))?;
    }

    let source_assets = source_dir.join("assets");
    if source_assets.is_dir() {
        copy_allowed_assets(&source_assets, &target_dir.join("assets"))?;
    }

    load_single_theme(&target_dir)
}

pub fn import_layout(layouts_dir: &Path, source_dir: &Path) -> CoreResult<LoadedLayout> {
    let loaded = load_single_layout(source_dir)?;
    save_layout(layouts_dir, &loaded.manifest)
}

fn copy_allowed_assets(src: &Path, dst: &Path) -> CoreResult<()> {
    std::fs::create_dir_all(dst)
        .map_err(|e| CoreError::OsAdapter(format!("Failed to create assets directory: {e}")))?;

    let entries = std::fs::read_dir(src)
        .map_err(|e| CoreError::OsAdapter(format!("Failed to read assets directory: {e}")))?;

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        if matches!(
            ext.as_str(),
            "png" | "jpg" | "jpeg" | "webp" | "svg" | "woff2" | "ttf"
        ) {
            if let Some(name) = path.file_name() {
                std::fs::copy(&path, dst.join(name))
                    .map_err(|e| CoreError::OsAdapter(format!("Failed to copy asset: {e}")))?;
            }
        }
    }

    Ok(())
}
