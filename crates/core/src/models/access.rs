use serde::{Deserialize, Serialize};

/// Central visibility policy enforced by all core queries and repositories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccessScope {
    /// Only non-protected library entries are visible.
    #[default]
    PublicOnly,
    /// Both public and protected library entries are visible (requires unlocked session).
    IncludeProtected,
}
