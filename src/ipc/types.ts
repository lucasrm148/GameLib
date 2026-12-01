import { z } from "zod";

export const installationStatusSchema = z.enum([
  "installed",
  "not_installed",
  "missing_files",
  "unknown",
  "streaming",
]);

export type InstallationStatus = z.infer<typeof installationStatusSchema>;

export const ipcErrorSchema = z.object({
  code: z.string(),
  message: z.string(),
});

export type IpcError = z.infer<typeof ipcErrorSchema>;

export interface Game {
  id: string;
  title: string;
  description: string | null;
  developer: string | null;
  publisher: string | null;
  releaseDate: string | null;
  genre: string | null;
  coverPath: string | null;
  bannerPath: string | null;
  rating: number | null;
  isProtected: boolean;
  createdAt: string;
  updatedAt: string;
}

export interface GameSource {
  id: string;
  gameId: string;
  platformId: string;
  platformSlug: string;
  platformName: string;
  externalId: string | null;
  edition: string | null;
  createdAt: string;
}

export interface Installation {
  id: string;
  gameSourceId: string;
  installPath: string;
  executablePath: string;
  launchArgs: string[];
  workingDir: string | null;
  launchUri: string | null;
  diskId: string | null;
  status: InstallationStatus;
  lastVerifiedAt: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface LibraryScanSummary {
  librariesScanned: number;
  gamesFound: number;
  gamesAdded: number;
  gamesUpdated: number;
  gamesMarkedMissing: number;
  metadataEnriched: number;
}

export interface CustomLibraryPath {
  id: string;
  platformSlug: string;
  path: string;
  diskId: string | null;
  createdAt: string;
}

export type ThemeBase = "dark" | "light";

export interface ThemeManifest {
  id: string;
  name: string;
  version: string;
  author: string;
  description: string | null;
  base: ThemeBase;
  tokens: Record<string, string>;
  stylesFile: string | null;
}

export interface LoadedTheme {
  manifest: ThemeManifest;
  sanitizedCss: string | null;
  isBuiltin: boolean;
  sourcePath: string | null;
}

export type LayoutViewMode = "grid" | "list" | "compact_grid";
export type CardImageMode = "cover" | "banner" | "minimal";
export type PanelPosition = "left" | "right" | "bottom" | "modal" | "hidden";

export interface LayoutCardFields {
  showStatus: boolean;
  showPlatform: boolean;
  showDeveloper: boolean;
  showGenre: boolean;
  showRating: boolean;
  showPlayButton: boolean;
}

export interface LayoutDialogSettings {
  showCoverImage: boolean;
  showMetadata: boolean;
  showInstallationInfo: boolean;
  showPlayHistory: boolean;
  modalMaxWidthPx: number;
  modalBackdropBlurPx: number;
}

export interface LayoutManifest {
  id: string;
  name: string;
  version: string;
  author: string;
  description: string | null;
  viewMode: LayoutViewMode;
  cardImageMode: CardImageMode;
  cardFields: LayoutCardFields;
  sidebarPosition: PanelPosition;
  detailsPosition: PanelPosition;
  compactHeader: boolean;
  gridMinColumnPx: number;
  detailsPanelWidthPx: number;
  sidebarWidthPx: number;
  dialogs: LayoutDialogSettings;
}

export interface LoadedLayout {
  manifest: LayoutManifest;
  isBuiltin: boolean;
  sourcePath: string | null;
}

export interface AppearanceSettings {
  activeThemeId: string;
  activeLayoutId: string;
}

export interface AppearanceState {
  themes: LoadedTheme[];
  layouts: LoadedLayout[];
  settings: AppearanceSettings;
  extensionsRoot: string;
}

export interface PlaySession {
  id: string;
  gameId: string;
  installationId: string | null;
  startedAt: string;
  endedAt: string | null;
  durationSeconds: number | null;
}

export interface GameSummary {
  id: string;
  title: string;
  genre: string | null;
  developer: string | null;
  coverPath: string | null;
  rating: number | null;
  primaryInstallationId: string | null;
  primaryStatus: InstallationStatus;
  platformNames: string[];
  sourceCount: number;
  lastPlayedAt: string | null;
}

export interface GameDetails {
  game: Game;
  sources: GameSource[];
  installations: Installation[];
  recentSessions: PlaySession[];
}

export interface GameListFilter {
  search?: string;
  status?: InstallationStatus;
}

export interface CreateLocalGameInput {
  title: string;
  description?: string | null;
  developer?: string | null;
  publisher?: string | null;
  releaseDate?: string | null;
  genre?: string | null;
  coverPath?: string | null;
  rating?: number | null;
  installPath: string;
  executablePath: string;
  launchArgs: string[];
  workingDir?: string | null;
}

export interface UpdateGameInput {
  gameId: string;
  title: string;
  description?: string | null;
  developer?: string | null;
  publisher?: string | null;
  releaseDate?: string | null;
  genre?: string | null;
  coverPath?: string | null;
  rating?: number | null;
  installationId?: string | null;
  installPath?: string | null;
  executablePath?: string | null;
  launchArgs?: string[] | null;
  workingDir?: string | null;
}

export function parseIpcError(err: unknown): IpcError {
  const parsed = ipcErrorSchema.safeParse(err);
  if (parsed.success) {
    return parsed.data;
  }
  if (err instanceof Error) {
    return { code: "UNKNOWN", message: err.message };
  }
  return { code: "UNKNOWN", message: String(err) };
}
