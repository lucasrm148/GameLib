import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { type TranslationKey, useI18n } from "../../../i18n/I18nContext";
import * as gamesIpc from "../../../ipc/games";
import * as steamIpc from "../../../ipc/steam";
import {
  type CreateLocalGameInput,
  type CustomLibraryPath,
  type GameDetails,
  type GameSummary,
  type InstallationStatus,
  type UpdateGameInput,
  parseIpcError,
} from "../../../ipc/types";

interface LibraryContextValue {
  games: GameSummary[];
  selectedGameId: string | null;
  selectedGame: GameDetails | null;
  search: string;
  statusFilter: InstallationStatus | "all";
  loadingList: boolean;
  loadingDetails: boolean;
  scanning: boolean;
  customSteamPaths: CustomLibraryPath[];
  error: string | null;
  notice: string | null;
  setSearch: (value: string) => void;
  setStatusFilter: (value: InstallationStatus | "all") => void;
  selectGame: (gameId: string | null) => void;
  clearError: () => void;
  clearNotice: () => void;
  refreshLibrary: () => Promise<void>;
  scanAllLibraries: (silent?: boolean) => Promise<void>;
  loadCustomSteamPaths: () => Promise<void>;
  addCustomSteamPath: (path: string) => Promise<void>;
  removeCustomSteamPath: (id: string) => Promise<void>;
  createGame: (input: CreateLocalGameInput) => Promise<void>;
  updateGame: (input: UpdateGameInput) => Promise<void>;
  deleteGame: (gameId: string) => Promise<void>;
  verifyInstallation: (installationId: string) => Promise<void>;
  launchGame: (gameId: string, installationId?: string | null) => Promise<void>;
  openInstallFolder: (installationId: string) => Promise<void>;
}

const LibraryContext = createContext<LibraryContextValue | null>(null);

export function LibraryProvider({ children }: { children: React.ReactNode }) {
  const { t, locale } = useI18n();
  const [games, setGames] = useState<GameSummary[]>([]);
  const [selectedGameId, setSelectedGameId] = useState<string | null>(null);
  const [selectedGame, setSelectedGame] = useState<GameDetails | null>(null);
  const [search, setSearch] = useState("");
  const [statusFilter, setStatusFilter] = useState<InstallationStatus | "all">("all");
  const [loadingList, setLoadingList] = useState(true);
  const [loadingDetails, setLoadingDetails] = useState(false);
  const [scanning, setScanning] = useState(false);
  const [customSteamPaths, setCustomSteamPaths] = useState<CustomLibraryPath[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const startupScanTriggered = useRef(false);

  const formatError = useCallback(
    (err: unknown): string => {
      const parsed = parseIpcError(err);
      const key = `error.${parsed.code}` as TranslationKey;
      const localized = t(key);
      if (localized !== key) {
        return `${localized} (${parsed.message})`;
      }
      return parsed.message || t("error.generic");
    },
    [t],
  );

  const refreshLibrary = useCallback(async () => {
    setLoadingList(true);
    try {
      const result = await gamesIpc.listGames({
        search: search.trim() || undefined,
        status: statusFilter === "all" ? undefined : statusFilter,
      });
      setGames(result);
    } catch (err) {
      setError(formatError(err));
    } finally {
      setLoadingList(false);
    }
  }, [search, statusFilter, formatError]);

  const loadDetails = useCallback(
    async (gameId: string) => {
      setLoadingDetails(true);
      try {
        const details = await gamesIpc.getGameDetails(gameId);
        setSelectedGame(details);
      } catch (err) {
        setError(formatError(err));
        setSelectedGame(null);
      } finally {
        setLoadingDetails(false);
      }
    },
    [formatError],
  );

  const scanAllLibraries = useCallback(
    async (silent = false) => {
      setScanning(true);
      if (!silent) {
        setError(null);
      }
      try {
        const summary = await steamIpc.scanLibrary(locale, true);
        await refreshLibrary();
        if (selectedGameId) {
          await loadDetails(selectedGameId);
        }
        if (!silent) {
          setNotice(
            t("library.scanComplete", {
              found: summary.gamesFound,
              added: summary.gamesAdded,
              updated: summary.gamesUpdated,
            }),
          );
        }
      } catch (err) {
        if (!silent) {
          setError(formatError(err));
        }
      } finally {
        setScanning(false);
      }
    },
    [locale, refreshLibrary, loadDetails, selectedGameId, formatError, t],
  );

  const loadCustomSteamPaths = useCallback(async () => {
    try {
      const paths = await steamIpc.listCustomSteamPaths();
      setCustomSteamPaths(paths);
    } catch (err) {
      setError(formatError(err));
    }
  }, [formatError]);

  const addCustomSteamPath = useCallback(
    async (path: string) => {
      setError(null);
      await steamIpc.addCustomSteamPath(path);
      await loadCustomSteamPaths();
    },
    [loadCustomSteamPaths],
  );

  const removeCustomSteamPath = useCallback(
    async (id: string) => {
      setError(null);
      await steamIpc.removeCustomSteamPath(id);
      await loadCustomSteamPaths();
    },
    [loadCustomSteamPaths],
  );

  useEffect(() => {
    void refreshLibrary();
  }, [refreshLibrary]);

  useEffect(() => {
    if (startupScanTriggered.current) {
      return;
    }
    startupScanTriggered.current = true;
    void scanAllLibraries(true);
  }, [scanAllLibraries]);

  useEffect(() => {
    if (!selectedGameId) {
      setSelectedGame(null);
      return;
    }
    void loadDetails(selectedGameId);
  }, [selectedGameId, loadDetails]);

  const createGame = useCallback(
    async (input: CreateLocalGameInput) => {
      setError(null);
      const created = await gamesIpc.createLocalGame(input);
      await refreshLibrary();
      setSelectedGameId(created.game.id);
      setSelectedGame(created);
    },
    [refreshLibrary],
  );

  const updateGame = useCallback(
    async (input: UpdateGameInput) => {
      setError(null);
      const updated = await gamesIpc.updateGame(input);
      setSelectedGame(updated);
      await refreshLibrary();
    },
    [refreshLibrary],
  );

  const deleteGame = useCallback(
    async (gameId: string) => {
      setError(null);
      try {
        await gamesIpc.deleteGame(gameId);
        if (selectedGameId === gameId) {
          setSelectedGameId(null);
          setSelectedGame(null);
        }
        await refreshLibrary();
      } catch (err) {
        setError(formatError(err));
      }
    },
    [selectedGameId, refreshLibrary, formatError],
  );

  const verifyInstallation = useCallback(
    async (installationId: string) => {
      setError(null);
      try {
        await gamesIpc.verifyInstallation(installationId);
        await refreshLibrary();
        if (selectedGameId) {
          await loadDetails(selectedGameId);
        }
      } catch (err) {
        setError(formatError(err));
      }
    },
    [selectedGameId, refreshLibrary, loadDetails, formatError],
  );

  const launchGame = useCallback(
    async (gameId: string, installationId?: string | null) => {
      setError(null);
      try {
        await gamesIpc.launchGame(gameId, installationId);
        const match = games.find((g) => g.id === gameId);
        if (match) {
          setNotice(t("game.launchedToast", { title: match.title }));
        }
        await refreshLibrary();
        if (selectedGameId === gameId) {
          await loadDetails(gameId);
        }
      } catch (err) {
        setError(formatError(err));
        await refreshLibrary();
        if (selectedGameId === gameId) {
          await loadDetails(gameId);
        }
      }
    },
    [games, selectedGameId, refreshLibrary, loadDetails, formatError, t],
  );

  const openInstallFolder = useCallback(
    async (installationId: string) => {
      setError(null);
      try {
        await gamesIpc.openInstallFolder(installationId);
      } catch (err) {
        setError(formatError(err));
      }
    },
    [formatError],
  );

  const value = useMemo(
    () => ({
      games,
      selectedGameId,
      selectedGame,
      search,
      statusFilter,
      loadingList,
      loadingDetails,
      scanning,
      customSteamPaths,
      error,
      notice,
      setSearch,
      setStatusFilter,
      selectGame: setSelectedGameId,
      clearError: () => setError(null),
      clearNotice: () => setNotice(null),
      refreshLibrary,
      scanAllLibraries,
      loadCustomSteamPaths,
      addCustomSteamPath,
      removeCustomSteamPath,
      createGame,
      updateGame,
      deleteGame,
      verifyInstallation,
      launchGame,
      openInstallFolder,
    }),
    [
      games,
      selectedGameId,
      selectedGame,
      search,
      statusFilter,
      loadingList,
      loadingDetails,
      scanning,
      customSteamPaths,
      error,
      notice,
      refreshLibrary,
      scanAllLibraries,
      loadCustomSteamPaths,
      addCustomSteamPath,
      removeCustomSteamPath,
      createGame,
      updateGame,
      deleteGame,
      verifyInstallation,
      launchGame,
      openInstallFolder,
    ],
  );

  return <LibraryContext.Provider value={value}>{children}</LibraryContext.Provider>;
}

export function useLibrary(): LibraryContextValue {
  const ctx = useContext(LibraryContext);
  if (!ctx) {
    throw new Error("useLibrary must be used within a LibraryProvider");
  }
  return ctx;
}
