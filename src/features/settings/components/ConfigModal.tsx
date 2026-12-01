import { useEffect, useState } from "react";
import { type Locale, useI18n } from "../../../i18n/I18nContext";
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
import { useAppearance } from "../../appearance";
import { useLibrary } from "../../library";
import styles from "./ConfigModal.module.css";

interface ConfigModalProps {
  onClose: () => void;
}

type ConfigSection = "general" | "sources" | "appearance" | "dialogs";
type AppearanceSubTab = "themes" | "layout";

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

export function ConfigModal({ onClose }: ConfigModalProps) {
  const { t, locale, setLocale } = useI18n();
  const {
    customSteamPaths,
    loadCustomSteamPaths,
    addCustomSteamPath,
    removeCustomSteamPath,
    scanAllLibraries,
    scanning,
  } = useLibrary();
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
    exportCustomizationGuide,
  } = useAppearance();

  const [section, setSection] = useState<ConfigSection>("general");
  const [appearanceTab, setAppearanceTab] = useState<AppearanceSubTab>("themes");
  const [error, setError] = useState<string | null>(null);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);

  // Theme Editor state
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

  // Layout & Dialogs Editor state
  const [layoutDraft, setLayoutDraft] = useState<LayoutManifest>(() => ({
    ...activeLayout.manifest,
    id: activeLayout.isBuiltin ? `${activeLayout.manifest.id}-custom` : activeLayout.manifest.id,
    name: activeLayout.isBuiltin
      ? `${activeLayout.manifest.name} Custom`
      : activeLayout.manifest.name,
  }));

  useEffect(() => {
    void loadCustomSteamPaths();
  }, [loadCustomSteamPaths]);

  const handleClose = () => {
    setPreviewTheme(null);
    setPreviewLayout(null);
    onClose();
  };

  const handleAddSteamFolder = async () => {
    setError(null);
    const selected = await pickDirectory();
    if (!selected) return;
    try {
      await addCustomSteamPath(selected);
    } catch (err) {
      setError(parseIpcError(err).message);
    }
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

  const handleExportGuide = async () => {
    setError(null);
    setStatusMessage(null);
    try {
      const exported = await exportCustomizationGuide();
      setStatusMessage(
        t("settings.guideExported", {
          path: exported.sourcePath ?? "extensions/themes/customization-guide",
        }),
      );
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
    <Modal title={t("settings.title")} onClose={handleClose}>
      <div className={styles.shell} data-go-slot="config-menu">
        <nav className={styles.sidebar} data-go-slot="config-sidebar">
          {(
            [
              ["general", "settings.section.general"],
              ["sources", "settings.section.sources"],
              ["appearance", "settings.section.themes"],
              ["dialogs", "settings.section.dialogs"],
            ] as const
          ).map(([id, labelKey]) => (
            <Button
              key={id}
              variant={section === id ? "primary" : "ghost"}
              className={styles.navButton}
              onClick={() => setSection(id)}
            >
              {t(labelKey)}
            </Button>
          ))}
        </nav>

        <div className={styles.content}>
          {error && <ErrorBanner message={error} onDismiss={() => setError(null)} />}
          {statusMessage && <span className={styles.notice}>{statusMessage}</span>}

          {section === "general" && (
            <>
              <h3 className={styles.sectionTitle}>{t("settings.section.general")}</h3>
              <label className={styles.field}>
                <span className={styles.label}>{t("app.language")}</span>
                <select
                  className={styles.select}
                  value={locale}
                  onChange={(e) => setLocale(e.target.value as Locale)}
                >
                  <option value="en-US">English (EN-US)</option>
                  <option value="pt-BR">Português (PT-BR)</option>
                </select>
              </label>
            </>
          )}

          {section === "sources" && (
            <>
              <h3 className={styles.sectionTitle}>{t("library.steamFoldersTitle")}</h3>
              {customSteamPaths.length === 0 ? (
                <p className={styles.description}>{t("library.steamFoldersEmpty")}</p>
              ) : (
                <ul className={styles.pathList}>
                  {customSteamPaths.map((entry) => (
                    <li key={entry.id} className={styles.pathItem}>
                      <span className={styles.pathText}>{entry.path}</span>
                      <Button variant="danger" onClick={() => void removeCustomSteamPath(entry.id)}>
                        {t("library.removeFolder")}
                      </Button>
                    </li>
                  ))}
                </ul>
              )}
              <div className={styles.footer}>
                <Button onClick={() => void handleAddSteamFolder()}>
                  {t("library.addFolder")}
                </Button>
                <Button
                  variant="primary"
                  disabled={scanning}
                  onClick={() => void scanAllLibraries(false)}
                >
                  {scanning ? t("library.scanning") : t("library.scan")}
                </Button>
              </div>
            </>
          )}

          {section === "appearance" && (
            <>
              <h3 className={styles.sectionTitle}>{t("settings.section.themes")}</h3>
              <div className={styles.subTabs}>
                <Button
                  variant={appearanceTab === "themes" ? "primary" : "ghost"}
                  onClick={() => setAppearanceTab("themes")}
                >
                  {t("appearance.themes")}
                </Button>
                <Button
                  variant={appearanceTab === "layout" ? "primary" : "ghost"}
                  onClick={() => setAppearanceTab("layout")}
                >
                  {t("settings.section.layout")}
                </Button>
              </div>

              {appearanceTab === "themes" && (
                <>
                  <div className={styles.toolbar}>
                    <Button onClick={() => void handleExportGuide()}>
                      {t("settings.exportGuide")}
                    </Button>
                    <Button onClick={() => void handleImportTheme()}>
                      {t("appearance.importTheme")}
                    </Button>
                    <Button onClick={() => void openExtensionsFolder()}>
                      {t("appearance.openFolder")}
                    </Button>
                    <Button onClick={() => void reloadAppearance()}>
                      {t("appearance.reload")}
                    </Button>
                  </div>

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

                  <form className={styles.form} onSubmit={handleSaveTheme}>
                    <h4 className={styles.subTitle}>{t("appearance.tab.themeEditor")}</h4>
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
                        rows={3}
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
                </>
              )}

              {appearanceTab === "layout" && (
                <>
                  <div className={styles.toolbar}>
                    <Button onClick={() => void handleImportLayout()}>
                      {t("appearance.importLayout")}
                    </Button>
                    <Button onClick={() => void reloadAppearance()}>
                      {t("appearance.reload")}
                    </Button>
                  </div>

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

                  <form className={styles.form} onSubmit={handleSaveLayout}>
                    <h4 className={styles.subTitle}>{t("appearance.tab.layoutEditor")}</h4>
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
                            setLayoutDraft((p) => ({
                              ...p,
                              viewMode: e.target.value as LayoutViewMode,
                            }))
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
                      <label className={styles.field}>
                        <span className={styles.label}>{t("appearance.field.detailsWidth")}</span>
                        <input
                          type="number"
                          min={280}
                          max={640}
                          className={styles.input}
                          value={layoutDraft.detailsPanelWidthPx}
                          onChange={(e) =>
                            setLayoutDraft((p) => ({
                              ...p,
                              detailsPanelWidthPx: Number.parseInt(e.target.value, 10) || 380,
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
                </>
              )}
            </>
          )}

          {section === "dialogs" && (
            <form className={styles.form} onSubmit={handleSaveLayout}>
              <h3 className={styles.sectionTitle}>{t("settings.section.dialogs")}</h3>
              <p className={styles.description}>{t("settings.dialogsDescription")}</p>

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

              <div className={styles.checkboxGrid}>
                {(
                  [
                    ["showCoverImage", "settings.dialogs.showCoverImage"],
                    ["showMetadata", "settings.dialogs.showMetadata"],
                    ["showInstallationInfo", "settings.dialogs.showInstallationInfo"],
                    ["showPlayHistory", "settings.dialogs.showPlayHistory"],
                  ] as const
                ).map(([fieldKey, labelKey]) => (
                  <label key={fieldKey} className={styles.checkboxLabel}>
                    <input
                      type="checkbox"
                      checked={layoutDraft.dialogs[fieldKey]}
                      onChange={(e) =>
                        setLayoutDraft((p) => ({
                          ...p,
                          dialogs: { ...p.dialogs, [fieldKey]: e.target.checked },
                        }))
                      }
                    />
                    <span>{t(labelKey)}</span>
                  </label>
                ))}
              </div>

              <div className={styles.row}>
                <label className={styles.field}>
                  <span className={styles.label}>{t("settings.dialogs.modalMaxWidth")}</span>
                  <input
                    type="number"
                    min={420}
                    max={1100}
                    className={styles.input}
                    value={layoutDraft.dialogs.modalMaxWidthPx}
                    onChange={(e) =>
                      setLayoutDraft((p) => ({
                        ...p,
                        dialogs: {
                          ...p.dialogs,
                          modalMaxWidthPx: Number.parseInt(e.target.value, 10) || 620,
                        },
                      }))
                    }
                  />
                </label>
                <label className={styles.field}>
                  <span className={styles.label}>{t("settings.dialogs.backdropBlur")}</span>
                  <input
                    type="number"
                    min={0}
                    max={20}
                    className={styles.input}
                    value={layoutDraft.dialogs.modalBackdropBlurPx}
                    onChange={(e) =>
                      setLayoutDraft((p) => ({
                        ...p,
                        dialogs: {
                          ...p.dialogs,
                          modalBackdropBlurPx: Number.parseInt(e.target.value, 10) || 0,
                        },
                      }))
                    }
                  />
                </label>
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
      </div>
    </Modal>
  );
}
