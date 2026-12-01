use std::path::PathBuf;

use async_trait::async_trait;

use crate::error::CoreResult;
use crate::models::steam::{SteamAppManifest, SteamEnrichedMetadata};

/// Reads local Steam VDF/ACF manifests and manages per-disk metadata marker files.
pub trait SteamLibraryScanner: Send + Sync {
    fn scan_libraries(
        &self,
        steam_roots: &[PathBuf],
        extra_library_paths: &[PathBuf],
        os_name: &str,
    ) -> CoreResult<(Vec<PathBuf>, Vec<SteamAppManifest>, Vec<String>)>;
}

/// Optional online metadata & cover enrichment (gracefully degrades when offline).
#[async_trait]
pub trait SteamMetadataProvider: Send + Sync {
    async fn fetch_metadata(
        &self,
        app_id: &str,
        language: &str,
    ) -> CoreResult<Option<SteamEnrichedMetadata>>;
}
