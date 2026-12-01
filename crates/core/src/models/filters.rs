use serde::{Deserialize, Serialize};

use crate::models::installation::InstallationStatus;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameListFilter {
    pub search: Option<String>,
    pub status: Option<InstallationStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateLocalGameInput {
    pub title: String,
    pub description: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_date: Option<String>,
    pub genre: Option<String>,
    pub cover_path: Option<String>,
    pub rating: Option<i64>,
    pub install_path: String,
    pub executable_path: String,
    #[serde(default)]
    pub launch_args: Vec<String>,
    pub working_dir: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateGameInput {
    pub game_id: String,
    pub title: String,
    pub description: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_date: Option<String>,
    pub genre: Option<String>,
    pub cover_path: Option<String>,
    pub rating: Option<i64>,
    pub installation_id: Option<String>,
    pub install_path: Option<String>,
    pub executable_path: Option<String>,
    pub launch_args: Option<Vec<String>>,
    pub working_dir: Option<String>,
}
