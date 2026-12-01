use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use gaming_core::error::{CoreError, CoreResult};

pub fn open_directory(directory: &Path) -> CoreResult<()> {
    Command::new("explorer.exe")
        .arg(directory)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| {
            CoreError::OsAdapter(format!("Failed to open directory via explorer.exe: {e}"))
        })?;
    Ok(())
}

pub fn open_uri(uri: &str) -> CoreResult<()> {
    Command::new("rundll32.exe")
        .args(["url.dll,FileProtocolHandler", uri])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| CoreError::LaunchFailed(format!("Failed to open URI on Windows: {e}")))?;
    Ok(())
}

pub fn default_steam_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(program_files_x86) = std::env::var("ProgramFiles(x86)") {
        let p = PathBuf::from(program_files_x86).join("Steam");
        if p.is_dir() {
            roots.push(p);
        }
    }
    let fallback = PathBuf::from(r"C:\Program Files (x86)\Steam");
    if fallback.is_dir() && !roots.contains(&fallback) {
        roots.push(fallback);
    }
    roots
}

/// Checks `<DRIVE>:\SteamLibrary` across `A:\`..`Z:\` on Windows.
pub fn scan_drive_steam_libraries() -> Vec<PathBuf> {
    let mut found = Vec::new();
    for letter in b'C'..=b'Z' {
        let candidate = PathBuf::from(format!("{}:\\SteamLibrary", letter as char));
        if candidate.is_dir() {
            found.push(candidate);
        }
    }
    found
}
