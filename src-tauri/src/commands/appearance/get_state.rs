use gaming_core::controllers::appearance::list_extensions::get_appearance_state as run_get_state;
use gaming_core::models::appearance::AppearanceState;
use tauri::State;

use crate::error::IpcResult;
use crate::state::AppState;

#[tauri::command]
pub async fn get_appearance_state(state: State<'_, AppState>) -> IpcResult<AppearanceState> {
    run_get_state(state.extension_repo.as_ref(), state.settings_repo.as_ref())
        .await
        .map_err(Into::into)
}
