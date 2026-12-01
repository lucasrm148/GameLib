use std::path::Path;

use crate::error::{CoreError, CoreResult};
use crate::models::appearance::{LoadedLayout, LoadedTheme};
use crate::ports::appearance_port::ExtensionRepository;

pub fn import_theme(
    ext_repo: &dyn ExtensionRepository,
    source_dir: &str,
) -> CoreResult<LoadedTheme> {
    let path = Path::new(source_dir.trim());
    if !path.is_dir() {
        return Err(CoreError::Validation(format!(
            "Theme directory does not exist: {source_dir}"
        )));
    }
    ext_repo.import_theme_from_dir(path)
}

pub fn import_layout(
    ext_repo: &dyn ExtensionRepository,
    source_dir: &str,
) -> CoreResult<LoadedLayout> {
    let path = Path::new(source_dir.trim());
    if !path.is_dir() {
        return Err(CoreError::Validation(format!(
            "Layout directory does not exist: {source_dir}"
        )));
    }
    ext_repo.import_layout_from_dir(path)
}
