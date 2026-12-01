# Modification Report #1 — Steam Auto-Loading & Disk Identity

**Date:** 2026-11-27  
**Milestone:** `P1 — Core Organizer` (Initial Slice)

---

## Summary of Changes

Implemented automatic and on-demand Steam library discovery, persistent per-disk identification, offline-first `.acf` manifest parsing, optional Steam Store metadata & cover caching, and `steam://rungameid/{appid}` launching.

### Affected Areas & Files
- **Database (`crates/infra`)**:
  - Added migration [20261127000002_steam_and_disk_identity.sql](file:///run/media/lrmdev/projetos/exe/applist/applist/crates/infra/migrations/20261127000002_steam_and_disk_identity.sql) (`launch_uri`, `disk_id`, `library_scan_paths` table, `steam` platform seed).
  - Added `crates/infra/src/repositories/steam/{upsert,enrichment,custom_paths}.rs`.
- **Core (`crates/core`)**:
  - Added `models/steam.rs`, `ports/steam_port.rs`, and `controllers/steam/{scan_steam_library,manage_library_paths}.rs`.
  - Updated `launch_game.rs` and `verify_installation.rs` to support `launch_uri` (`steam://rungameid/{appid}`).
- **Adapters (`crates/adapters`)**:
  - Added `open_uri`, `default_steam_roots`, and `scan_drive_steam_libraries` in both `linux/` and `windows/`.
  - Added `crates/adapters/src/steam/{vdf_parser,disk_metadata,scanner,metadata_client}.rs` (including `.gaming-org-disk.json` disk identity + scan logs).
- **Tauri Shell (`src-tauri`)**:
  - Enabled `protocol-asset` for `$APPDATA/covers/**` and added `commands/steam/{scan_library,custom_paths}.rs`.
- **Frontend (`src/`)**:
  - Added `src/ipc/steam.ts`, `SteamPathsModal.tsx`, `Scan` & `Steam Folders` controls in `LibraryHeader.tsx`, cover rendering in `GameCard.tsx`, and startup non-blocking scan in `LibraryContext.tsx`.

## Verification Results
- `cargo fmt --all -- --check`: Passed
- `cargo clippy --workspace --all-targets -- -D warnings`: Passed
- `cargo test --workspace`: Passed (`gaming_core`: 2, `gaming_infra`: 2, `gaming_adapters`: 1)
- `npm run check` (`biome check .`): Passed (49 files, 0 issues)
- `npm run build` (`tsc && vite build`): Passed
- `npm test` (`vitest run`): Passed (2 test files, 2 tests)
