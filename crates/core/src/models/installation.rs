use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallationStatus {
    Installed,
    NotInstalled,
    MissingFiles,
    Unknown,
    Streaming,
}

impl InstallationStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Installed => "installed",
            Self::NotInstalled => "not_installed",
            Self::MissingFiles => "missing_files",
            Self::Unknown => "unknown",
            Self::Streaming => "streaming",
        }
    }

    pub fn from_db(value: &str) -> Self {
        match value {
            "installed" => Self::Installed,
            "not_installed" => Self::NotInstalled,
            "missing_files" => Self::MissingFiles,
            "streaming" => Self::Streaming,
            _ => Self::Unknown,
        }
    }
}

/// Physical installation attached to a GameSource.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Installation {
    pub id: String,
    pub game_source_id: String,
    pub install_path: String,
    pub executable_path: String,
    pub launch_args: Vec<String>,
    pub working_dir: Option<String>,
    pub launch_uri: Option<String>,
    pub disk_id: Option<String>,
    pub status: InstallationStatus,
    pub last_verified_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}
