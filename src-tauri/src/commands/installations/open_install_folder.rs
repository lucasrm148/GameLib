use gaming_core::controllers::installations::open_install_folder::open_install_folder as run_open;
use tauri::State;

use crate::error::IpcResult;
use crate::state::AppState;

#[tauri::command]
pub async fn open_install_folder(
    state: State<'_, AppState>,
    installation_id: String,
) -> IpcResult<()> {
    run_open(
        state.game_repo.as_ref(),
        state.os_adapter.as_ref(),
        &installation_id,
        state.current_scope(),
    )
    .await
    .map_err(Into::into)
}
