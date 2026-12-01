use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeBase {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: Option<String>,
    #[serde(default)]
    pub base: ThemeBase,
    #[serde(default)]
    pub tokens: BTreeMap<String, String>,
    pub styles_file: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadedTheme {
    pub manifest: ThemeManifest,
    pub sanitized_css: Option<String>,
    pub is_builtin: bool,
    pub source_path: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayoutViewMode {
    #[default]
    Grid,
    List,
    CompactGrid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardImageMode {
    #[default]
    Cover,
    Banner,
    Minimal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PanelPosition {
    Left,
    #[default]
    Right,
    Bottom,
    Modal,
    Hidden,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutCardFields {
    pub show_status: bool,
    pub show_platform: bool,
    pub show_developer: bool,
    pub show_genre: bool,
    pub show_rating: bool,
    pub show_play_button: bool,
}

impl Default for LayoutCardFields {
    fn default() -> Self {
        Self {
            show_status: true,
            show_platform: true,
            show_developer: true,
            show_genre: true,
            show_rating: true,
            show_play_button: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutDialogSettings {
    #[serde(default = "default_true")]
    pub show_cover_image: bool,
    #[serde(default = "default_true")]
    pub show_metadata: bool,
    #[serde(default = "default_true")]
    pub show_installation_info: bool,
    #[serde(default = "default_true")]
    pub show_play_history: bool,
    #[serde(default = "default_modal_max_width")]
    pub modal_max_width_px: u16,
    #[serde(default)]
    pub modal_backdrop_blur_px: u8,
}

impl Default for LayoutDialogSettings {
    fn default() -> Self {
        Self {
            show_cover_image: true,
            show_metadata: true,
            show_installation_info: true,
            show_play_history: true,
            modal_max_width_px: default_modal_max_width(),
            modal_backdrop_blur_px: 0,
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_modal_max_width() -> u16 {
    620
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: Option<String>,
    #[serde(default)]
    pub view_mode: LayoutViewMode,
    #[serde(default)]
    pub card_image_mode: CardImageMode,
    #[serde(default)]
    pub card_fields: LayoutCardFields,
    #[serde(default = "default_sidebar_position")]
    pub sidebar_position: PanelPosition,
    #[serde(default)]
    pub details_position: PanelPosition,
    #[serde(default)]
    pub compact_header: bool,
    #[serde(default = "default_grid_min_col")]
    pub grid_min_column_px: u16,
    #[serde(default = "default_details_width")]
    pub details_panel_width_px: u16,
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width_px: u16,
    #[serde(default)]
    pub dialogs: LayoutDialogSettings,
}

fn default_sidebar_position() -> PanelPosition {
    PanelPosition::Hidden
}

fn default_grid_min_col() -> u16 {
    260
}

fn default_details_width() -> u16 {
    380
}

fn default_sidebar_width() -> u16 {
    240
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadedLayout {
    pub manifest: LayoutManifest,
    pub is_builtin: bool,
    pub source_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceSettings {
    pub active_theme_id: String,
    pub active_layout_id: String,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            active_theme_id: "dark-modern".to_string(),
            active_layout_id: "default-grid".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceState {
    pub themes: Vec<LoadedTheme>,
    pub layouts: Vec<LoadedLayout>,
    pub settings: AppearanceSettings,
    pub extensions_root: String,
}
