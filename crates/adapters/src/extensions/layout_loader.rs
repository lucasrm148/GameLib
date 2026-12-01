use std::path::Path;

use gaming_core::controllers::appearance::css_sanitizer::validate_extension_id;
use gaming_core::error::{CoreError, CoreResult};
use gaming_core::models::appearance::{LayoutManifest, LoadedLayout};

pub fn load_layouts_from_dir(layouts_dir: &Path) -> CoreResult<Vec<LoadedLayout>> {
    if !layouts_dir.is_dir() {
        return Ok(Vec::new());
    }

    let entries = std::fs::read_dir(layouts_dir)
        .map_err(|e| CoreError::OsAdapter(format!("Failed to read layouts directory: {e}")))?;

    let mut layouts = Vec::new();
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        if let Ok(loaded) = load_single_layout(&dir) {
            layouts.push(loaded);
        }
    }

    Ok(layouts)
}

pub fn load_single_layout(layout_dir: &Path) -> CoreResult<LoadedLayout> {
    let manifest_path = layout_dir.join("manifest.json");
    let raw_manifest = std::fs::read_to_string(&manifest_path)
        .map_err(|e| CoreError::Validation(format!("Missing layout manifest.json: {e}")))?;
    let manifest: LayoutManifest = serde_json::from_str(&raw_manifest)
        .map_err(|e| CoreError::Validation(format!("Invalid layout manifest.json: {e}")))?;

    validate_extension_id(&manifest.id)?;

    Ok(LoadedLayout {
        manifest,
        is_builtin: false,
        source_path: Some(layout_dir.to_string_lossy().to_string()),
    })
}
