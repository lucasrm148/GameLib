import { convertFileSrc } from "@tauri-apps/api/core";
import { createContext, useCallback, useContext, useEffect, useMemo, useState } from "react";
import * as appearanceIpc from "../../../ipc/appearance";
import type {
  AppearanceSettings,
  LayoutManifest,
  LoadedLayout,
  LoadedTheme,
  ThemeManifest,
} from "../../../ipc/types";

const DEFAULT_THEME: LoadedTheme = {
  manifest: {
    id: "dark-modern",
    name: "Dark Modern",
    version: "1.0.0",
    author: "Gaming Organization",
    description: null,
    base: "dark",
    tokens: {},
    stylesFile: null,
  },
  sanitizedCss: null,
  isBuiltin: true,
  sourcePath: null,
};

const DEFAULT_LAYOUT: LoadedLayout = {
  manifest: {
    id: "default-grid",
    name: "Default Grid",
    version: "1.0.0",
    author: "Gaming Organization",
    description: null,
    viewMode: "grid",
    cardImageMode: "cover",
    cardFields: {
      showStatus: true,
      showPlatform: true,
      showDeveloper: true,
      showGenre: true,
      showRating: true,
      showPlayButton: true,
    },
    sidebarPosition: "hidden",
    detailsPosition: "right",
    compactHeader: false,
    gridMinColumnPx: 260,
    detailsPanelWidthPx: 380,
    sidebarWidthPx: 240,
    dialogs: {
      showCoverImage: true,
      showMetadata: true,
      showInstallationInfo: true,
      showPlayHistory: true,
      modalMaxWidthPx: 620,
      modalBackdropBlurPx: 0,
    },
  },
  isBuiltin: true,
  sourcePath: null,
};

const CUSTOM_STYLE_ELEMENT_ID = "go-custom-theme-css";
const MANAGED_TOKEN_PREFIXES = ["--color-", "--space-", "--radius-", "--font-", "--shadow-"];

interface AppearanceContextValue {
  themes: LoadedTheme[];
  layouts: LoadedLayout[];
  settings: AppearanceSettings;
  activeTheme: LoadedTheme;
  activeLayout: LoadedLayout;
  extensionsRoot: string;
  previewTheme: LoadedTheme | null;
  previewLayout: LoadedLayout | null;
  setPreviewTheme: (theme: LoadedTheme | null) => void;
  setPreviewLayout: (layout: LoadedLayout | null) => void;
  reloadAppearance: () => Promise<void>;
  selectTheme: (themeId: string) => Promise<void>;
  selectLayout: (layoutId: string) => Promise<void>;
  saveCustomTheme: (manifest: ThemeManifest, customCss?: string | null) => Promise<LoadedTheme>;
  saveCustomLayout: (manifest: LayoutManifest) => Promise<LoadedLayout>;
  importTheme: (sourceDir: string) => Promise<LoadedTheme>;
  importLayout: (sourceDir: string) => Promise<LoadedLayout>;
  openExtensionsFolder: () => Promise<void>;
  exportCustomizationGuide: () => Promise<LoadedTheme>;
}

const AppearanceContext = createContext<AppearanceContextValue | null>(null);

function resolveThemeCssAssets(css: string): string {
  return css.replace(/\{\{ASSET:([^}]+)\}\}/g, (_match, rawPath: string) => {
    try {
      return convertFileSrc(rawPath);
    } catch {
      return rawPath;
    }
  });
}

function applyAppearanceToDocument(theme: LoadedTheme, layout: LoadedLayout) {
  const root = document.documentElement;
  root.setAttribute("data-go-theme", theme.manifest.id);
  root.setAttribute("data-go-theme-base", theme.manifest.base);
  root.setAttribute("data-go-layout", layout.manifest.id);

  // Clear previously applied custom tokens so switching themes resets cleanly
  for (let i = root.style.length - 1; i >= 0; i -= 1) {
    const prop = root.style.item(i);
    if (MANAGED_TOKEN_PREFIXES.some((prefix) => prop.startsWith(prefix))) {
      root.style.removeProperty(prop);
    }
  }

  for (const [token, value] of Object.entries(theme.manifest.tokens)) {
    if (MANAGED_TOKEN_PREFIXES.some((prefix) => token.startsWith(prefix))) {
      root.style.setProperty(token, value);
    }
  }

  root.style.setProperty("--layout-grid-min-col", `${layout.manifest.gridMinColumnPx}px`);
  root.style.setProperty("--layout-details-width", `${layout.manifest.detailsPanelWidthPx}px`);
  root.style.setProperty("--layout-sidebar-width", `${layout.manifest.sidebarWidthPx}px`);
  const dialogs = layout.manifest.dialogs ?? DEFAULT_LAYOUT.manifest.dialogs;
  root.style.setProperty("--layout-modal-max-width", `${dialogs.modalMaxWidthPx}px`);
  root.style.setProperty("--layout-modal-backdrop-blur", `${dialogs.modalBackdropBlurPx}px`);

  let styleEl = document.getElementById(CUSTOM_STYLE_ELEMENT_ID) as HTMLStyleElement | null;
  if (theme.sanitizedCss && theme.sanitizedCss.trim().length > 0) {
    if (!styleEl) {
      styleEl = document.createElement("style");
      styleEl.id = CUSTOM_STYLE_ELEMENT_ID;
      document.head.appendChild(styleEl);
    }
    styleEl.textContent = resolveThemeCssAssets(theme.sanitizedCss);
  } else if (styleEl) {
    styleEl.remove();
  }
}

export function AppearanceProvider({ children }: { children: React.ReactNode }) {
  const [themes, setThemes] = useState<LoadedTheme[]>([DEFAULT_THEME]);
  const [layouts, setLayouts] = useState<LoadedLayout[]>([DEFAULT_LAYOUT]);
  const [settings, setSettings] = useState<AppearanceSettings>({
    activeThemeId: "dark-modern",
    activeLayoutId: "default-grid",
  });
  const [extensionsRoot, setExtensionsRoot] = useState("");
  const [previewTheme, setPreviewTheme] = useState<LoadedTheme | null>(null);
  const [previewLayout, setPreviewLayout] = useState<LoadedLayout | null>(null);

  const reloadAppearance = useCallback(async () => {
    try {
      const state = await appearanceIpc.getAppearanceState();
      if (state.themes.length > 0) {
        setThemes(state.themes);
      }
      if (state.layouts.length > 0) {
        setLayouts(state.layouts);
      }
      setSettings(state.settings);
      setExtensionsRoot(state.extensionsRoot);
    } catch {
      // Keep built-in defaults if backend is unavailable in unit tests
    }
  }, []);

  useEffect(() => {
    void reloadAppearance();
  }, [reloadAppearance]);

  const persistedTheme = useMemo(
    () =>
      themes.find((t) => t.manifest.id === settings.activeThemeId) ?? themes[0] ?? DEFAULT_THEME,
    [themes, settings.activeThemeId],
  );

  const persistedLayout = useMemo(
    () =>
      layouts.find((l) => l.manifest.id === settings.activeLayoutId) ??
      layouts[0] ??
      DEFAULT_LAYOUT,
    [layouts, settings.activeLayoutId],
  );

  const activeTheme = previewTheme ?? persistedTheme;
  const activeLayout = previewLayout ?? persistedLayout;

  useEffect(() => {
    applyAppearanceToDocument(activeTheme, activeLayout);
  }, [activeTheme, activeLayout]);

  const selectTheme = useCallback(
    async (themeId: string) => {
      setPreviewTheme(null);
      const next = await appearanceIpc.setActiveAppearance(themeId, settings.activeLayoutId);
      setSettings(next);
    },
    [settings.activeLayoutId],
  );

  const selectLayout = useCallback(
    async (layoutId: string) => {
      setPreviewLayout(null);
      const next = await appearanceIpc.setActiveAppearance(settings.activeThemeId, layoutId);
      setSettings(next);
    },
    [settings.activeThemeId],
  );

  const saveCustomTheme = useCallback(
    async (manifest: ThemeManifest, customCss?: string | null) => {
      const saved = await appearanceIpc.saveCustomTheme(manifest, customCss);
      const next = await appearanceIpc.setActiveAppearance(
        saved.manifest.id,
        settings.activeLayoutId,
      );
      setPreviewTheme(null);
      await reloadAppearance();
      setSettings(next);
      return saved;
    },
    [settings.activeLayoutId, reloadAppearance],
  );

  const saveCustomLayout = useCallback(
    async (manifest: LayoutManifest) => {
      const saved = await appearanceIpc.saveCustomLayout(manifest);
      const next = await appearanceIpc.setActiveAppearance(
        settings.activeThemeId,
        saved.manifest.id,
      );
      setPreviewLayout(null);
      await reloadAppearance();
      setSettings(next);
      return saved;
    },
    [settings.activeThemeId, reloadAppearance],
  );

  const importTheme = useCallback(
    async (sourceDir: string) => {
      const imported = await appearanceIpc.importTheme(sourceDir);
      await reloadAppearance();
      return imported;
    },
    [reloadAppearance],
  );

  const importLayout = useCallback(
    async (sourceDir: string) => {
      const imported = await appearanceIpc.importLayout(sourceDir);
      await reloadAppearance();
      return imported;
    },
    [reloadAppearance],
  );

  const openExtensionsFolder = useCallback(async () => {
    await appearanceIpc.openExtensionsFolder();
  }, []);

  const exportCustomizationGuide = useCallback(async () => {
    const guideTheme = await appearanceIpc.exportCustomizationGuide();
    await reloadAppearance();
    return guideTheme;
  }, [reloadAppearance]);

  const value = useMemo(
    () => ({
      themes,
      layouts,
      settings,
      activeTheme,
      activeLayout,
      extensionsRoot,
      previewTheme,
      previewLayout,
      setPreviewTheme,
      setPreviewLayout,
      reloadAppearance,
      selectTheme,
      selectLayout,
      saveCustomTheme,
      saveCustomLayout,
      importTheme,
      importLayout,
      openExtensionsFolder,
      exportCustomizationGuide,
    }),
    [
      themes,
      layouts,
      settings,
      activeTheme,
      activeLayout,
      extensionsRoot,
      previewTheme,
      previewLayout,
      reloadAppearance,
      selectTheme,
      selectLayout,
      saveCustomTheme,
      saveCustomLayout,
      importTheme,
      importLayout,
      openExtensionsFolder,
      exportCustomizationGuide,
    ],
  );

  return <AppearanceContext.Provider value={value}>{children}</AppearanceContext.Provider>;
}

export function useAppearance(): AppearanceContextValue {
  const ctx = useContext(AppearanceContext);
  if (!ctx) {
    throw new Error("useAppearance must be used within an AppearanceProvider");
  }
  return ctx;
}
