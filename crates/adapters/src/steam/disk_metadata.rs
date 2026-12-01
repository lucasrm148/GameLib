use std::path::Path;

use chrono::Utc;
use gaming_core::error::{CoreError, CoreResult};
use gaming_core::models::steam::{DiskMetadataFile, DiskScanLogEntry};
use uuid::Uuid;

pub const DISK_METADATA_FILENAME: &str = ".gaming-org-disk.json";
const MAX_SCAN_LOGS: usize = 20;

/// Ensures a persistent `.gaming-org-disk.json` file exists inside `library_root`,
/// preserving its `disk_id` across OS mount-point or drive-letter changes, and appends a scan log entry.
pub fn record_disk_scan(
    library_root: &Path,
    os_name: &str,
    games_found: usize,
) -> CoreResult<DiskMetadataFile> {
    let file_path = library_root.join(DISK_METADATA_FILENAME);
    let now = Utc::now().to_rfc3339();
    let mount_path = library_root.to_string_lossy().to_string();

    let mut metadata = if file_path.is_file() {
        let raw = std::fs::read_to_string(&file_path)
            .map_err(|e| CoreError::OsAdapter(format!("Failed to read disk metadata file: {e}")))?;
        serde_json::from_str::<DiskMetadataFile>(&raw).unwrap_or_else(|_| DiskMetadataFile {
            disk_id: Uuid::now_v7().to_string(),
            os: os_name.to_string(),
            last_mount_path: mount_path.clone(),
            last_scanned_at: now.clone(),
            scan_logs: Vec::new(),
        })
    } else {
        DiskMetadataFile {
            disk_id: Uuid::now_v7().to_string(),
            os: os_name.to_string(),
            last_mount_path: mount_path.clone(),
            last_scanned_at: now.clone(),
            scan_logs: Vec::new(),
        }
    };

    metadata.os = os_name.to_string();
    metadata.last_mount_path = mount_path.clone();
    metadata.last_scanned_at = now.clone();
    metadata.scan_logs.insert(
        0,
        DiskScanLogEntry {
            scanned_at: now,
            mount_path,
            games_found,
            os: os_name.to_string(),
        },
    );
    metadata.scan_logs.truncate(MAX_SCAN_LOGS);

    let serialized = serde_json::to_string_pretty(&metadata)
        .map_err(|e| CoreError::OsAdapter(format!("Failed to serialize disk metadata: {e}")))?;
    std::fs::write(&file_path, serialized)
        .map_err(|e| CoreError::OsAdapter(format!("Failed to write disk metadata file: {e}")))?;

    Ok(metadata)
}
