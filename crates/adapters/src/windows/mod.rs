pub mod directories;
pub mod filesystem;
pub mod process;

use std::path::{Path, PathBuf};

use gaming_core::error::CoreResult;
use gaming_core::ports::os_adapter::OsAdapter;

#[derive(Debug, Default, Clone, Copy)]
pub struct WindowsOsAdapter;

impl OsAdapter for WindowsOsAdapter {
    fn os_name(&self) -> &'static str {
        "windows"
    }

    fn path_exists(&self, path: &Path) -> bool {
        filesystem::path_exists(path)
    }

    fn validate_executable(&self, executable: &Path) -> bool {
        filesystem::validate_executable(executable)
    }

    fn launch_process(
        &self,
        executable: &Path,
        args: &[String],
        working_dir: Option<&Path>,
    ) -> CoreResult<()> {
        process::launch_process(executable, args, working_dir)
    }

    fn open_directory(&self, directory: &Path) -> CoreResult<()> {
        directories::open_directory(directory)
    }

    fn open_uri(&self, uri: &str) -> CoreResult<()> {
        directories::open_uri(uri)
    }

    fn default_steam_roots(&self) -> Vec<PathBuf> {
        directories::default_steam_roots()
    }

    fn scan_drive_steam_libraries(&self) -> Vec<PathBuf> {
        directories::scan_drive_steam_libraries()
    }
}
