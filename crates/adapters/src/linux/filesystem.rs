use std::os::unix::fs::PermissionsExt;
use std::path::Path;

pub fn path_exists(path: &Path) -> bool {
    path.exists()
}

pub fn validate_executable(executable: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(executable) else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    (metadata.permissions().mode() & 0o111) != 0
}
