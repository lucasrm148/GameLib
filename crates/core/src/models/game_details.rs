use serde::{Deserialize, Serialize};

use crate::models::game::Game;
use crate::models::game_source::GameSource;
use crate::models::installation::Installation;
use crate::models::play_session::PlaySession;

/// Full aggregate returned for the Game Details view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDetails {
    pub game: Game,
    pub sources: Vec<GameSource>,
    pub installations: Vec<Installation>,
    pub recent_sessions: Vec<PlaySession>,
}
