use std::path::PathBuf;
use std::time::Duration;

use async_trait::async_trait;
use gaming_core::error::CoreResult;
use gaming_core::models::steam::SteamEnrichedMetadata;
use gaming_core::ports::steam_port::SteamMetadataProvider;
use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct SteamStoreMetadataClient {
    http: reqwest::Client,
    covers_dir: PathBuf,
}

impl SteamStoreMetadataClient {
    pub fn new(covers_dir: PathBuf) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(6))
            .build()
            .unwrap_or_default();
        Self { http, covers_dir }
    }

    async fn download_cover(&self, app_id: &str) -> Option<String> {
        let steam_covers = self.covers_dir.join("steam");
        if std::fs::create_dir_all(&steam_covers).is_err() {
            return None;
        }

        let target_path = steam_covers.join(format!("{app_id}.jpg"));
        if target_path.is_file() {
            return Some(target_path.to_string_lossy().to_string());
        }

        let urls = [
            format!(
                "https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/{app_id}/library_600x900_2x.jpg"
            ),
            format!(
                "https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/{app_id}/library_600x900.jpg"
            ),
            format!(
                "https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/{app_id}/header.jpg"
            ),
        ];

        for url in urls {
            let Ok(resp) = self.http.get(&url).send().await else {
                continue;
            };
            if !resp.status().is_success() {
                continue;
            }
            if let Ok(bytes) = resp.bytes().await {
                if !bytes.is_empty() && std::fs::write(&target_path, &bytes).is_ok() {
                    return Some(target_path.to_string_lossy().to_string());
                }
            }
        }

        None
    }
}

#[derive(Debug, Deserialize)]
struct StoreAppEntry {
    success: bool,
    data: Option<StoreAppData>,
}

#[derive(Debug, Deserialize)]
struct StoreAppData {
    short_description: Option<String>,
    developers: Option<Vec<String>>,
    publishers: Option<Vec<String>>,
    genres: Option<Vec<StoreGenre>>,
    release_date: Option<StoreReleaseDate>,
}

#[derive(Debug, Deserialize)]
struct StoreGenre {
    description: String,
}

#[derive(Debug, Deserialize)]
struct StoreReleaseDate {
    date: Option<String>,
}

#[async_trait]
impl SteamMetadataProvider for SteamStoreMetadataClient {
    async fn fetch_metadata(
        &self,
        app_id: &str,
        language: &str,
    ) -> CoreResult<Option<SteamEnrichedMetadata>> {
        let steam_lang = if language.to_lowercase().starts_with("pt") {
            "brazilian"
        } else {
            "english"
        };

        let url =
            format!("https://store.steampowered.com/api/appdetails?appids={app_id}&l={steam_lang}");

        let Ok(resp) = self.http.get(&url).send().await else {
            return Ok(None);
        };
        if !resp.status().is_success() {
            return Ok(None);
        }

        let Ok(map) = resp
            .json::<std::collections::HashMap<String, StoreAppEntry>>()
            .await
        else {
            return Ok(None);
        };

        let Some(entry) = map.get(app_id) else {
            return Ok(None);
        };
        if !entry.success {
            return Ok(None);
        }

        let cover_path = self.download_cover(app_id).await;
        let Some(data) = &entry.data else {
            return Ok(None);
        };

        Ok(Some(SteamEnrichedMetadata {
            description: data.short_description.clone(),
            developer: data.developers.as_ref().and_then(|d| d.first().cloned()),
            publisher: data.publishers.as_ref().and_then(|p| p.first().cloned()),
            genre: data
                .genres
                .as_ref()
                .and_then(|g| g.first().map(|item| item.description.clone())),
            release_date: data.release_date.as_ref().and_then(|r| r.date.clone()),
            cover_path,
            banner_path: None,
        }))
    }
}
