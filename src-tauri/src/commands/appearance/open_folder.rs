use tauri::State;

use crate::error::{IpcError, IpcResult};
use crate::state::AppState;

#[tauri::command]
pub async fn open_extensions_folder(state: State<'_, AppState>) -> IpcResult<()> {
    let root = state.extension_repo.extensions_root_dir();
    let themes = root.join("themes");
    let layouts = root.join("layouts");
    std::fs::create_dir_all(&themes).map_err(|e| IpcError {
        code: "OS_ADAPTER_ERROR".to_string(),
        message: e.to_string(),
    })?;
    std::fs::create_dir_all(&layouts).map_err(|e| IpcError {
        code: "OS_ADAPTER_ERROR".to_string(),
        message: e.to_string(),
    })?;

    state.os_adapter.open_directory(&root).map_err(Into::into)
}
