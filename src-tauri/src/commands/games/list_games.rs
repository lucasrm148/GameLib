use gaming_core::controllers::games::list_games::list_games as run_list_games;
use gaming_core::models::filters::GameListFilter;
use gaming_core::models::game_summary::GameSummary;
use tauri::State;

use crate::error::IpcResult;
use crate::state::AppState;

#[tauri::command]
pub async fn list_games(
    state: State<'_, AppState>,
    filter: Option<GameListFilter>,
) -> IpcResult<Vec<GameSummary>> {
    let filter = filter.unwrap_or_default();
    run_list_games(state.game_repo.as_ref(), &filter, state.current_scope())
        .await
        .map_err(Into::into)
}
