import { useI18n } from "../../../i18n/I18nContext";
import { Button } from "../../../shared/components/Button";
import { useAppearance } from "../../appearance";
import { useLibrary } from "../context/LibraryContext";
import { GameCard } from "./GameCard";
import styles from "./GameGrid.module.css";

interface GameGridProps {
  onOpenAddModal: () => void;
}

export function GameGrid({ onOpenAddModal }: GameGridProps) {
  const { t } = useI18n();
  const { games, selectedGameId, loadingList, search, statusFilter, selectGame, launchGame } =
    useLibrary();
  const { activeLayout } = useAppearance();
  const isList = activeLayout.manifest.viewMode === "list";

  if (loadingList && games.length === 0) {
    return <div className={styles.empty}>{t("library.loading")}</div>;
  }

  if (games.length === 0) {
    const isFiltered = search.trim().length > 0 || statusFilter !== "all";
    return (
      <div className={styles.empty}>
        <h2 className={styles.emptyTitle}>
          {isFiltered ? t("library.noResults") : t("library.emptyTitle")}
        </h2>
        {!isFiltered && (
          <>
            <p className={styles.emptyDescription}>{t("library.emptyDescription")}</p>
            <Button variant="primary" onClick={onOpenAddModal}>
              + {t("library.addGame")}
            </Button>
          </>
        )}
      </div>
    );
  }

  return (
    <div
      className={isList ? styles.list : styles.grid}
      data-go-slot={isList ? "library-list" : "library-grid"}
    >
      {games.map((game) => (
        <GameCard
          key={game.id}
          game={game}
          selected={game.id === selectedGameId}
          onSelect={() => selectGame(game.id)}
          onLaunch={() => void launchGame(game.id, game.primaryInstallationId)}
        />
      ))}
    </div>
  );
}
