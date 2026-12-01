use std::path::Path;

use chrono::Utc;
use uuid::Uuid;

use crate::error::{CoreError, CoreResult};
use crate::models::platform::STEAM_PLATFORM_SLUG;
use crate::models::steam::CustomLibraryPath;
use crate::ports::game_repository::GameRepository;
use crate::ports::os_adapter::OsAdapter;

pub async fn list_custom_steam_paths(
    repo: &dyn GameRepository,
) -> CoreResult<Vec<CustomLibraryPath>> {
    repo.list_custom_library_paths(STEAM_PLATFORM_SLUG).await
}

pub async fn add_custom_steam_path(
    repo: &dyn GameRepository,
    os: &dyn OsAdapter,
    path: String,
) -> CoreResult<CustomLibraryPath> {
    let trimmed = path.trim().to_string();
    if trimmed.is_empty() {
        return Err(CoreError::Validation(
            "Library path cannot be empty".to_string(),
        ));
    }

    if !os.path_exists(Path::new(&trimmed)) {
        return Err(CoreError::Validation(format!(
            "Directory does not exist: {trimmed}"
        )));
    }

    let entry = CustomLibraryPath {
        id: Uuid::now_v7().to_string(),
        platform_slug: STEAM_PLATFORM_SLUG.to_string(),
        path: trimmed,
        disk_id: None,
        created_at: Utc::now().to_rfc3339(),
    };

    repo.add_custom_library_path(&entry).await?;
    Ok(entry)
}

pub async fn remove_custom_steam_path(repo: &dyn GameRepository, id: &str) -> CoreResult<()> {
    let removed = repo.remove_custom_library_path(id).await?;
    if !removed {
        return Err(CoreError::NotFound(id.to_string()));
    }
    Ok(())
}
