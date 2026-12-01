use gaming_core::controllers::launcher::launch_game::launch_game as run_launch;
use gaming_core::models::play_session::PlaySession;
use tauri::State;

use crate::error::IpcResult;
use crate::state::AppState;

#[tauri::command]
pub async fn launch_game(
    state: State<'_, AppState>,
    game_id: String,
    installation_id: Option<String>,
) -> IpcResult<PlaySession> {
    run_launch(
        state.game_repo.as_ref(),
        state.os_adapter.as_ref(),
        &game_id,
        installation_id.as_deref(),
        state.current_scope(),
    )
    .await
    .map_err(Into::into)
}
