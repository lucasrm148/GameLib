use gaming_core::controllers::appearance::save_custom_extension::{
    save_custom_layout as run_save_layout, save_custom_theme as run_save_theme,
};
use gaming_core::models::appearance::{LayoutManifest, LoadedLayout, LoadedTheme, ThemeManifest};
use tauri::State;

use crate::error::IpcResult;
use crate::state::AppState;

#[tauri::command]
pub async fn save_custom_theme(
    state: State<'_, AppState>,
    manifest: ThemeManifest,
    custom_css: Option<String>,
) -> IpcResult<LoadedTheme> {
    run_save_theme(state.extension_repo.as_ref(), manifest, custom_css).map_err(Into::into)
}

#[tauri::command]
pub async fn save_custom_layout(
    state: State<'_, AppState>,
    manifest: LayoutManifest,
) -> IpcResult<LoadedLayout> {
    run_save_layout(state.extension_repo.as_ref(), manifest).map_err(Into::into)
}
