use std::collections::BTreeMap;

use crate::models::appearance::{
    CardImageMode, LayoutCardFields, LayoutDialogSettings, LayoutManifest, LayoutViewMode,
    LoadedLayout, LoadedTheme, PanelPosition, ThemeBase, ThemeManifest,
};

pub fn builtin_themes() -> Vec<LoadedTheme> {
    vec![
        LoadedTheme {
            manifest: ThemeManifest {
                id: "dark-modern".to_string(),
                name: "Dark Modern".to_string(),
                version: "1.0.0".to_string(),
                author: "Gaming Organization".to_string(),
                description: Some("Default balanced dark theme.".to_string()),
                base: ThemeBase::Dark,
                tokens: dark_modern_tokens(),
                styles_file: None,
            },
            sanitized_css: None,
            is_builtin: true,
            source_path: None,
        },
        LoadedTheme {
            manifest: ThemeManifest {
                id: "light-clean".to_string(),
                name: "Light Clean".to_string(),
                version: "1.0.0".to_string(),
                author: "Gaming Organization".to_string(),
                description: Some("Crisp light theme for bright environments.".to_string()),
                base: ThemeBase::Light,
                tokens: light_clean_tokens(),
                styles_file: None,
            },
            sanitized_css: None,
            is_builtin: true,
            source_path: None,
        },
        LoadedTheme {
            manifest: ThemeManifest {
                id: "high-contrast".to_string(),
                name: "High Contrast".to_string(),
                version: "1.0.0".to_string(),
                author: "Gaming Organization".to_string(),
                description: Some("High-contrast accessibility dark theme.".to_string()),
                base: ThemeBase::Dark,
                tokens: high_contrast_tokens(),
                styles_file: None,
            },
            sanitized_css: None,
            is_builtin: true,
            source_path: None,
        },
    ]
}

pub fn builtin_layouts() -> Vec<LoadedLayout> {
    vec![
        LoadedLayout {
            manifest: LayoutManifest {
                id: "default-grid".to_string(),
                name: "Default Grid".to_string(),
                version: "1.0.0".to_string(),
                author: "Gaming Organization".to_string(),
                description: Some(
                    "Responsive card grid with right-side details panel.".to_string(),
                ),
                view_mode: LayoutViewMode::Grid,
                card_image_mode: CardImageMode::Cover,
                card_fields: LayoutCardFields::default(),
                sidebar_position: PanelPosition::Hidden,
                details_position: PanelPosition::Right,
                compact_header: false,
                grid_min_column_px: 260,
                details_panel_width_px: 380,
                sidebar_width_px: 240,
                dialogs: LayoutDialogSettings::default(),
            },
            is_builtin: true,
            source_path: None,
        },
        LoadedLayout {
            manifest: LayoutManifest {
                id: "compact-list".to_string(),
                name: "Compact List".to_string(),
                version: "1.0.0".to_string(),
                author: "Gaming Organization".to_string(),
                description: Some("Dense horizontal list for large collections.".to_string()),
                view_mode: LayoutViewMode::List,
                card_image_mode: CardImageMode::Minimal,
                card_fields: LayoutCardFields {
                    show_status: true,
                    show_platform: true,
                    show_developer: true,
                    show_genre: false,
                    show_rating: false,
                    show_play_button: true,
                },
                sidebar_position: PanelPosition::Hidden,
                details_position: PanelPosition::Right,
                compact_header: true,
                grid_min_column_px: 220,
                details_panel_width_px: 360,
                sidebar_width_px: 220,
                dialogs: LayoutDialogSettings::default(),
            },
            is_builtin: true,
            source_path: None,
        },
        LoadedLayout {
            manifest: LayoutManifest {
                id: "cover-showcase".to_string(),
                name: "Cover Showcase".to_string(),
                version: "1.0.0".to_string(),
                author: "Gaming Organization".to_string(),
                description: Some("Wide cover-focused grid with modal details.".to_string()),
                view_mode: LayoutViewMode::CompactGrid,
                card_image_mode: CardImageMode::Cover,
                card_fields: LayoutCardFields {
                    show_status: true,
                    show_platform: false,
                    show_developer: false,
                    show_genre: false,
                    show_rating: true,
                    show_play_button: true,
                },
                sidebar_position: PanelPosition::Hidden,
                details_position: PanelPosition::Modal,
                compact_header: false,
                grid_min_column_px: 210,
                details_panel_width_px: 420,
                sidebar_width_px: 240,
                dialogs: LayoutDialogSettings::default(),
            },
            is_builtin: true,
            source_path: None,
        },
    ]
}

fn dark_modern_tokens() -> BTreeMap<String, String> {
    BTreeMap::from([
        ("--color-bg".into(), "#0f1117".into()),
        ("--color-surface".into(), "#171b24".into()),
        ("--color-surface-elevated".into(), "#1f2533".into()),
        ("--color-surface-hover".into(), "#272f40".into()),
        ("--color-border".into(), "#2c3547".into()),
        ("--color-border-strong".into(), "#3d4961".into()),
        ("--color-text".into(), "#eef2f8".into()),
        ("--color-text-muted".into(), "#9aa5b8".into()),
        ("--color-text-inverse".into(), "#0f1117".into()),
        ("--color-accent".into(), "#5b8cff".into()),
        ("--color-accent-hover".into(), "#749fff".into()),
        ("--color-success".into(), "#34d399".into()),
        ("--color-warning".into(), "#fbbf24".into()),
        ("--color-danger".into(), "#f87171".into()),
        ("--radius-sm".into(), "6px".into()),
        ("--radius-md".into(), "10px".into()),
        ("--radius-lg".into(), "14px".into()),
    ])
}

fn light_clean_tokens() -> BTreeMap<String, String> {
    BTreeMap::from([
        ("--color-bg".into(), "#f3f5f9".into()),
        ("--color-surface".into(), "#ffffff".into()),
        ("--color-surface-elevated".into(), "#f8fafc".into()),
        ("--color-surface-hover".into(), "#eef2f7".into()),
        ("--color-border".into(), "#d8e0ec".into()),
        ("--color-border-strong".into(), "#b8c4d8".into()),
        ("--color-text".into(), "#141a26".into()),
        ("--color-text-muted".into(), "#526078".into()),
        ("--color-text-inverse".into(), "#ffffff".into()),
        ("--color-accent".into(), "#2563eb".into()),
        ("--color-accent-hover".into(), "#1d4ed8".into()),
        ("--color-success".into(), "#059669".into()),
        ("--color-warning".into(), "#d97706".into()),
        ("--color-danger".into(), "#dc2626".into()),
        ("--radius-sm".into(), "6px".into()),
        ("--radius-md".into(), "10px".into()),
        ("--radius-lg".into(), "14px".into()),
    ])
}

fn high_contrast_tokens() -> BTreeMap<String, String> {
    BTreeMap::from([
        ("--color-bg".into(), "#000000".into()),
        ("--color-surface".into(), "#0a0a0a".into()),
        ("--color-surface-elevated".into(), "#141414".into()),
        ("--color-surface-hover".into(), "#1f1f1f".into()),
        ("--color-border".into(), "#6e7681".into()),
        ("--color-border-strong".into(), "#ffffff".into()),
        ("--color-text".into(), "#ffffff".into()),
        ("--color-text-muted".into(), "#d0d7de".into()),
        ("--color-text-inverse".into(), "#000000".into()),
        ("--color-accent".into(), "#ffd60a".into()),
        ("--color-accent-hover".into(), "#ffe55c".into()),
        ("--color-success".into(), "#00f59b".into()),
        ("--color-warning".into(), "#ffb703".into()),
        ("--color-danger".into(), "#ff4d6d".into()),
        ("--radius-sm".into(), "4px".into()),
        ("--radius-md".into(), "6px".into()),
        ("--radius-lg".into(), "8px".into()),
    ])
}
