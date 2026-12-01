use std::path::Path;

use chrono::Utc;
use uuid::Uuid;

use crate::error::{CoreError, CoreResult};
use crate::models::access::AccessScope;
use crate::models::installation::InstallationStatus;
use crate::models::play_session::PlaySession;
use crate::ports::game_repository::GameRepository;
use crate::ports::os_adapter::OsAdapter;

pub async fn launch_game(
    repo: &dyn GameRepository,
    os: &dyn OsAdapter,
    game_id: &str,
    installation_id: Option<&str>,
    scope: AccessScope,
) -> CoreResult<PlaySession> {
    let details = repo
        .get_game_details(game_id, scope)
        .await?
        .ok_or_else(|| CoreError::NotFound(game_id.to_string()))?;

    let installation =
        match installation_id {
            Some(id) => details
                .installations
                .into_iter()
                .find(|i| i.id == id)
                .ok_or_else(|| CoreError::NotFound(id.to_string()))?,
            None => details.installations.into_iter().next().ok_or_else(|| {
                CoreError::InstallationInvalid("No installation configured".into())
            })?,
        };

    let now = Utc::now().to_rfc3339();
    if let Some(uri) = installation.launch_uri.as_deref() {
        if !installation.install_path.trim().is_empty()
            && !os.path_exists(Path::new(&installation.install_path))
        {
            let _ = repo
                .update_installation_status(
                    &installation.id,
                    InstallationStatus::MissingFiles,
                    &now,
                    scope,
                )
                .await;
            return Err(CoreError::InstallationInvalid(format!(
                "Install folder does not exist: {}",
                installation.install_path
            )));
        }
        os.open_uri(uri)?;
    } else {
        let exec_path = Path::new(&installation.executable_path);
        if !os.validate_executable(exec_path) {
            let _ = repo
                .update_installation_status(
                    &installation.id,
                    InstallationStatus::MissingFiles,
                    &now,
                    scope,
                )
                .await;
            return Err(CoreError::InstallationInvalid(format!(
                "Executable not found or not executable: {}",
                installation.executable_path
            )));
        }

        let working_dir = installation
            .working_dir
            .as_deref()
            .filter(|dir| !dir.trim().is_empty())
            .or_else(|| {
                if installation.install_path.trim().is_empty() {
                    None
                } else {
                    Some(installation.install_path.as_str())
                }
            })
            .map(Path::new);

        os.launch_process(exec_path, &installation.launch_args, working_dir)?;
    }

    let session = PlaySession {
        id: Uuid::now_v7().to_string(),
        game_id: game_id.to_string(),
        installation_id: Some(installation.id),
        started_at: now,
        ended_at: None,
        duration_seconds: None,
    };

    repo.record_play_session(&session).await?;
    Ok(session)
}
