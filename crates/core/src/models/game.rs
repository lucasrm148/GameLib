use serde::{Deserialize, Serialize};

/// Logical identity of a game, independent of store ownership or physical installation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_date: Option<String>,
    pub genre: Option<String>,
    pub cover_path: Option<String>,
    pub banner_path: Option<String>,
    pub rating: Option<i64>,
    pub is_protected: bool,
    pub created_at: String,
    pub updated_at: String,
}
