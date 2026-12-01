use gaming_core::controllers::appearance::set_active_appearance::set_active_appearance as run_set_active;
use gaming_core::models::appearance::AppearanceSettings;
use tauri::State;

use crate::error::IpcResult;
use crate::state::AppState;

#[tauri::command]
pub async fn set_active_appearance(
    state: State<'_, AppState>,
    theme_id: String,
    layout_id: String,
) -> IpcResult<AppearanceSettings> {
    run_set_active(
        state.extension_repo.as_ref(),
        state.settings_repo.as_ref(),
        theme_id,
        layout_id,
    )
    .await
    .map_err(Into::into)
}
