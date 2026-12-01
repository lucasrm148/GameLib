use gaming_core::controllers::games::get_game_details::get_game_details as run_get_game_details;
use gaming_core::models::game_details::GameDetails;
use tauri::State;

use crate::error::IpcResult;
use crate::state::AppState;

#[tauri::command]
pub async fn get_game_details(
    state: State<'_, AppState>,
    game_id: String,
) -> IpcResult<GameDetails> {
    run_get_game_details(state.game_repo.as_ref(), &game_id, state.current_scope())
        .await
        .map_err(Into::into)
}
