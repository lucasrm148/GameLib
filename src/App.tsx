import { useState } from "react";
import styles from "./App.module.css";
import { AppearanceProvider, useAppearance } from "./features/appearance";
import { GameDetailsPanel } from "./features/game-details";
import {
  AddGameModal,
  GameGrid,
  LibraryHeader,
  LibraryProvider,
  useLibrary,
} from "./features/library";
import { ConfigModal } from "./features/settings";
import { I18nProvider, useI18n } from "./i18n/I18nContext";
import { ErrorBanner } from "./shared/components/ErrorBanner";
import { Modal } from "./shared/components/Modal";

function AppShell() {
  const { t } = useI18n();
  const [addModalOpen, setAddModalOpen] = useState(false);
  const [configOpen, setConfigOpen] = useState(false);
  const { error, notice, clearError, clearNotice, selectedGame, selectGame } = useLibrary();
  const { activeLayout } = useAppearance();

  const detailsPosition = activeLayout.manifest.detailsPosition;
  const workspaceClass =
    detailsPosition === "right"
      ? styles.workspaceRight
      : detailsPosition === "bottom"
        ? styles.workspaceBottom
        : styles.workspaceSingle;

  return (
    <div className={styles.layout} data-go-slot="app-shell">
      <LibraryHeader
        onOpenAddModal={() => setAddModalOpen(true)}
        onOpenConfigModal={() => setConfigOpen(true)}
      />

      {(error || notice) && (
        <div className={styles.banners}>
          {error && <ErrorBanner message={error} onDismiss={clearError} />}
          {notice && (
            <output className={styles.notice}>
              <span>{notice}</span>
              <button
                type="button"
                className={styles.dismiss}
                onClick={clearNotice}
                aria-label="Dismiss"
              >
                ×
              </button>
            </output>
          )}
        </div>
      )}

      <div className={workspaceClass} data-go-slot="workspace">
        <main className={styles.main} data-go-slot="main-content">
          <GameGrid onOpenAddModal={() => setAddModalOpen(true)} />
        </main>
        {(detailsPosition === "right" || detailsPosition === "bottom") && <GameDetailsPanel />}
      </div>

      {detailsPosition === "modal" && selectedGame && (
        <Modal title={selectedGame.game.title || t("app.title")} onClose={() => selectGame(null)}>
          <GameDetailsPanel />
        </Modal>
      )}

      {addModalOpen && <AddGameModal onClose={() => setAddModalOpen(false)} />}
      {configOpen && <ConfigModal onClose={() => setConfigOpen(false)} />}
    </div>
  );
}

export default function App() {
  return (
    <I18nProvider>
      <AppearanceProvider>
        <LibraryProvider>
          <AppShell />
        </LibraryProvider>
      </AppearanceProvider>
    </I18nProvider>
  );
}
