import { invoke } from "@tauri-apps/api/core";
import type {
  AppearanceSettings,
  AppearanceState,
  LayoutManifest,
  LoadedLayout,
  LoadedTheme,
  ThemeManifest,
} from "./types";

export async function getAppearanceState(): Promise<AppearanceState> {
  return invoke<AppearanceState>("get_appearance_state");
}

export async function setActiveAppearance(
  themeId: string,
  layoutId: string,
): Promise<AppearanceSettings> {
  return invoke<AppearanceSettings>("set_active_appearance", { themeId, layoutId });
}

export async function saveCustomTheme(
  manifest: ThemeManifest,
  customCss?: string | null,
): Promise<LoadedTheme> {
  return invoke<LoadedTheme>("save_custom_theme", {
    manifest,
    customCss: customCss ?? null,
  });
}

export async function saveCustomLayout(manifest: LayoutManifest): Promise<LoadedLayout> {
  return invoke<LoadedLayout>("save_custom_layout", { manifest });
}

export async function importTheme(sourceDir: string): Promise<LoadedTheme> {
  return invoke<LoadedTheme>("import_theme", { sourceDir });
}

export async function importLayout(sourceDir: string): Promise<LoadedLayout> {
  return invoke<LoadedLayout>("import_layout", { sourceDir });
}

export async function openExtensionsFolder(): Promise<void> {
  return invoke<void>("open_extensions_folder");
}

export async function exportCustomizationGuide(): Promise<LoadedTheme> {
  return invoke<LoadedTheme>("export_customization_guide");
}
