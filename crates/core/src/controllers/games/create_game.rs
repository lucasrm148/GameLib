use std::path::Path;

use chrono::Utc;
use uuid::Uuid;

use crate::error::{CoreError, CoreResult};
use crate::models::access::AccessScope;
use crate::models::filters::CreateLocalGameInput;
use crate::models::game::Game;
use crate::models::game_details::GameDetails;
use crate::models::game_source::GameSource;
use crate::models::installation::{Installation, InstallationStatus};
use crate::models::platform::{LOCAL_PLATFORM_ID, LOCAL_PLATFORM_SLUG};
use crate::ports::game_repository::GameRepository;
use crate::ports::os_adapter::OsAdapter;

pub async fn create_local_game(
    repo: &dyn GameRepository,
    os: &dyn OsAdapter,
    input: CreateLocalGameInput,
    scope: AccessScope,
) -> CoreResult<GameDetails> {
    let title = input.title.trim().to_string();
    if title.is_empty() {
        return Err(CoreError::Validation("Game title is required".to_string()));
    }

    let executable_path = input.executable_path.trim().to_string();
    if executable_path.is_empty() {
        return Err(CoreError::Validation(
            "Executable path is required".to_string(),
        ));
    }

    if let Some(rating) = input.rating {
        if !(0..=10).contains(&rating) {
            return Err(CoreError::Validation(
                "Rating must be between 0 and 10".to_string(),
            ));
        }
    }

    let install_path = derive_install_path(&input.install_path, &executable_path);
    let now = Utc::now().to_rfc3339();
    let game_id = Uuid::now_v7().to_string();
    let source_id = Uuid::now_v7().to_string();
    let installation_id = Uuid::now_v7().to_string();

    let status = if os.validate_executable(Path::new(&executable_path)) {
        InstallationStatus::Installed
    } else {
        InstallationStatus::MissingFiles
    };

    let game = Game {
        id: game_id.clone(),
        title,
        description: normalize_optional(input.description),
        developer: normalize_optional(input.developer),
        publisher: normalize_optional(input.publisher),
        release_date: normalize_optional(input.release_date),
        genre: normalize_optional(input.genre),
        cover_path: normalize_optional(input.cover_path),
        banner_path: None,
        rating: input.rating,
        is_protected: false,
        created_at: now.clone(),
        updated_at: now.clone(),
    };

    let source = GameSource {
        id: source_id.clone(),
        game_id: game_id.clone(),
        platform_id: LOCAL_PLATFORM_ID.to_string(),
        platform_slug: LOCAL_PLATFORM_SLUG.to_string(),
        platform_name: "Local".to_string(),
        external_id: None,
        edition: None,
        created_at: now.clone(),
    };

    let installation = Installation {
        id: installation_id,
        game_source_id: source_id,
        install_path,
        executable_path,
        launch_args: input
            .launch_args
            .into_iter()
            .map(|a| a.trim().to_string())
            .filter(|a| !a.is_empty())
            .collect(),
        working_dir: normalize_optional(input.working_dir),
        launch_uri: None,
        disk_id: None,
        status,
        last_verified_at: Some(now.clone()),
        created_at: now.clone(),
        updated_at: now,
    };

    repo.create_local_game(&game, &source, &installation)
        .await?;

    repo.get_game_details(&game_id, scope)
        .await?
        .ok_or(CoreError::NotFound(game_id))
}

fn derive_install_path(install_path: &str, executable_path: &str) -> String {
    let trimmed = install_path.trim();
    if !trimmed.is_empty() {
        return trimmed.to_string();
    }

    Path::new(executable_path)
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn normalize_optional(value: Option<String>) -> Option<String> {
    value.and_then(|v| {
        let trimmed = v.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}
