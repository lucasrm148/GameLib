import { useState } from "react";
import { useI18n } from "../../../i18n/I18nContext";
import { pickDirectory } from "../../../ipc/dialogs";
import {
  type CardImageMode,
  type LayoutManifest,
  type LayoutViewMode,
  type PanelPosition,
  type ThemeBase,
  type ThemeManifest,
  parseIpcError,
} from "../../../ipc/types";
import { Button } from "../../../shared/components/Button";
import { ErrorBanner } from "../../../shared/components/ErrorBanner";
import { Modal } from "../../../shared/components/Modal";
import { useAppearance } from "../context/AppearanceContext";
import styles from "./AppearanceModal.module.css";

interface AppearanceModalProps {
  onClose: () => void;
}

type TabId = "presets" | "theme-editor" | "layout-editor";

const EDITABLE_COLOR_TOKENS = [
  "--color-bg",
  "--color-surface",
  "--color-surface-elevated",
  "--color-border",
  "--color-text",
  "--color-text-muted",
  "--color-accent",
  "--color-success",
  "--color-danger",
] as const;

export function AppearanceModal({ onClose }: AppearanceModalProps) {
  const { t } = useI18n();
  const {
    themes,
    layouts,
    activeTheme,
    activeLayout,
    previewTheme,
    previewLayout,
    setPreviewTheme,
    setPreviewLayout,
    reloadAppearance,
    selectTheme,
    selectLayout,
    saveCustomTheme,
    saveCustomLayout,
    importTheme,
    importLayout,
    openExtensionsFolder,
  } = useAppearance();

  const [tab, setTab] = useState<TabId>("presets");
  const [error, setError] = useState<string | null>(null);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);

  // Theme Editor draft state
  const [themeId, setThemeId] = useState(() =>
    activeTheme.isBuiltin ? `${activeTheme.manifest.id}-custom` : activeTheme.manifest.id,
  );
  const [themeName, setThemeName] = useState(() => `${activeTheme.manifest.name} Custom`);
  const [themeAuthor, setThemeAuthor] = useState("User");
  const [themeBase, setThemeBase] = useState<ThemeBase>(activeTheme.manifest.base);
  const [themeTokens, setThemeTokens] = useState<Record<string, string>>(() => ({
    ...activeTheme.manifest.tokens,
  }));
  const [customCss, setCustomCss] = useState(activeTheme.sanitizedCss ?? "");

  // Layout Editor draft state
  const [layoutDraft, setLayoutDraft] = useState<LayoutManifest>(() => ({
    ...activeLayout.manifest,
    id: activeLayout.isBuiltin ? `${activeLayout.manifest.id}-custom` : activeLayout.manifest.id,
    name: activeLayout.isBuiltin
      ? `${activeLayout.manifest.name} Custom`
      : activeLayout.manifest.name,
  }));

  const handleClose = () => {
    setPreviewTheme(null);
    setPreviewLayout(null);
    onClose();
  };

  const buildDraftTheme = (): ThemeManifest => ({
    id: themeId.trim().toLowerCase(),
    name: themeName.trim() || themeId,
    version: "1.0.0",
    author: themeAuthor.trim() || "User",
    description: "Created with Gaming Organization Theme Editor",
    base: themeBase,
    tokens: themeTokens,
    stylesFile: customCss.trim() ? "styles.css" : null,
  });

  const handlePreviewTheme = () => {
    if (previewTheme) {
      setPreviewTheme(null);
      return;
    }
    setPreviewTheme({
      manifest: buildDraftTheme(),
      sanitizedCss: customCss.trim() || null,
      isBuiltin: false,
      sourcePath: null,
    });
  };

  const handleSaveTheme = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setStatusMessage(null);
    try {
      const saved = await saveCustomTheme(buildDraftTheme(), customCss || null);
      setStatusMessage(t("appearance.savedSuccess", { name: saved.manifest.name }));
    } catch (err) {
      setError(parseIpcError(err).message);
    }
  };

  const handlePreviewLayout = () => {
    if (previewLayout) {
      setPreviewLayout(null);
      return;
    }
    setPreviewLayout({
      manifest: layoutDraft,
      isBuiltin: false,
      sourcePath: null,
    });
  };

  const handleSaveLayout = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setStatusMessage(null);
    try {
      const saved = await saveCustomLayout(layoutDraft);
      setStatusMessage(t("appearance.savedSuccess", { name: saved.manifest.name }));
    } catch (err) {
      setError(parseIpcError(err).message);
    }
  };

  const handleImportTheme = async () => {
    setError(null);
    const dir = await pickDirectory();
    if (!dir) return;
    try {
      const imported = await importTheme(dir);
      await selectTheme(imported.manifest.id);
      setStatusMessage(t("appearance.importedSuccess", { name: imported.manifest.name }));
    } catch (err) {
      setError(parseIpcError(err).message);
    }
  };

  const handleImportLayout = async () => {
    setError(null);
    const dir = await pickDirectory();
    if (!dir) return;
    try {
      const imported = await importLayout(dir);
      await selectLayout(imported.manifest.id);
      setStatusMessage(t("appearance.importedSuccess", { name: imported.manifest.name }));
    } catch (err) {
      setError(parseIpcError(err).message);
    }
  };

  return (
    <Modal title={t("appearance.title")} onClose={handleClose}>
      <div className={styles.container}>
        {error && <ErrorBanner message={error} onDismiss={() => setError(null)} />}
        {statusMessage && <span className={styles.notice}>{statusMessage}</span>}

        <div className={styles.tabs}>
          <Button
            variant={tab === "presets" ? "primary" : "ghost"}
            onClick={() => setTab("presets")}
          >
            {t("appearance.tab.presets")}
          </Button>
          <Button
            variant={tab === "theme-editor" ? "primary" : "ghost"}
            onClick={() => setTab("theme-editor")}
          >
            {t("appearance.tab.themeEditor")}
          </Button>
          <Button
            variant={tab === "layout-editor" ? "primary" : "ghost"}
            onClick={() => setTab("layout-editor")}
          >
            {t("appearance.tab.layoutEditor")}
          </Button>
        </div>

        {tab === "presets" && (
          <>
            <div className={styles.toolbar}>
              <Button onClick={() => void handleImportTheme()}>
                {t("appearance.importTheme")}
              </Button>
              <Button onClick={() => void handleImportLayout()}>
                {t("appearance.importLayout")}
              </Button>
              <Button onClick={() => void openExtensionsFolder()}>
                {t("appearance.openFolder")}
              </Button>
              <Button onClick={() => void reloadAppearance()}>{t("appearance.reload")}</Button>
            </div>

            <div>
              <h3 className={styles.sectionTitle}>{t("appearance.themes")}</h3>
              <div className={styles.presetGrid}>
                {themes.map((item) => {
                  const isActive = item.manifest.id === activeTheme.manifest.id;
                  return (
                    <button
                      key={item.manifest.id}
                      type="button"
                      className={`${styles.presetCard} ${isActive ? styles.presetCardActive : ""}`}
                      onClick={() => void selectTheme(item.manifest.id)}
                    >
                      <span className={styles.presetName}>{item.manifest.name}</span>
                      <span className={styles.presetMeta}>
                        {item.isBuiltin ? t("appearance.builtin") : t("appearance.custom")}
                        {isActive ? ` • ${t("appearance.active")}` : ""}
                      </span>
                    </button>
                  );
                })}
              </div>
            </div>

            <div>
              <h3 className={styles.sectionTitle}>{t("appearance.layouts")}</h3>
              <div className={styles.presetGrid}>
                {layouts.map((item) => {
                  const isActive = item.manifest.id === activeLayout.manifest.id;
                  return (
                    <button
                      key={item.manifest.id}
                      type="button"
                      className={`${styles.presetCard} ${isActive ? styles.presetCardActive : ""}`}
                      onClick={() => void selectLayout(item.manifest.id)}
                    >
                      <span className={styles.presetName}>{item.manifest.name}</span>
                      <span className={styles.presetMeta}>
                        {item.isBuiltin ? t("appearance.builtin") : t("appearance.custom")}
                        {isActive ? ` • ${t("appearance.active")}` : ""}
                      </span>
                    </button>
                  );
                })}
              </div>
            </div>
          </>
        )}

        {tab === "theme-editor" && (
          <form className={styles.editorForm} onSubmit={handleSaveTheme}>
            <div className={styles.row}>
              <label className={styles.field}>
                <span className={styles.label}>{t("appearance.field.id")}</span>
                <input
                  className={styles.input}
                  value={themeId}
                  onChange={(e) => setThemeId(e.target.value)}
                  required
                />
              </label>
              <label className={styles.field}>
                <span className={styles.label}>{t("appearance.field.name")}</span>
                <input
                  className={styles.input}
                  value={themeName}
                  onChange={(e) => setThemeName(e.target.value)}
                  required
                />
              </label>
            </div>

            <div className={styles.row}>
              <label className={styles.field}>
                <span className={styles.label}>{t("appearance.field.author")}</span>
                <input
                  className={styles.input}
                  value={themeAuthor}
                  onChange={(e) => setThemeAuthor(e.target.value)}
                />
              </label>
              <label className={styles.field}>
                <span className={styles.label}>{t("appearance.field.base")}</span>
                <select
                  className={styles.select}
                  value={themeBase}
                  onChange={(e) => setThemeBase(e.target.value as ThemeBase)}
                >
                  <option value="dark">dark</option>
                  <option value="light">light</option>
                </select>
              </label>
            </div>

            <div className={styles.colorGrid}>
              {EDITABLE_COLOR_TOKENS.map((token) => (
                <label key={token} className={styles.colorItem}>
                  <span>{token.replace("--color-", "")}</span>
                  <input
                    type="color"
                    value={themeTokens[token] ?? "#5b8cff"}
                    onChange={(e) =>
                      setThemeTokens((prev) => ({ ...prev, [token]: e.target.value }))
                    }
                  />
                </label>
              ))}
            </div>

            <label className={styles.field}>
              <span className={styles.label}>{t("appearance.field.customCss")}</span>
              <textarea
                className={styles.textarea}
                rows={4}
                value={customCss}
                onChange={(e) => setCustomCss(e.target.value)}
                placeholder={'[data-go-slot="game-card"] { border-width: 2px; }'}
              />
            </label>

            <div className={styles.footer}>
              <Button onClick={handlePreviewTheme}>
                {previewTheme ? t("appearance.stopPreview") : t("appearance.preview")}
              </Button>
              <Button type="submit" variant="primary">
                {t("appearance.saveExportTheme")}
              </Button>
            </div>
          </form>
        )}

        {tab === "layout-editor" && (
          <form className={styles.editorForm} onSubmit={handleSaveLayout}>
            <div className={styles.row}>
              <label className={styles.field}>
                <span className={styles.label}>{t("appearance.field.id")}</span>
                <input
                  className={styles.input}
                  value={layoutDraft.id}
                  onChange={(e) => setLayoutDraft((p) => ({ ...p, id: e.target.value }))}
                  required
                />
              </label>
              <label className={styles.field}>
                <span className={styles.label}>{t("appearance.field.name")}</span>
                <input
                  className={styles.input}
                  value={layoutDraft.name}
                  onChange={(e) => setLayoutDraft((p) => ({ ...p, name: e.target.value }))}
                  required
                />
              </label>
            </div>

            <div className={styles.row}>
              <label className={styles.field}>
                <span className={styles.label}>{t("appearance.field.viewMode")}</span>
                <select
                  className={styles.select}
                  value={layoutDraft.viewMode}
                  onChange={(e) =>
                    setLayoutDraft((p) => ({ ...p, viewMode: e.target.value as LayoutViewMode }))
                  }
                >
                  <option value="grid">grid</option>
                  <option value="compact_grid">compact_grid</option>
                  <option value="list">list</option>
                </select>
              </label>
              <label className={styles.field}>
                <span className={styles.label}>{t("appearance.field.cardImageMode")}</span>
                <select
                  className={styles.select}
                  value={layoutDraft.cardImageMode}
                  onChange={(e) =>
                    setLayoutDraft((p) => ({
                      ...p,
                      cardImageMode: e.target.value as CardImageMode,
                    }))
                  }
                >
                  <option value="cover">cover</option>
                  <option value="banner">banner</option>
                  <option value="minimal">minimal</option>
                </select>
              </label>
            </div>

            <div className={styles.row}>
              <label className={styles.field}>
                <span className={styles.label}>{t("appearance.field.detailsPosition")}</span>
                <select
                  className={styles.select}
                  value={layoutDraft.detailsPosition}
                  onChange={(e) =>
                    setLayoutDraft((p) => ({
                      ...p,
                      detailsPosition: e.target.value as PanelPosition,
                    }))
                  }
                >
                  <option value="right">right</option>
                  <option value="bottom">bottom</option>
                  <option value="modal">modal</option>
                  <option value="hidden">hidden</option>
                </select>
              </label>
              <label className={styles.field}>
                <span className={styles.label}>{t("appearance.field.gridMinCol")}</span>
                <input
                  type="number"
                  min={160}
                  max={480}
                  className={styles.input}
                  value={layoutDraft.gridMinColumnPx}
                  onChange={(e) =>
                    setLayoutDraft((p) => ({
                      ...p,
                      gridMinColumnPx: Number.parseInt(e.target.value, 10) || 260,
                    }))
                  }
                />
              </label>
            </div>

            <div>
              <span className={styles.label}>{t("appearance.cardFields")}</span>
              <div className={styles.checkboxGrid}>
                {(
                  [
                    ["showStatus", "appearance.cardField.status"],
                    ["showPlatform", "appearance.cardField.platform"],
                    ["showDeveloper", "appearance.cardField.developer"],
                    ["showGenre", "appearance.cardField.genre"],
                    ["showRating", "appearance.cardField.rating"],
                    ["showPlayButton", "appearance.cardField.play"],
                  ] as const
                ).map(([fieldKey, labelKey]) => (
                  <label key={fieldKey} className={styles.checkboxLabel}>
                    <input
                      type="checkbox"
                      checked={layoutDraft.cardFields[fieldKey]}
                      onChange={(e) =>
                        setLayoutDraft((p) => ({
                          ...p,
                          cardFields: { ...p.cardFields, [fieldKey]: e.target.checked },
                        }))
                      }
                    />
                    <span>{t(labelKey)}</span>
                  </label>
                ))}
              </div>
            </div>

            <div className={styles.footer}>
              <Button onClick={handlePreviewLayout}>
                {previewLayout ? t("appearance.stopPreview") : t("appearance.preview")}
              </Button>
              <Button type="submit" variant="primary">
                {t("appearance.saveExportLayout")}
              </Button>
            </div>
          </form>
        )}
      </div>
    </Modal>
  );
}
