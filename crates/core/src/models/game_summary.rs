use serde::{Deserialize, Serialize};

use crate::models::installation::InstallationStatus;

/// Lightweight projection for the library list/grid view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSummary {
    pub id: String,
    pub title: String,
    pub genre: Option<String>,
    pub developer: Option<String>,
    pub cover_path: Option<String>,
    pub rating: Option<i64>,
    pub primary_installation_id: Option<String>,
    pub primary_status: InstallationStatus,
    pub platform_names: Vec<String>,
    pub source_count: usize,
    pub last_played_at: Option<String>,
}
