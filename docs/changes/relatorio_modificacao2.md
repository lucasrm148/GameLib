# Modification Report #2 — Theme & Layout Engine

**Date:** 2026-11-27  
**Milestone:** `P1 — Core Organizer`

---

## Summary of Changes

Implemented the **Theme & Layout Engine** (`manifest.json` + sanitized `styles.css` + local `assets/`), declarative slot/region layouts, built-in presets, user extension discovery/import/export under `<app_data_dir>/extensions/{themes,layouts}/`, SQLite persistence in `user_settings`, stable `data-go-slot` UI hooks, and an in-app Visual Theme & Layout Editor.

### Affected Areas & Files
- **Core (`crates/core`)**:
  - Added `models/appearance.rs`, `ports/appearance_port.rs`, and `controllers/appearance/` (`css_sanitizer.rs`, `presets.rs`, `list_extensions.rs`, `set_active_appearance.rs`, `save_custom_extension.rs`, `import_extension.rs`).
  - Added `tests/appearance_test.rs` (CSS sanitizer & extension ID validation tests).
- **Infra (`crates/infra`)**:
  - Added migration [20261127000003_user_settings.sql](file:///run/media/lrmdev/projetos/exe/applist/applist/crates/infra/migrations/20261127000003_user_settings.sql).
  - Added `repositories/settings/sqlite_settings_repository.rs` and `tests/settings_repository_test.rs`.
- **Adapters (`crates/adapters`)**:
  - Added `src/extensions/{mod,theme_loader,layout_loader,exporter}.rs` and `tests/extensions_test.rs`.
- **Tauri Shell (`src-tauri`)**:
  - Updated `tauri.conf.json` (`assetProtocol.scope` includes `$APPDATA/extensions/**`).
  - Added `commands/appearance/{get_state,set_active,save_custom,import_ext,open_folder}.rs` and wired them in `state.rs` and `lib.rs`.
- **Frontend (`src/`)**:
  - Added `src/ipc/appearance.ts` and DTOs in `src/ipc/types.ts`.
  - Added `src/features/appearance/` (`AppearanceContext.tsx`, `AppearanceModal.tsx`, `AppearanceContext.test.tsx`).
  - Added `data-go-slot` attributes and layout-driven rendering across `App.tsx`, `LibraryHeader.tsx`, `GameGrid.tsx`, `GameCard.tsx`, `GameDetailsPanel.tsx`, `StatusBadge.tsx`, and `Button.tsx`.
  - Updated `en-US.json`, `pt-BR.json`, and `tokens.css`.

## Verification Results
- `cargo fmt --all -- --check`: Passed
- `cargo clippy --workspace --all-targets -- -D warnings`: Passed
- `cargo test --workspace`: Passed (`gaming_core`: 4, `gaming_infra`: 3, `gaming_adapters`: 2)
- `npm run check` (`biome check .`): Passed (55 files, 0 issues)
- `npm run build` (`tsc && vite build`): Passed
- `npm test` (`vitest run`): Passed (3 test files, 3 tests)
