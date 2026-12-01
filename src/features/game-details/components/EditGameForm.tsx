import { useState } from "react";
import { useI18n } from "../../../i18n/I18nContext";
import { pickDirectory, pickExecutableFile } from "../../../ipc/dialogs";
import { type GameDetails, parseIpcError } from "../../../ipc/types";
import { Button } from "../../../shared/components/Button";
import { ErrorBanner } from "../../../shared/components/ErrorBanner";
import { useLibrary } from "../../library";
import styles from "./EditGameForm.module.css";

interface EditGameFormProps {
  details: GameDetails;
  onCancel: () => void;
  onSaved: () => void;
}

export function EditGameForm({ details, onCancel, onSaved }: EditGameFormProps) {
  const { t } = useI18n();
  const { updateGame } = useLibrary();
  const primaryInstallation = details.installations[0] ?? null;

  const [title, setTitle] = useState(details.game.title);
  const [developer, setDeveloper] = useState(details.game.developer ?? "");
  const [publisher, setPublisher] = useState(details.game.publisher ?? "");
  const [genre, setGenre] = useState(details.game.genre ?? "");
  const [releaseDate, setReleaseDate] = useState(details.game.releaseDate ?? "");
  const [rating, setRating] = useState(details.game.rating?.toString() ?? "");
  const [description, setDescription] = useState(details.game.description ?? "");
  const [executablePath, setExecutablePath] = useState(primaryInstallation?.executablePath ?? "");
  const [installPath, setInstallPath] = useState(primaryInstallation?.installPath ?? "");
  const [launchArgsText, setLaunchArgsText] = useState(
    primaryInstallation?.launchArgs.join(" ") ?? "",
  );
  const [saving, setSaving] = useState(false);
  const [formError, setFormError] = useState<string | null>(null);

  const handleSubmit = async (event: React.FormEvent) => {
    event.preventDefault();
    setFormError(null);
    setSaving(true);
    try {
      const parsedRating = rating.trim() ? Number.parseInt(rating, 10) : null;
      const launchArgs = launchArgsText
        .split(/\s+/)
        .map((arg) => arg.trim())
        .filter(Boolean);

      await updateGame({
        gameId: details.game.id,
        title,
        developer: developer || null,
        publisher: publisher || null,
        genre: genre || null,
        releaseDate: releaseDate || null,
        rating: Number.isNaN(parsedRating) ? null : parsedRating,
        description: description || null,
        coverPath: details.game.coverPath,
        installationId: primaryInstallation?.id ?? null,
        executablePath: primaryInstallation ? executablePath : null,
        installPath: primaryInstallation ? installPath : null,
        launchArgs: primaryInstallation ? launchArgs : null,
        workingDir: primaryInstallation?.workingDir ?? null,
      });
      onSaved();
    } catch (err) {
      setFormError(parseIpcError(err).message || t("error.generic"));
    } finally {
      setSaving(false);
    }
  };

  return (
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

      {primaryInstallation && (
        <>
          <label className={styles.field}>
            <span className={styles.label}>{t("game.field.executablePath")} *</span>
            <div className={styles.pickerRow}>
              <input
                className={styles.input}
                value={executablePath}
                onChange={(e) => setExecutablePath(e.target.value)}
                required
              />
              <Button
                onClick={async () => {
                  const next = await pickExecutableFile();
                  if (next) setExecutablePath(next);
                }}
              >
                {t("game.browse")}
              </Button>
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
              <Button
                onClick={async () => {
                  const next = await pickDirectory();
                  if (next) setInstallPath(next);
                }}
              >
                {t("game.browse")}
              </Button>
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
        </>
      )}

      <label className={styles.field}>
        <span className={styles.label}>{t("game.field.developer")}</span>
        <input
          className={styles.input}
          value={developer}
          onChange={(e) => setDeveloper(e.target.value)}
        />
      </label>

      <label className={styles.field}>
        <span className={styles.label}>{t("game.field.publisher")}</span>
        <input
          className={styles.input}
          value={publisher}
          onChange={(e) => setPublisher(e.target.value)}
        />
      </label>

      <label className={styles.field}>
        <span className={styles.label}>{t("game.field.genre")}</span>
        <input className={styles.input} value={genre} onChange={(e) => setGenre(e.target.value)} />
      </label>

      <label className={styles.field}>
        <span className={styles.label}>{t("game.field.releaseDate")}</span>
        <input
          className={styles.input}
          value={releaseDate}
          onChange={(e) => setReleaseDate(e.target.value)}
        />
      </label>

      <label className={styles.field}>
        <span className={styles.label}>{t("game.field.rating")}</span>
        <input
          type="number"
          min={0}
          max={10}
          className={styles.input}
          value={rating}
          onChange={(e) => setRating(e.target.value)}
        />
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
        <Button variant="ghost" onClick={onCancel}>
          {t("game.cancel")}
        </Button>
        <Button type="submit" variant="primary" disabled={saving}>
          {saving ? t("game.saving") : t("game.save")}
        </Button>
      </div>
    </form>
  );
}
