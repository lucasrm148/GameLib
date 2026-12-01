use std::path::Path;

use gaming_core::controllers::appearance::css_sanitizer::{
    sanitize_theme_css, validate_extension_id,
};
use gaming_core::error::{CoreError, CoreResult};
use gaming_core::models::appearance::{LoadedTheme, ThemeManifest};

pub fn load_themes_from_dir(themes_dir: &Path) -> CoreResult<Vec<LoadedTheme>> {
    if !themes_dir.is_dir() {
        return Ok(Vec::new());
    }

    let entries = std::fs::read_dir(themes_dir)
        .map_err(|e| CoreError::OsAdapter(format!("Failed to read themes directory: {e}")))?;

    let mut themes = Vec::new();
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        if let Ok(loaded) = load_single_theme(&dir) {
            themes.push(loaded);
        }
    }

    Ok(themes)
}

pub fn load_single_theme(theme_dir: &Path) -> CoreResult<LoadedTheme> {
    let manifest_path = theme_dir.join("manifest.json");
    let raw_manifest = std::fs::read_to_string(&manifest_path)
        .map_err(|e| CoreError::Validation(format!("Missing theme manifest.json: {e}")))?;
    let manifest: ThemeManifest = serde_json::from_str(&raw_manifest)
        .map_err(|e| CoreError::Validation(format!("Invalid theme manifest.json: {e}")))?;

    validate_extension_id(&manifest.id)?;

    let sanitized_css = if let Some(styles_rel) = manifest.styles_file.as_deref() {
        let css_path = safe_join_within(theme_dir, styles_rel)?;
        if css_path.is_file() {
            let raw_css = std::fs::read_to_string(&css_path)
                .map_err(|e| CoreError::OsAdapter(format!("Failed to read theme CSS: {e}")))?;
            let sanitized = sanitize_theme_css(&raw_css);
            Some(rewrite_local_assets(&sanitized, theme_dir))
        } else {
            None
        }
    } else {
        let default_css = theme_dir.join("styles.css");
        if default_css.is_file() {
            let raw_css = std::fs::read_to_string(&default_css)
                .map_err(|e| CoreError::OsAdapter(format!("Failed to read styles.css: {e}")))?;
            let sanitized = sanitize_theme_css(&raw_css);
            Some(rewrite_local_assets(&sanitized, theme_dir))
        } else {
            None
        }
    };

    Ok(LoadedTheme {
        manifest,
        sanitized_css,
        is_builtin: false,
        source_path: Some(theme_dir.to_string_lossy().to_string()),
    })
}

fn safe_join_within(base_dir: &Path, relative_path: &str) -> CoreResult<std::path::PathBuf> {
    let candidate = base_dir.join(relative_path);
    let canonical_base = std::fs::canonicalize(base_dir).unwrap_or_else(|_| base_dir.to_path_buf());
    let canonical_target = std::fs::canonicalize(&candidate).unwrap_or(candidate);

    if !canonical_target.starts_with(&canonical_base) {
        return Err(CoreError::Validation(
            "Theme file path escapes theme directory".to_string(),
        ));
    }
    Ok(canonical_target)
}

/// Rewrites `url(./assets/foo.png)` into `url("{{ASSET:abs_path}}")` only when the target
/// resolves strictly inside `<theme_dir>/assets/`.
fn rewrite_local_assets(css: &str, theme_dir: &Path) -> String {
    let assets_dir = theme_dir.join("assets");
    let canonical_assets = std::fs::canonicalize(&assets_dir).ok();
    let mut output = String::with_capacity(css.len());
    let mut rest = css;

    while let Some(pos) = rest.find("url(") {
        output.push_str(&rest[..pos]);
        let after = &rest[pos + 4..];
        if let Some(close_idx) = after.find(')') {
            let inner = after[..close_idx].trim();
            let unquoted = inner.trim_matches(|c| c == '\'' || c == '"').trim();

            if let Some(rel) = unquoted
                .strip_prefix("./assets/")
                .or_else(|| unquoted.strip_prefix("assets/"))
            {
                if let Some(ref base_assets) = canonical_assets {
                    if let Ok(resolved) = std::fs::canonicalize(assets_dir.join(rel)) {
                        if resolved.starts_with(base_assets) && resolved.is_file() {
                            output.push_str(&format!(
                                "url(\"{{{{ASSET:{}}}}}\")",
                                resolved.to_string_lossy()
                            ));
                            rest = &after[close_idx + 1..];
                            continue;
                        }
                    }
                }
                output.push_str("none");
            } else {
                output.push_str("url(");
                output.push_str(inner);
                output.push(')');
            }
            rest = &after[close_idx + 1..];
        } else {
            output.push_str("url(");
            rest = after;
        }
    }

    output.push_str(rest);
    output
}
