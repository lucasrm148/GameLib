use std::collections::HashMap;
use std::path::PathBuf;

use chrono::Utc;
use uuid::Uuid;

use crate::error::CoreResult;
use crate::models::access::AccessScope;
use crate::models::game::Game;
use crate::models::game_source::GameSource;
use crate::models::installation::{Installation, InstallationStatus};
use crate::models::platform::{STEAM_PLATFORM_ID, STEAM_PLATFORM_SLUG};
use crate::models::steam::LibraryScanSummary;
use crate::ports::game_repository::GameRepository;
use crate::ports::os_adapter::OsAdapter;
use crate::ports::steam_port::{SteamLibraryScanner, SteamMetadataProvider};

pub async fn scan_steam_library(
    repo: &dyn GameRepository,
    os: &dyn OsAdapter,
    scanner: &dyn SteamLibraryScanner,
    metadata_provider: Option<&dyn SteamMetadataProvider>,
    language: &str,
    scope: AccessScope,
) -> CoreResult<LibraryScanSummary> {
    let steam_roots = os.default_steam_roots();
    let mut extra_paths: Vec<PathBuf> = os.scan_drive_steam_libraries();

    let saved_paths = repo.list_custom_library_paths(STEAM_PLATFORM_SLUG).await?;
    for entry in saved_paths {
        extra_paths.push(PathBuf::from(entry.path));
    }

    let (scanned_libs, manifests, scanned_disk_ids) =
        scanner.scan_libraries(&steam_roots, &extra_paths, os.os_name())?;

    let now = Utc::now().to_rfc3339();
    let mut games_added = 0_usize;
    let mut games_updated = 0_usize;
    let mut active_by_disk: HashMap<String, Vec<String>> = HashMap::new();

    for disk_id in &scanned_disk_ids {
        active_by_disk.entry(disk_id.clone()).or_default();
    }

    for manifest in &manifests {
        let install_path = PathBuf::from(&manifest.library_path)
            .join("steamapps")
            .join("common")
            .join(&manifest.install_dir)
            .to_string_lossy()
            .to_string();

        let status = if manifest.is_installed {
            InstallationStatus::Installed
        } else {
            InstallationStatus::NotInstalled
        };

        let game = Game {
            id: Uuid::now_v7().to_string(),
            title: manifest.name.clone(),
            description: None,
            developer: None,
            publisher: None,
            release_date: None,
            genre: None,
            cover_path: None,
            banner_path: None,
            rating: None,
            is_protected: false,
            created_at: now.clone(),
            updated_at: now.clone(),
        };

        let source = GameSource {
            id: Uuid::now_v7().to_string(),
            game_id: game.id.clone(),
            platform_id: STEAM_PLATFORM_ID.to_string(),
            platform_slug: STEAM_PLATFORM_SLUG.to_string(),
            platform_name: "Steam".to_string(),
            external_id: Some(manifest.app_id.clone()),
            edition: None,
            created_at: now.clone(),
        };

        let installation = Installation {
            id: Uuid::now_v7().to_string(),
            game_source_id: source.id.clone(),
            install_path,
            executable_path: String::new(),
            launch_args: Vec::new(),
            working_dir: None,
            launch_uri: Some(format!("steam://rungameid/{}", manifest.app_id)),
            disk_id: Some(manifest.disk_id.clone()),
            status,
            last_verified_at: Some(now.clone()),
            created_at: now.clone(),
            updated_at: now.clone(),
        };

        let inserted = repo
            .upsert_steam_game(&game, &source, &installation)
            .await?;
        if inserted {
            games_added += 1;
        } else {
            games_updated += 1;
        }

        if manifest.is_installed {
            active_by_disk
                .entry(manifest.disk_id.clone())
                .or_default()
                .push(manifest.app_id.clone());
        }
    }

    let mut games_marked_missing = 0_usize;
    for (disk_id, active_apps) in &active_by_disk {
        games_marked_missing += repo
            .mark_missing_steam_installations_on_disk(disk_id, active_apps, &now)
            .await?;
    }

    let mut metadata_enriched = 0_usize;
    if let Some(provider) = metadata_provider {
        let pending = repo.list_steam_games_needing_enrichment(scope).await?;
        for (game_id, app_id) in pending {
            if let Ok(Some(meta)) = provider.fetch_metadata(&app_id, language).await {
                if repo
                    .enrich_game_metadata(&game_id, &meta, &Utc::now().to_rfc3339())
                    .await
                    .is_ok()
                {
                    metadata_enriched += 1;
                }
            }
        }
    }

    Ok(LibraryScanSummary {
        libraries_scanned: scanned_libs.len(),
        games_found: manifests.len(),
        games_added,
        games_updated,
        games_marked_missing,
        metadata_enriched,
    })
}
