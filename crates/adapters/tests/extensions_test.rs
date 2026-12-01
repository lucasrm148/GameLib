use std::collections::BTreeMap;
use std::fs;

use gaming_adapters::extensions::FsExtensionRepository;
use gaming_core::models::appearance::{
    CardImageMode, LayoutCardFields, LayoutDialogSettings, LayoutManifest, LayoutViewMode,
    PanelPosition, ThemeBase, ThemeManifest,
};
use gaming_core::ports::appearance_port::ExtensionRepository;
use uuid::Uuid;

#[test]
fn saves_lists_and_imports_themes_and_layouts() {
    let temp_root = std::env::temp_dir().join(format!("gaming_ext_test_{}", Uuid::now_v7()));
    let repo = FsExtensionRepository::new(temp_root.clone());

    let theme_manifest = ThemeManifest {
        id: "cyber-test".into(),
        name: "Cyber Test".into(),
        version: "1.0.0".into(),
        author: "Tester".into(),
        description: Some("Test theme".into()),
        base: ThemeBase::Dark,
        tokens: BTreeMap::from([("--color-accent".into(), "#ff00aa".into())]),
        styles_file: Some("styles.css".into()),
    };

    let saved = repo
        .save_user_theme(
            &theme_manifest,
            Some(
                r#"@import url("https://evil.com/x.css");
[data-go-slot="game-card"] { border-color: var(--color-accent); }"#,
            ),
        )
        .unwrap();

    assert_eq!(saved.manifest.id, "cyber-test");
    assert!(!saved.sanitized_css.as_deref().unwrap().contains("@import"));

    let themes = repo.list_user_themes().unwrap();
    assert_eq!(themes.len(), 1);

    let layout_manifest = LayoutManifest {
        id: "wide-test".into(),
        name: "Wide Test".into(),
        version: "1.0.0".into(),
        author: "Tester".into(),
        description: None,
        view_mode: LayoutViewMode::List,
        card_image_mode: CardImageMode::Minimal,
        card_fields: LayoutCardFields::default(),
        sidebar_position: PanelPosition::Hidden,
        details_position: PanelPosition::Bottom,
        compact_header: true,
        grid_min_column_px: 280,
        details_panel_width_px: 400,
        sidebar_width_px: 240,
        dialogs: LayoutDialogSettings::default(),
    };

    repo.save_user_layout(&layout_manifest).unwrap();
    let layouts = repo.list_user_layouts().unwrap();
    assert_eq!(layouts.len(), 1);
    assert_eq!(layouts[0].manifest.details_position, PanelPosition::Bottom);

    let _ = fs::remove_dir_all(temp_root);
}
