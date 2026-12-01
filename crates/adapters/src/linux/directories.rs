use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use gaming_core::error::{CoreError, CoreResult};

pub fn open_directory(directory: &Path) -> CoreResult<()> {
    Command::new("xdg-open")
        .arg(directory)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| CoreError::OsAdapter(format!("Failed to open directory via xdg-open: {e}")))?;
    Ok(())
}

pub fn open_uri(uri: &str) -> CoreResult<()> {
    Command::new("xdg-open")
        .arg(uri)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| CoreError::LaunchFailed(format!("Failed to open URI via xdg-open: {e}")))?;
    Ok(())
}

pub fn default_steam_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(home) = std::env::var("HOME") {
        let home_path = PathBuf::from(home);
        roots.push(home_path.join(".local/share/Steam"));
        roots.push(home_path.join(".steam/steam"));
        roots.push(home_path.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"));
    }
    roots.into_iter().filter(|p| p.is_dir()).collect()
}

/// Checks `/SteamLibrary` and common Linux mount points (`/mnt/*/SteamLibrary`, `/run/media/*/*/SteamLibrary`).
pub fn scan_drive_steam_libraries() -> Vec<PathBuf> {
    let mut found = Vec::new();

    let root_lib = PathBuf::from("/SteamLibrary");
    if root_lib.is_dir() {
        found.push(root_lib);
    }

    collect_child_steam_libraries(Path::new("/mnt"), &mut found);

    if let Ok(entries) = std::fs::read_dir("/run/media") {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                collect_child_steam_libraries(&entry.path(), &mut found);
            }
        }
    }

    found
}

fn collect_child_steam_libraries(parent: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(parent) else {
        return;
    };
    for entry in entries.flatten() {
        let candidate = entry.path().join("SteamLibrary");
        if candidate.is_dir() {
            out.push(candidate);
        }
    }
}
