use gaming_core::controllers::games::create_game::create_local_game as run_create_local_game;
use gaming_core::models::filters::CreateLocalGameInput;
use gaming_core::models::game_details::GameDetails;
use tauri::State;

use crate::error::IpcResult;
use crate::state::AppState;

#[tauri::command]
pub async fn create_local_game(
    state: State<'_, AppState>,
    input: CreateLocalGameInput,
) -> IpcResult<GameDetails> {
    run_create_local_game(
        state.game_repo.as_ref(),
        state.os_adapter.as_ref(),
        input,
        state.current_scope(),
    )
    .await
    .map_err(Into::into)
}
