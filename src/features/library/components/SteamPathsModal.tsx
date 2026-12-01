import { useEffect, useState } from "react";
import { useI18n } from "../../../i18n/I18nContext";
import { pickDirectory } from "../../../ipc/dialogs";
import { parseIpcError } from "../../../ipc/types";
import { Button } from "../../../shared/components/Button";
import { ErrorBanner } from "../../../shared/components/ErrorBanner";
import { Modal } from "../../../shared/components/Modal";
import { useLibrary } from "../context/LibraryContext";
import styles from "./SteamPathsModal.module.css";

interface SteamPathsModalProps {
  onClose: () => void;
}

export function SteamPathsModal({ onClose }: SteamPathsModalProps) {
  const { t } = useI18n();
  const {
    customSteamPaths,
    loadCustomSteamPaths,
    addCustomSteamPath,
    removeCustomSteamPath,
    scanAllLibraries,
    scanning,
  } = useLibrary();
  const [modalError, setModalError] = useState<string | null>(null);

  useEffect(() => {
    void loadCustomSteamPaths();
  }, [loadCustomSteamPaths]);

  const handleAddFolder = async () => {
    setModalError(null);
    const selected = await pickDirectory();
    if (!selected) {
      return;
    }
    try {
      await addCustomSteamPath(selected);
    } catch (err) {
      setModalError(parseIpcError(err).message || t("error.generic"));
    }
  };

  return (
    <Modal title={t("library.steamFoldersTitle")} onClose={onClose}>
      <div className={styles.content}>
        {modalError && <ErrorBanner message={modalError} onDismiss={() => setModalError(null)} />}

        {customSteamPaths.length === 0 ? (
          <p className={styles.description}>{t("library.steamFoldersEmpty")}</p>
        ) : (
          <ul className={styles.list}>
            {customSteamPaths.map((entry) => (
              <li key={entry.id} className={styles.item}>
                <span className={styles.pathText}>{entry.path}</span>
                <Button variant="danger" onClick={() => void removeCustomSteamPath(entry.id)}>
                  {t("library.removeFolder")}
                </Button>
              </li>
            ))}
          </ul>
        )}

        <div className={styles.footer}>
          <Button onClick={() => void handleAddFolder()}>{t("library.addFolder")}</Button>
          <Button
            variant="primary"
            disabled={scanning}
            onClick={() => {
              void scanAllLibraries(false);
              onClose();
            }}
          >
            {scanning ? t("library.scanning") : t("library.scan")}
          </Button>
        </div>
      </div>
    </Modal>
  );
}
