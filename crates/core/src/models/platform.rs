use serde::{Deserialize, Serialize};

pub const LOCAL_PLATFORM_ID: &str = "01900000-0000-7000-8000-000000000001";
pub const LOCAL_PLATFORM_SLUG: &str = "local";
pub const STEAM_PLATFORM_ID: &str = "01900000-0000-7000-8000-000000000002";
pub const STEAM_PLATFORM_SLUG: &str = "steam";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlatformKind {
    Local,
    Store,
    Emulator,
    Streaming,
}

impl PlatformKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Store => "store",
            Self::Emulator => "emulator",
            Self::Streaming => "streaming",
        }
    }

    pub fn from_db(value: &str) -> Self {
        match value {
            "store" => Self::Store,
            "emulator" => Self::Emulator,
            "streaming" => Self::Streaming,
            _ => Self::Local,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Platform {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub kind: PlatformKind,
    pub created_at: String,
}
