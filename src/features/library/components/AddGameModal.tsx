import { useState } from "react";
import { useI18n } from "../../../i18n/I18nContext";
import { pickDirectory, pickExecutableFile, pickImageFile } from "../../../ipc/dialogs";
import { parseIpcError } from "../../../ipc/types";
import { Button } from "../../../shared/components/Button";
import { ErrorBanner } from "../../../shared/components/ErrorBanner";
import { Modal } from "../../../shared/components/Modal";
import { useLibrary } from "../context/LibraryContext";
import styles from "./AddGameModal.module.css";

interface AddGameModalProps {
  onClose: () => void;
}

export function AddGameModal({ onClose }: AddGameModalProps) {
  const { t } = useI18n();
  const { createGame } = useLibrary();

  const [title, setTitle] = useState("");
  const [executablePath, setExecutablePath] = useState("");
  const [installPath, setInstallPath] = useState("");
  const [launchArgsText, setLaunchArgsText] = useState("");
  const [developer, setDeveloper] = useState("");
  const [genre, setGenre] = useState("");
  const [coverPath, setCoverPath] = useState("");
  const [description, setDescription] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [formError, setFormError] = useState<string | null>(null);

  const handlePickExecutable = async () => {
    const selected = await pickExecutableFile();
    if (selected) {
      setExecutablePath(selected);
    }
  };

  const handlePickInstallDir = async () => {
    const selected = await pickDirectory();
    if (selected) {
      setInstallPath(selected);
    }
  };

  const handlePickCover = async () => {
    const selected = await pickImageFile();
    if (selected) {
      setCoverPath(selected);
    }
  };

  const handleSubmit = async (event: React.FormEvent) => {
    event.preventDefault();
    setFormError(null);
    setSubmitting(true);
    try {
      const launchArgs = launchArgsText
        .split(/\s+/)
        .map((arg) => arg.trim())
        .filter(Boolean);

      await createGame({
        title,
        executablePath,
        installPath,
        launchArgs,
        developer: developer || null,
        genre: genre || null,
        coverPath: coverPath || null,
        description: description || null,
      });
      onClose();
    } catch (err) {
      const parsed = parseIpcError(err);
      setFormError(parsed.message || t("error.generic"));
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <Modal title={t("game.addModalTitle")} onClose={onClose}>
      <form className={styles.form} onSubmit={handleSubmit}>
        {formError && <ErrorBanner message={formError} onDismiss={() => setFormError(null)} />}

        <label className={styles.field}>
          <span className={styles.label}>{t("game.field.title")} *</span>
          <input
            className={styles.input}
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            required
          />
        </label>

        <label className={styles.field}>
          <span className={styles.label}>{t("game.field.executablePath")} *</span>
          <div className={styles.pickerRow}>
            <input
              className={styles.input}
              value={executablePath}
              onChange={(e) => setExecutablePath(e.target.value)}
              required
            />
            <Button onClick={() => void handlePickExecutable()}>{t("game.browse")}</Button>
          </div>
        </label>

        <label className={styles.field}>
          <span className={styles.label}>{t("game.field.installPath")}</span>
          <div className={styles.pickerRow}>
            <input
              className={styles.input}
              value={installPath}
              onChange={(e) => setInstallPath(e.target.value)}
            />
            <Button onClick={() => void handlePickInstallDir()}>{t("game.browse")}</Button>
          </div>
        </label>

        <label className={styles.field}>
          <span className={styles.label}>{t("game.field.launchArgs")}</span>
          <input
            className={styles.input}
            value={launchArgsText}
            onChange={(e) => setLaunchArgsText(e.target.value)}
          />
        </label>

        <div className={styles.row}>
          <label className={styles.field}>
            <span className={styles.label}>{t("game.field.developer")}</span>
            <input
              className={styles.input}
              value={developer}
              onChange={(e) => setDeveloper(e.target.value)}
            />
          </label>
          <label className={styles.field}>
            <span className={styles.label}>{t("game.field.genre")}</span>
            <input
              className={styles.input}
              value={genre}
              onChange={(e) => setGenre(e.target.value)}
            />
          </label>
        </div>

        <label className={styles.field}>
          <span className={styles.label}>{t("game.field.coverPath")}</span>
          <div className={styles.pickerRow}>
            <input
              className={styles.input}
              value={coverPath}
              onChange={(e) => setCoverPath(e.target.value)}
            />
            <Button onClick={() => void handlePickCover()}>{t("game.browse")}</Button>
          </div>
        </label>

        <label className={styles.field}>
          <span className={styles.label}>{t("game.field.description")}</span>
          <textarea
            className={styles.textarea}
            rows={3}
            value={description}
            onChange={(e) => setDescription(e.target.value)}
          />
        </label>

        <div className={styles.actions}>
          <Button variant="ghost" onClick={onClose}>
            {t("game.cancel")}
          </Button>
          <Button type="submit" variant="primary" disabled={submitting}>
            {submitting ? t("game.saving") : t("game.save")}
          </Button>
        </div>
      </form>
    </Modal>
  );
}
