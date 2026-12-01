use std::path::Path;

use chrono::Utc;

use crate::error::{CoreError, CoreResult};
use crate::models::access::AccessScope;
use crate::models::filters::UpdateGameInput;
use crate::models::game_details::GameDetails;
use crate::models::installation::InstallationStatus;
use crate::ports::game_repository::GameRepository;
use crate::ports::os_adapter::OsAdapter;

pub async fn update_game(
    repo: &dyn GameRepository,
    os: &dyn OsAdapter,
    input: UpdateGameInput,
    scope: AccessScope,
) -> CoreResult<GameDetails> {
    let title = input.title.trim().to_string();
    if title.is_empty() {
        return Err(CoreError::Validation("Game title is required".to_string()));
    }

    if let Some(rating) = input.rating {
        if !(0..=10).contains(&rating) {
            return Err(CoreError::Validation(
                "Rating must be between 0 and 10".to_string(),
            ));
        }
    }

    let existing = repo
        .get_game_details(&input.game_id, scope)
        .await?
        .ok_or_else(|| CoreError::NotFound(input.game_id.clone()))?;

    let now = Utc::now().to_rfc3339();
    let mut updated_game = existing.game;
    updated_game.title = title;
    updated_game.description = normalize_optional(input.description);
    updated_game.developer = normalize_optional(input.developer);
    updated_game.publisher = normalize_optional(input.publisher);
    updated_game.release_date = normalize_optional(input.release_date);
    updated_game.genre = normalize_optional(input.genre);
    updated_game.cover_path = normalize_optional(input.cover_path);
    updated_game.rating = input.rating;
    updated_game.updated_at = now.clone();

    let updated_installation = if let Some(inst_id) = input.installation_id {
        let mut inst = existing
            .installations
            .into_iter()
            .find(|i| i.id == inst_id)
            .ok_or(CoreError::NotFound(inst_id))?;

        if let Some(exec_path) = input.executable_path {
            let trimmed = exec_path.trim().to_string();
            if trimmed.is_empty() {
                return Err(CoreError::Validation(
                    "Executable path cannot be empty".to_string(),
                ));
            }
            inst.executable_path = trimmed;
        }

        if let Some(install_path) = input.install_path {
            let trimmed = install_path.trim().to_string();
            if !trimmed.is_empty() {
                inst.install_path = trimmed;
            }
        }

        if let Some(args) = input.launch_args {
            inst.launch_args = args
                .into_iter()
                .map(|a| a.trim().to_string())
                .filter(|a| !a.is_empty())
                .collect();
        }

        if let Some(working_dir) = input.working_dir {
            inst.working_dir = normalize_optional(Some(working_dir));
        }

        inst.status = if os.validate_executable(Path::new(&inst.executable_path)) {
            InstallationStatus::Installed
        } else {
            InstallationStatus::MissingFiles
        };
        inst.last_verified_at = Some(now.clone());
        inst.updated_at = now;
        Some(inst)
    } else {
        None
    };

    let saved = repo
        .update_game(&updated_game, updated_installation.as_ref(), scope)
        .await?;

    if !saved {
        return Err(CoreError::NotFound(input.game_id));
    }

    repo.get_game_details(&updated_game.id, scope)
        .await?
        .ok_or(CoreError::NotFound(updated_game.id))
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
