import { render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { I18nProvider } from "../../../i18n/I18nContext";
import * as appearanceIpc from "../../../ipc/appearance";
import * as gamesIpc from "../../../ipc/games";
import * as steamIpc from "../../../ipc/steam";
import { AppearanceProvider } from "../../appearance";
import { LibraryProvider } from "../context/LibraryContext";
import { LibraryHeader } from "./LibraryHeader";

vi.mock("../../../ipc/appearance", () => ({
  getAppearanceState: vi.fn(),
  setActiveAppearance: vi.fn(),
  saveCustomTheme: vi.fn(),
  saveCustomLayout: vi.fn(),
  importTheme: vi.fn(),
  importLayout: vi.fn(),
  openExtensionsFolder: vi.fn(),
  exportCustomizationGuide: vi.fn(),
}));

vi.mock("../../../ipc/games", () => ({
  listGames: vi.fn(),
  getGameDetails: vi.fn(),
  createLocalGame: vi.fn(),
  updateGame: vi.fn(),
  deleteGame: vi.fn(),
  verifyInstallation: vi.fn(),
  openInstallFolder: vi.fn(),
  launchGame: vi.fn(),
}));

vi.mock("../../../ipc/steam", () => ({
  scanLibrary: vi.fn(),
  listCustomSteamPaths: vi.fn(),
  addCustomSteamPath: vi.fn(),
  removeCustomSteamPath: vi.fn(),
}));

describe("LibraryHeader", () => {
  it("renders title, game count, and add button", async () => {
    window.localStorage.setItem("gaming-organization.locale", "en-US");
    vi.mocked(gamesIpc.listGames).mockResolvedValue([]);
    vi.mocked(steamIpc.scanLibrary).mockResolvedValue({
      librariesScanned: 0,
      gamesFound: 0,
      gamesAdded: 0,
      gamesUpdated: 0,
      gamesMarkedMissing: 0,
      metadataEnriched: 0,
    });

    vi.mocked(appearanceIpc.getAppearanceState).mockRejectedValue(new Error("offline"));

    render(
      <I18nProvider>
        <AppearanceProvider>
          <LibraryProvider>
            <LibraryHeader onOpenAddModal={() => {}} onOpenConfigModal={() => {}} />
          </LibraryProvider>
        </AppearanceProvider>
      </I18nProvider>,
    );

    expect(screen.getByText("Gaming Organization")).toBeInTheDocument();
    await waitFor(() => {
      expect(screen.getByText("0 games")).toBeInTheDocument();
    });
    expect(screen.getByRole("button", { name: /\+ Add Game/i })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /^Scan$/i })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Settings/i })).toBeInTheDocument();
  });
});
