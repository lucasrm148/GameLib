use std::collections::HashSet;
use std::path::{Path, PathBuf};

use gaming_core::error::CoreResult;
use gaming_core::models::steam::SteamAppManifest;
use gaming_core::ports::steam_port::SteamLibraryScanner;

use crate::steam::disk_metadata::record_disk_scan;
use crate::steam::vdf_parser::{parse_app_manifest, parse_library_folders};

const STEAMWORKS_COMMON_REDIST_APPID: &str = "228980";

#[derive(Debug, Default, Clone, Copy)]
pub struct LocalSteamScanner;

impl SteamLibraryScanner for LocalSteamScanner {
    fn scan_libraries(
        &self,
        steam_roots: &[PathBuf],
        extra_library_paths: &[PathBuf],
        os_name: &str,
    ) -> CoreResult<(Vec<PathBuf>, Vec<SteamAppManifest>, Vec<String>)> {
        let library_roots = collect_unique_libraries(steam_roots, extra_library_paths);
        let mut manifests = Vec::new();
        let mut scanned_disk_ids = Vec::new();
        let mut seen_app_ids = HashSet::new();

        for lib_root in &library_roots {
            let steamapps = lib_root.join("steamapps");
            if !steamapps.is_dir() {
                continue;
            }

            let mut lib_manifests = Vec::new();
            let Ok(entries) = std::fs::read_dir(&steamapps) else {
                continue;
            };

            for entry in entries.flatten() {
                let path = entry.path();
                let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };

                if !(file_name.starts_with("appmanifest_") && file_name.ends_with(".acf")) {
                    continue;
                }

                let Ok(content) = std::fs::read_to_string(&path) else {
                    continue;
                };

                let Some(parsed) = parse_app_manifest(&content) else {
                    continue;
                };

                if is_steam_runtime_or_tool(&parsed.app_id, &parsed.name) {
                    continue;
                }

                if !seen_app_ids.insert(parsed.app_id.clone()) {
                    continue;
                }

                // Bit 2 (value 4) in Steam StateFlags indicates StateFullyInstalled
                let is_installed = (parsed.state_flags & 4) != 0;
                lib_manifests.push((parsed, is_installed));
            }

            let disk_meta = record_disk_scan(lib_root, os_name, lib_manifests.len())?;
            scanned_disk_ids.push(disk_meta.disk_id.clone());

            for (parsed, is_installed) in lib_manifests {
                manifests.push(SteamAppManifest {
                    app_id: parsed.app_id,
                    name: parsed.name,
                    install_dir: parsed.install_dir,
                    library_path: lib_root.to_string_lossy().to_string(),
                    disk_id: disk_meta.disk_id.clone(),
                    is_installed,
                    last_updated: parsed.last_updated,
                });
            }
        }

        Ok((library_roots, manifests, scanned_disk_ids))
    }
}

fn collect_unique_libraries(
    steam_roots: &[PathBuf],
    extra_library_paths: &[PathBuf],
) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    let mut libraries = Vec::new();

    let mut push_if_valid = |candidate: PathBuf| {
        if !candidate.is_dir() {
            return;
        }
        let canonical = std::fs::canonicalize(&candidate).unwrap_or(candidate);
        if seen.insert(canonical.clone()) {
            libraries.push(canonical);
        }
    };

    for root in steam_roots {
        push_if_valid(root.clone());
        let vdf_path = root.join("steamapps").join("libraryfolders.vdf");
        if let Ok(content) = std::fs::read_to_string(vdf_path) {
            for lib_path in parse_library_folders(&content) {
                push_if_valid(lib_path);
            }
        }
    }

    for extra in extra_library_paths {
        push_if_valid(extra.clone());
    }

    libraries
}

fn is_steam_runtime_or_tool(app_id: &str, name: &str) -> bool {
    if app_id == STEAMWORKS_COMMON_REDIST_APPID {
        return true;
    }
    let lower = name.to_lowercase();
    lower.starts_with("proton ")
        || lower == "proton experimental"
        || lower == "proton hotfix"
        || lower.starts_with("steam linux runtime")
        || lower.starts_with("steamworks common redistributables")
}

pub fn normalize_steam_library_candidate(path: &Path) -> PathBuf {
    if path
        .file_name()
        .and_then(|n| n.to_str())
        .map(|n| n.eq_ignore_ascii_case("steamapps"))
        .unwrap_or(false)
    {
        return path.parent().unwrap_or(path).to_path_buf();
    }
    path.to_path_buf()
}
