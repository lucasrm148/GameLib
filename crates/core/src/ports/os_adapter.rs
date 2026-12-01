use std::path::{Path, PathBuf};

use crate::error::CoreResult;

/// Operating system abstraction implemented separately for Linux and Windows in `gaming_adapters`.
pub trait OsAdapter: Send + Sync {
    fn os_name(&self) -> &'static str;

    fn path_exists(&self, path: &Path) -> bool;

    fn validate_executable(&self, executable: &Path) -> bool;

    fn launch_process(
        &self,
        executable: &Path,
        args: &[String],
        working_dir: Option<&Path>,
    ) -> CoreResult<()>;

    fn open_directory(&self, directory: &Path) -> CoreResult<()>;

    fn open_uri(&self, uri: &str) -> CoreResult<()>;

    fn default_steam_roots(&self) -> Vec<PathBuf>;

    fn scan_drive_steam_libraries(&self) -> Vec<PathBuf>;
}
