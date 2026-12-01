use gaming_core::controllers::appearance::guide_template::export_customization_guide as run_export_guide;
use gaming_core::models::appearance::LoadedTheme;
use tauri::State;

use crate::error::IpcResult;
use crate::state::AppState;

#[tauri::command]
pub async fn export_customization_guide(state: State<'_, AppState>) -> IpcResult<LoadedTheme> {
    run_export_guide(state.extension_repo.as_ref()).map_err(Into::into)
}
