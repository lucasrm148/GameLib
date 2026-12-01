# Modification Report #3 — Unified Config Menu, CSS Customization Guide Export & Dialogs/Menus Customization

**Date:** 2026-11-27  
**Milestone:** `P1 — Core Organizer`

---

## Summary of Changes

1. **Unified Settings / Config Menu (`src/features/settings/`)**:
   - Replaced separate header controls (`Language`, `Appearance`, `Steam Folders`) with a single **Settings** (`⚙`) button in `LibraryHeader.tsx` opening `ConfigModal.tsx` (`data-go-slot="config-menu"` and `data-go-slot="config-sidebar"`).
   - Organized settings into 5 sections: **General**, **Library & Sources**, **Appearance & Themes**, **Layout & Workspace**, and **Dialogs & Menus**.
2. **Commented CSS Customization Guide Export (`guide_template.rs`)**:
   - Added `export_customization_guide` backend controller + Tauri command + **Export CSS Guide** button in `Appearance & Themes`.
   - Exports a complete commented `styles.css` template (listing all `--color-*`, `--space-*`, `--radius-*`, `--font-*`, `--shadow-*` tokens and all `[data-go-slot="..."]` selectors) alongside a valid `manifest.json` into `<app_data_dir>/extensions/themes/customization-guide/`.
3. **Dedicated Dialogs & Menus Customization (`LayoutDialogSettings`)**:
   - Added `dialogs` configuration to `LayoutManifest` (`showCoverImage`, `showMetadata`, `showInstallationInfo`, `showPlayHistory`, `modalMaxWidthPx`, `modalBackdropBlurPx`).
   - Wired `Modal.tsx` (`data-go-slot="modal"`, `data-go-slot="modal-backdrop"`), `GameDetailsPanel.tsx` (`data-go-slot="details-cover"`), and `AppearanceContext.tsx` (`--layout-modal-max-width`, `--layout-modal-backdrop-blur`).

## Verification Results
- `cargo fmt --all -- --check`: Passed
- `cargo clippy --workspace --all-targets -- -D warnings`: Passed
- `cargo test --workspace`: Passed (`gaming_core`: 4, `gaming_infra`: 3, `gaming_adapters`: 2)
- `npm run check` (`biome check .`): Passed (58 files, 0 issues)
- `npm run build` (`tsc && vite build`): Passed
- `npm test` (`vitest run`): Passed (3 test files, 3 tests)
