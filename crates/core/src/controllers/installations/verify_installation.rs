use std::path::Path;

use chrono::Utc;

use crate::error::{CoreError, CoreResult};
use crate::models::access::AccessScope;
use crate::models::installation::{Installation, InstallationStatus};
use crate::ports::game_repository::GameRepository;
use crate::ports::os_adapter::OsAdapter;

pub async fn verify_installation(
    repo: &dyn GameRepository,
    os: &dyn OsAdapter,
    installation_id: &str,
    scope: AccessScope,
) -> CoreResult<Installation> {
    let installation = repo
        .get_installation(installation_id, scope)
        .await?
        .ok_or_else(|| CoreError::NotFound(installation_id.to_string()))?;

    let status = if installation.launch_uri.is_some() {
        if os.path_exists(Path::new(&installation.install_path)) {
            InstallationStatus::Installed
        } else {
            InstallationStatus::MissingFiles
        }
    } else if os.validate_executable(Path::new(&installation.executable_path)) {
        InstallationStatus::Installed
    } else {
        InstallationStatus::MissingFiles
    };

    let now = Utc::now().to_rfc3339();
    repo.update_installation_status(installation_id, status, &now, scope)
        .await?
        .ok_or_else(|| CoreError::NotFound(installation_id.to_string()))
}
