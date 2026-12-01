use gaming_core::controllers::installations::verify_installation::verify_installation as run_verify;
use gaming_core::models::installation::Installation;
use tauri::State;

use crate::error::IpcResult;
use crate::state::AppState;

#[tauri::command]
pub async fn verify_installation(
    state: State<'_, AppState>,
    installation_id: String,
) -> IpcResult<Installation> {
    run_verify(
        state.game_repo.as_ref(),
        state.os_adapter.as_ref(),
        &installation_id,
        state.current_scope(),
    )
    .await
    .map_err(Into::into)
}
