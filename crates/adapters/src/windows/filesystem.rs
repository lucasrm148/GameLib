use std::path::Path;

pub fn path_exists(path: &Path) -> bool {
    path.exists()
}

pub fn validate_executable(executable: &Path) -> bool {
    std::fs::metadata(executable)
        .map(|metadata| metadata.is_file())
        .unwrap_or(false)
}
