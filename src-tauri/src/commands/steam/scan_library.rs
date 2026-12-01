use gaming_core::controllers::steam::scan_steam_library::scan_steam_library;
use gaming_core::models::steam::LibraryScanSummary;
use tauri::State;

use crate::error::IpcResult;
use crate::state::AppState;

/// Unified library scan entrypoint (currently scans Steam; future phases will include other enabled sources).
#[tauri::command]
pub async fn scan_library(
    state: State<'_, AppState>,
    language: Option<String>,
    enrich_metadata: Option<bool>,
) -> IpcResult<LibraryScanSummary> {
    let lang = language.unwrap_or_else(|| "en-US".to_string());
    let metadata_provider = if enrich_metadata.unwrap_or(true) {
        Some(state.steam_metadata.as_ref())
    } else {
        None
    };

    scan_steam_library(
        state.game_repo.as_ref(),
        state.os_adapter.as_ref(),
        state.steam_scanner.as_ref(),
        metadata_provider,
        &lang,
        state.current_scope(),
    )
    .await
    .map_err(Into::into)
}
