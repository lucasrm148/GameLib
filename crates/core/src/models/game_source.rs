use serde::{Deserialize, Serialize};

/// Associates a logical Game with a Platform (store, emulator, or local origin).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSource {
    pub id: String,
    pub game_id: String,
    pub platform_id: String,
    pub platform_slug: String,
    pub platform_name: String,
    pub external_id: Option<String>,
    pub edition: Option<String>,
    pub created_at: String,
}
