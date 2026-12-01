use gaming_core::controllers::games::delete_game::delete_game as run_delete_game;
use tauri::State;

use crate::error::IpcResult;
use crate::state::AppState;

#[tauri::command]
pub async fn delete_game(state: State<'_, AppState>, game_id: String) -> IpcResult<()> {
    run_delete_game(state.game_repo.as_ref(), &game_id, state.current_scope())
        .await
        .map_err(Into::into)
}
