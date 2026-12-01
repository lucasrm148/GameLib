import { invoke } from "@tauri-apps/api/core";
import type { CustomLibraryPath, LibraryScanSummary } from "./types";

export async function scanLibrary(
  language?: string,
  enrichMetadata = true,
): Promise<LibraryScanSummary> {
  return invoke<LibraryScanSummary>("scan_library", {
    language: language ?? null,
    enrichMetadata,
  });
}

export async function listCustomSteamPaths(): Promise<CustomLibraryPath[]> {
  return invoke<CustomLibraryPath[]>("list_custom_steam_paths");
}

export async function addCustomSteamPath(path: string): Promise<CustomLibraryPath> {
  return invoke<CustomLibraryPath>("add_custom_steam_path", { path });
}

export async function removeCustomSteamPath(id: string): Promise<void> {
  return invoke<void>("remove_custom_steam_path", { id });
}
