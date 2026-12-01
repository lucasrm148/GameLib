import { useI18n } from "../../../i18n/I18nContext";
import type { InstallationStatus } from "../../../ipc/types";
import { Button } from "../../../shared/components/Button";
import { useAppearance } from "../../appearance";
import { useLibrary } from "../context/LibraryContext";
import styles from "./LibraryHeader.module.css";

interface LibraryHeaderProps {
  onOpenAddModal: () => void;
  onOpenConfigModal: () => void;
}

export function LibraryHeader({ onOpenAddModal, onOpenConfigModal }: LibraryHeaderProps) {
  const { t } = useI18n();
  const { games, search, statusFilter, scanning, setSearch, setStatusFilter, scanAllLibraries } =
    useLibrary();
  const { activeLayout } = useAppearance();

  return (
    <header
      className={styles.header}
      data-go-slot="header"
      data-compact={activeLayout.manifest.compactHeader ? "true" : "false"}
    >
      <div className={styles.brand}>
        <h1 className={styles.title}>{t("app.title")}</h1>
        <span className={styles.count}>{t("library.gamesCount", { count: games.length })}</span>
      </div>

      <div className={styles.controls}>
        <input
          type="search"
          className={styles.search}
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder={t("library.searchPlaceholder")}
          aria-label={t("library.searchPlaceholder")}
        />

        <select
          className={styles.select}
          value={statusFilter}
          onChange={(e) => setStatusFilter(e.target.value as InstallationStatus | "all")}
          aria-label={t("library.filterAll")}
        >
          <option value="all">{t("library.filterAll")}</option>
          <option value="installed">{t("status.installed")}</option>
          <option value="missing_files">{t("status.missing_files")}</option>
          <option value="not_installed">{t("status.not_installed")}</option>
        </select>

        <Button disabled={scanning} onClick={() => void scanAllLibraries(false)}>
          {scanning ? t("library.scanning") : t("library.scan")}
        </Button>

        <Button variant="primary" onClick={onOpenAddModal}>
          + {t("library.addGame")}
        </Button>

        <Button onClick={onOpenConfigModal} aria-label={t("settings.button")}>
          ⚙ {t("settings.button")}
        </Button>
      </div>
    </header>
  );
}
