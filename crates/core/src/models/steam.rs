use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamAppManifest {
    pub app_id: String,
    pub name: String,
    pub install_dir: String,
    pub library_path: String,
    pub disk_id: String,
    pub is_installed: bool,
    pub last_updated: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamEnrichedMetadata {
    pub description: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub genre: Option<String>,
    pub release_date: Option<String>,
    pub cover_path: Option<String>,
    pub banner_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskScanLogEntry {
    pub scanned_at: String,
    pub mount_path: String,
    pub games_found: usize,
    pub os: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskMetadataFile {
    pub disk_id: String,
    pub os: String,
    pub last_mount_path: String,
    pub last_scanned_at: String,
    pub scan_logs: Vec<DiskScanLogEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryScanSummary {
    pub libraries_scanned: usize,
    pub games_found: usize,
    pub games_added: usize,
    pub games_updated: usize,
    pub games_marked_missing: usize,
    pub metadata_enriched: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomLibraryPath {
    pub id: String,
    pub platform_slug: String,
    pub path: String,
    pub disk_id: Option<String>,
    pub created_at: String,
}
