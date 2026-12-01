use std::path::Path;

use crate::error::{CoreError, CoreResult};
use crate::models::access::AccessScope;
use crate::ports::game_repository::GameRepository;
use crate::ports::os_adapter::OsAdapter;

pub async fn open_install_folder(
    repo: &dyn GameRepository,
    os: &dyn OsAdapter,
    installation_id: &str,
    scope: AccessScope,
) -> CoreResult<()> {
    let installation = repo
        .get_installation(installation_id, scope)
        .await?
        .ok_or_else(|| CoreError::NotFound(installation_id.to_string()))?;

    let folder = Path::new(&installation.install_path);
    if !os.path_exists(folder) {
        return Err(CoreError::InstallationInvalid(format!(
            "Install folder does not exist: {}",
            installation.install_path
        )));
    }

    os.open_directory(folder)
}
