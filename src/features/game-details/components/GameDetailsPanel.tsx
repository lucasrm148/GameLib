import { convertFileSrc } from "@tauri-apps/api/core";
import { useState } from "react";
import { useI18n } from "../../../i18n/I18nContext";
import { Button } from "../../../shared/components/Button";
import { StatusBadge } from "../../../shared/components/StatusBadge";
import { useAppearance } from "../../appearance";
import { useLibrary } from "../../library";
import { EditGameForm } from "./EditGameForm";
import styles from "./GameDetailsPanel.module.css";

export function GameDetailsPanel() {
  const { t } = useI18n();
  const { activeLayout } = useAppearance();
  const dialogs = activeLayout.manifest.dialogs;
  const {
    selectedGame,
    loadingDetails,
    launchGame,
    verifyInstallation,
    openInstallFolder,
    deleteGame,
  } = useLibrary();

  const [editingGameId, setEditingGameId] = useState<string | null>(null);
  const editing = selectedGame !== null && editingGameId === selectedGame.game.id;

  if (loadingDetails) {
    return (
      <aside className={styles.panel} data-go-slot="details-panel">
        <div className={styles.placeholder}>{t("library.loading")}</div>
      </aside>
    );
  }

  if (!selectedGame) {
    return (
      <aside className={styles.panel} data-go-slot="details-panel">
        <div className={styles.placeholder}>{t("game.selectPrompt")}</div>
      </aside>
    );
  }

  const { game, installations, recentSessions } = selectedGame;
  const primaryInstallation = installations[0] ?? null;

  const handleDelete = async () => {
    const confirmed = window.confirm(t("game.deleteConfirm", { title: game.title }));
    if (confirmed) {
      await deleteGame(game.id);
    }
  };

  return (
    <aside className={styles.panel} data-go-slot="details-panel">
      {editing ? (
        <>
          <h2 className={styles.title}>{t("game.editTitle")}</h2>
          <EditGameForm
            details={selectedGame}
            onCancel={() => setEditingGameId(null)}
            onSaved={() => setEditingGameId(null)}
          />
        </>
      ) : (
        <>
          <div className={styles.header}>
            <div className={styles.titleRow}>
              <h2 className={styles.title}>{game.title}</h2>
              {primaryInstallation && <StatusBadge status={primaryInstallation.status} />}
            </div>

            <div className={styles.actions}>
              <Button
                variant="primary"
                onClick={() => void launchGame(game.id, primaryInstallation?.id)}
                disabled={!primaryInstallation}
              >
                {t("game.play")}
              </Button>
              {primaryInstallation && (
                <>
                  <Button onClick={() => void openInstallFolder(primaryInstallation.id)}>
                    {t("game.openFolder")}
                  </Button>
                  <Button onClick={() => void verifyInstallation(primaryInstallation.id)}>
                    {t("game.verify")}
                  </Button>
                </>
              )}
              <Button onClick={() => setEditingGameId(game.id)}>{t("game.edit")}</Button>
              <Button variant="danger" onClick={() => void handleDelete()}>
                {t("game.delete")}
              </Button>
            </div>
          </div>

          {dialogs.showCoverImage && game.coverPath && (
            <img
              className={styles.cover}
              data-go-slot="details-cover"
              src={convertFileSrc(game.coverPath)}
              alt={game.title}
            />
          )}

          {game.description && <p className={styles.description}>{game.description}</p>}

          {dialogs.showMetadata && (
            <section className={styles.section}>
              <h3 className={styles.sectionTitle}>{t("game.section.metadata")}</h3>
              <div className={styles.metaGrid}>
                {game.developer && (
                  <>
                    <span className={styles.metaLabel}>{t("game.field.developer")}</span>
                    <span>{game.developer}</span>
                  </>
                )}
                {game.publisher && (
                  <>
                    <span className={styles.metaLabel}>{t("game.field.publisher")}</span>
                    <span>{game.publisher}</span>
                  </>
                )}
                {game.genre && (
                  <>
                    <span className={styles.metaLabel}>{t("game.field.genre")}</span>
                    <span>{game.genre}</span>
                  </>
                )}
                {game.releaseDate && (
                  <>
                    <span className={styles.metaLabel}>{t("game.field.releaseDate")}</span>
                    <span>{game.releaseDate}</span>
                  </>
                )}
                {game.rating !== null && (
                  <>
                    <span className={styles.metaLabel}>{t("game.field.rating")}</span>
                    <span>{game.rating}/10</span>
                  </>
                )}
              </div>
            </section>
          )}

          {dialogs.showInstallationInfo && primaryInstallation && (
            <section className={styles.section}>
              <h3 className={styles.sectionTitle}>{t("game.section.installation")}</h3>
              {primaryInstallation.executablePath && (
                <span className={styles.mono}>{primaryInstallation.executablePath}</span>
              )}
              {primaryInstallation.launchUri && (
                <span className={styles.mono}>{primaryInstallation.launchUri}</span>
              )}
              <span className={styles.mono}>{primaryInstallation.installPath}</span>
              {primaryInstallation.launchArgs.length > 0 && (
                <span className={styles.mono}>
                  Args: {primaryInstallation.launchArgs.join(" ")}
                </span>
              )}
            </section>
          )}

          {dialogs.showPlayHistory && (
            <section className={styles.section}>
              <h3 className={styles.sectionTitle}>{t("game.section.history")}</h3>
              {recentSessions.length === 0 ? (
                <span className={styles.metaLabel}>{t("game.noHistory")}</span>
              ) : (
                <ul className={styles.historyList}>
                  {recentSessions.map((session) => (
                    <li key={session.id}>{new Date(session.startedAt).toLocaleString()}</li>
                  ))}
                </ul>
              )}
            </section>
          )}
        </>
      )}
    </aside>
  );
}
