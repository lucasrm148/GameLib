use gaming_core::controllers::steam::manage_library_paths::{
    add_custom_steam_path as run_add, list_custom_steam_paths as run_list,
    remove_custom_steam_path as run_remove,
};
use gaming_core::models::steam::CustomLibraryPath;
use tauri::State;

use crate::error::IpcResult;
use crate::state::AppState;

#[tauri::command]
pub async fn list_custom_steam_paths(
    state: State<'_, AppState>,
) -> IpcResult<Vec<CustomLibraryPath>> {
    run_list(state.game_repo.as_ref()).await.map_err(Into::into)
}

#[tauri::command]
pub async fn add_custom_steam_path(
    state: State<'_, AppState>,
    path: String,
) -> IpcResult<CustomLibraryPath> {
    run_add(state.game_repo.as_ref(), state.os_adapter.as_ref(), path)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn remove_custom_steam_path(state: State<'_, AppState>, id: String) -> IpcResult<()> {
    run_remove(state.game_repo.as_ref(), &id)
        .await
        .map_err(Into::into)
}
