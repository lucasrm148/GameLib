use std::path::{Path, PathBuf};

use async_trait::async_trait;

use crate::error::CoreResult;
use crate::models::appearance::{
    AppearanceSettings, LayoutManifest, LoadedLayout, LoadedTheme, ThemeManifest,
};

pub trait ExtensionRepository: Send + Sync {
    fn extensions_root_dir(&self) -> PathBuf;

    fn list_user_themes(&self) -> CoreResult<Vec<LoadedTheme>>;

    fn list_user_layouts(&self) -> CoreResult<Vec<LoadedLayout>>;

    fn save_user_theme(
        &self,
        manifest: &ThemeManifest,
        custom_css: Option<&str>,
    ) -> CoreResult<LoadedTheme>;

    fn save_user_layout(&self, manifest: &LayoutManifest) -> CoreResult<LoadedLayout>;

    fn import_theme_from_dir(&self, source_dir: &Path) -> CoreResult<LoadedTheme>;

    fn import_layout_from_dir(&self, source_dir: &Path) -> CoreResult<LoadedLayout>;
}

#[async_trait]
pub trait SettingsRepository: Send + Sync {
    async fn get_appearance_settings(&self) -> CoreResult<AppearanceSettings>;

    async fn save_appearance_settings(&self, settings: &AppearanceSettings) -> CoreResult<()>;
}
