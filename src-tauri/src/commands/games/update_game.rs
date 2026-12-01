use gaming_core::controllers::games::update_game::update_game as run_update_game;
use gaming_core::models::filters::UpdateGameInput;
use gaming_core::models::game_details::GameDetails;
use tauri::State;

use crate::error::IpcResult;
use crate::state::AppState;

#[tauri::command]
pub async fn update_game(
    state: State<'_, AppState>,
    input: UpdateGameInput,
) -> IpcResult<GameDetails> {
    run_update_game(
        state.game_repo.as_ref(),
        state.os_adapter.as_ref(),
        input,
        state.current_scope(),
    )
    .await
    .map_err(Into::into)
}
