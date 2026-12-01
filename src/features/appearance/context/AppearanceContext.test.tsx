import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import * as appearanceIpc from "../../../ipc/appearance";
import { AppearanceProvider, useAppearance } from "./AppearanceContext";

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

function AppearanceProbe() {
  const { activeTheme, activeLayout, selectTheme } = useAppearance();
  return (
    <div>
      <span data-testid="theme">{activeTheme.manifest.id}</span>
      <span data-testid="layout">{activeLayout.manifest.id}</span>
      <button type="button" onClick={() => void selectTheme("light-clean")}>
        Use Light
      </button>
    </div>
  );
}

describe("AppearanceContext", () => {
  it("loads appearance state and applies theme tokens to documentElement", async () => {
    vi.mocked(appearanceIpc.getAppearanceState).mockResolvedValueOnce({
      themes: [
        {
          manifest: {
            id: "dark-modern",
            name: "Dark Modern",
            version: "1.0.0",
            author: "Test",
            description: null,
            base: "dark",
            tokens: { "--color-accent": "#123456" },
            stylesFile: null,
          },
          sanitizedCss: '[data-go-slot="game-card"] { border-radius: 12px; }',
          isBuiltin: true,
          sourcePath: null,
        },
        {
          manifest: {
            id: "light-clean",
            name: "Light Clean",
            version: "1.0.0",
            author: "Test",
            description: null,
            base: "light",
            tokens: { "--color-accent": "#abcdef" },
            stylesFile: null,
          },
          sanitizedCss: null,
          isBuiltin: true,
          sourcePath: null,
        },
      ],
      layouts: [
        {
          manifest: {
            id: "default-grid",
            name: "Default Grid",
            version: "1.0.0",
            author: "Test",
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
        },
      ],
      settings: { activeThemeId: "dark-modern", activeLayoutId: "default-grid" },
      extensionsRoot: "/tmp/extensions",
    });

    vi.mocked(appearanceIpc.setActiveAppearance).mockResolvedValueOnce({
      activeThemeId: "light-clean",
      activeLayoutId: "default-grid",
    });

    render(
      <AppearanceProvider>
        <AppearanceProbe />
      </AppearanceProvider>,
    );

    await waitFor(() => {
      expect(document.documentElement.style.getPropertyValue("--color-accent")).toBe("#123456");
    });

    fireEvent.click(screen.getByText("Use Light"));

    await waitFor(() => {
      expect(screen.getByTestId("theme")).toHaveTextContent("light-clean");
      expect(document.documentElement.style.getPropertyValue("--color-accent")).toBe("#abcdef");
    });
  });
});
