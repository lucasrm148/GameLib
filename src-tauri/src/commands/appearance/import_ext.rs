use gaming_core::controllers::appearance::import_extension::{
    import_layout as run_import_layout, import_theme as run_import_theme,
};
use gaming_core::models::appearance::{LoadedLayout, LoadedTheme};
use tauri::State;

use crate::error::IpcResult;
use crate::state::AppState;

#[tauri::command]
pub async fn import_theme(
    state: State<'_, AppState>,
    source_dir: String,
) -> IpcResult<LoadedTheme> {
    run_import_theme(state.extension_repo.as_ref(), &source_dir).map_err(Into::into)
}

#[tauri::command]
pub async fn import_layout(
    state: State<'_, AppState>,
    source_dir: String,
) -> IpcResult<LoadedLayout> {
    run_import_layout(state.extension_repo.as_ref(), &source_dir).map_err(Into::into)
}
