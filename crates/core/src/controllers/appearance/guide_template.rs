use std::collections::BTreeMap;

use crate::error::CoreResult;
use crate::models::appearance::{LoadedTheme, ThemeBase, ThemeManifest};
use crate::ports::appearance_port::ExtensionRepository;

const CUSTOMIZATION_GUIDE_CSS: &str = r#"/* ==========================================================================
   Gaming Organization — Full Theme & UI Customization Guide
   Edit this file and click "Reload" in Settings -> Appearance & Themes!
   Security note: @import, javascript:, expression(), and remote http(s) URLs
   are stripped automatically. Local assets must live in ./assets/<file>.
   ========================================================================== */

:root {
  /* --- Color Palette Tokens --- */
  --color-bg: #0f1117;
  --color-surface: #171b24;
  --color-surface-elevated: #1f2533;
  --color-surface-hover: #272f40;
  --color-border: #2c3547;
  --color-border-strong: #3d4961;

  --color-text: #eef2f8;
  --color-text-muted: #9aa5b8;
  --color-text-inverse: #0f1117;

  --color-accent: #5b8cff;
  --color-accent-hover: #749fff;
  --color-accent-subtle: rgba(91, 140, 255, 0.16);

  --color-success: #34d399;
  --color-success-subtle: rgba(52, 211, 153, 0.16);
  --color-warning: #fbbf24;
  --color-warning-subtle: rgba(251, 191, 36, 0.16);
  --color-danger: #f87171;
  --color-danger-hover: #fb8b8b;
  --color-danger-subtle: rgba(248, 113, 113, 0.16);

  /* --- Spacing & Radii --- */
  --space-xs: 4px;
  --space-sm: 8px;
  --space-md: 16px;
  --space-lg: 24px;
  --space-xl: 32px;
  --radius-sm: 6px;
  --radius-md: 10px;
  --radius-lg: 14px;
  --radius-pill: 999px;

  /* --- Typography & Shadows --- */
  --font-sans: system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
  --font-mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  --shadow-sm: 0 2px 6px rgba(0, 0, 0, 0.24);
  --shadow-md: 0 10px 30px rgba(0, 0, 0, 0.42);
}

/* --- Stable UI Slots ([data-go-slot]) --- */

/* Main Application Shell */
[data-go-slot="app-shell"] {
  /* background-image: url("./assets/wallpaper.png"); */
}

/* Top Header Bar */
[data-go-slot="header"] {
  /* border-bottom-width: 2px; */
}

/* Main Workspace & Content Area */
[data-go-slot="workspace"] {}
[data-go-slot="main-content"] {}

/* Library Views (Grid or List) */
[data-go-slot="library-grid"] {}
[data-go-slot="library-list"] {}

/* Individual Game Cards */
[data-go-slot="game-card"] {
  /* transition: transform 150ms ease; */
}
[data-go-slot="game-card"][data-selected="true"] {
  /* box-shadow: 0 0 0 2px var(--color-accent); */
}

/* Game Details Panel & Cover Image */
[data-go-slot="details-panel"] {}
[data-go-slot="details-cover"] {
  /* border-radius: var(--radius-md); */
}

/* Dialogs, Modals & Config Menu */
[data-go-slot="modal-backdrop"] {}
[data-go-slot="modal"] {}
[data-go-slot="config-menu"] {}
[data-go-slot="config-sidebar"] {}

/* Reusable Primitives */
[data-go-slot="button"] {}
[data-go-slot="status-badge"] {}
"#;

pub fn export_customization_guide(ext_repo: &dyn ExtensionRepository) -> CoreResult<LoadedTheme> {
    let manifest = ThemeManifest {
        id: "customization-guide".to_string(),
        name: "Customization Guide (Starter)".to_string(),
        version: "1.0.0".to_string(),
        author: "Gaming Organization".to_string(),
        description: Some(
            "Complete commented styles.css reference listing all supported tokens and data-go-slot hooks."
                .to_string(),
        ),
        base: ThemeBase::Dark,
        tokens: BTreeMap::new(),
        styles_file: Some("styles.css".to_string()),
    };

    ext_repo.save_user_theme(&manifest, Some(CUSTOMIZATION_GUIDE_CSS))
}
