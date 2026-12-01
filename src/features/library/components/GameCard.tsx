import { convertFileSrc } from "@tauri-apps/api/core";
import { useI18n } from "../../../i18n/I18nContext";
import type { GameSummary } from "../../../ipc/types";
import { Button } from "../../../shared/components/Button";
import { StatusBadge } from "../../../shared/components/StatusBadge";
import { useAppearance } from "../../appearance";
import styles from "./GameCard.module.css";

interface GameCardProps {
  game: GameSummary;
  selected: boolean;
  onSelect: () => void;
  onLaunch: () => void;
}

export function GameCard({ game, selected, onSelect, onLaunch }: GameCardProps) {
  const { t } = useI18n();
  const { activeLayout } = useAppearance();
  const { cardFields, cardImageMode, viewMode } = activeLayout.manifest;
  const cardClass = [
    styles.card,
    viewMode === "list" ? styles.listRow : "",
    selected ? styles.selected : "",
  ]
    .filter(Boolean)
    .join(" ");

  const metaParts = [
    cardFields.showDeveloper ? game.developer : null,
    cardFields.showGenre ? game.genre : null,
    cardFields.showRating && game.rating !== null ? `${game.rating}/10` : null,
  ].filter(Boolean);

  return (
    <article
      className={cardClass}
      data-go-slot="game-card"
      data-selected={selected ? "true" : "false"}
      onClick={onSelect}
      onKeyDown={(e) => e.key === "Enter" && onSelect()}
    >
      {game.coverPath && cardImageMode !== "minimal" && viewMode !== "list" && (
        <img
          className={styles.cover}
          src={convertFileSrc(game.coverPath)}
          alt={game.title}
          loading="lazy"
        />
      )}
      <div className={styles.topRow}>
        <h3 className={styles.title}>{game.title}</h3>
        {cardFields.showStatus && <StatusBadge status={game.primaryStatus} />}
      </div>

      {metaParts.length > 0 && <div className={styles.meta}>{metaParts.join(" • ")}</div>}

      <div className={styles.footer}>
        {cardFields.showPlatform && (
          <span className={styles.platforms}>{game.platformNames.join(", ")}</span>
        )}
        {cardFields.showPlayButton && (
          <Button
            variant="primary"
            onClick={(e) => {
              e.stopPropagation();
              onLaunch();
            }}
          >
            {t("game.play")}
          </Button>
        )}
      </div>
    </article>
  );
}
