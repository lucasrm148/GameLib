pub mod exporter;
pub mod layout_loader;
pub mod theme_loader;

use std::path::{Path, PathBuf};

use gaming_core::error::CoreResult;
use gaming_core::models::appearance::{LayoutManifest, LoadedLayout, LoadedTheme, ThemeManifest};
use gaming_core::ports::appearance_port::ExtensionRepository;

#[derive(Debug, Clone)]
pub struct FsExtensionRepository {
    extensions_root: PathBuf,
}

impl FsExtensionRepository {
    pub fn new(extensions_root: PathBuf) -> Self {
        Self { extensions_root }
    }

    fn themes_dir(&self) -> PathBuf {
        self.extensions_root.join("themes")
    }

    fn layouts_dir(&self) -> PathBuf {
        self.extensions_root.join("layouts")
    }
}

impl ExtensionRepository for FsExtensionRepository {
    fn extensions_root_dir(&self) -> PathBuf {
        self.extensions_root.clone()
    }

    fn list_user_themes(&self) -> CoreResult<Vec<LoadedTheme>> {
        theme_loader::load_themes_from_dir(&self.themes_dir())
    }

    fn list_user_layouts(&self) -> CoreResult<Vec<LoadedLayout>> {
        layout_loader::load_layouts_from_dir(&self.layouts_dir())
    }

    fn save_user_theme(
        &self,
        manifest: &ThemeManifest,
        custom_css: Option<&str>,
    ) -> CoreResult<LoadedTheme> {
        exporter::save_theme(&self.themes_dir(), manifest, custom_css)
    }

    fn save_user_layout(&self, manifest: &LayoutManifest) -> CoreResult<LoadedLayout> {
        exporter::save_layout(&self.layouts_dir(), manifest)
    }

    fn import_theme_from_dir(&self, source_dir: &Path) -> CoreResult<LoadedTheme> {
        exporter::import_theme(&self.themes_dir(), source_dir)
    }

    fn import_layout_from_dir(&self, source_dir: &Path) -> CoreResult<LoadedLayout> {
        exporter::import_layout(&self.layouts_dir(), source_dir)
    }
}
