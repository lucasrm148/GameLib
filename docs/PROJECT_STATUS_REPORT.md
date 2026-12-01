# Gaming Organization — Project Status Report

**Date:** 2026-12-01  
**Current Phase:** **P0 (Foundation) Completed — P1 (Core Organizer) In Progress**  
**Latest Modification:** [relatorio_modificacao5.md](file:///run/media/lrmdev/projetos/exe/applist/applist/docs/changes/relatorio_modificacao5.md)  
**Project Epic:** [PROJECT_EPIC.md](file:///run/media/lrmdev/projetos/exe/applist/applist/docs/PROJECT_EPIC.md)

---

## 1. Executive Summary

The **Gaming Organization** project has completed its **P0 — Foundation** milestone. The legacy `applist` prototype was replaced by a modular, local-first **Tauri 2 + React 19 + TypeScript + Rust + SQLite** desktop architecture designed for **Windows and Linux**.

All automated quality gates (`rustfmt`, `clippy`, `cargo test`, `biome check`, `tsc` + `vite build`, and `vitest`) are passing.

---

## 2. Roadmap Progress

| Phase | Scope | Status |
| :--- | :--- | :--- |
| **P0 — Foundation** | Cargo Workspace, SQLite + `sqlx` migrations, `gaming_core` domain/ports/controllers, OS adapters (`linux/` & `windows/`), thin Tauri 2 IPC shell, React library & details UI, i18n (`en-US`/`pt-BR`) | **Completed** |
| **P1 — Core Organizer** | Steam auto-loading & disk identity (Done); Theme & Layout Engine + Visual Editor (Done); Emulator Manager, collections/smart filters, Protected Library unlock flow, local save management (Pending) | **In Progress** |
| **P2 — Integrations & Sync** | Google Drive OAuth 2.0 + Sync Engine, conflict resolution, Epic & GOG integrations, statistics | **Not Started** |
| **P3 — Extensibility** | Sandboxed Plugin Manager, internal plugin APIs, permission model, external theme/layout distribution | **Not Started** |
| **P4 — AI & MCP** | Local STDIO MCP Server consuming `crates/core`, permission levels, Protected Library enforcement, audit log | **Not Started** |
| **P5 — Stabilization & Distribution** | Cross-platform regression/performance testing, backup/recovery, packaging & updates | **Not Started** |

---

## 3. What Is Currently Implemented (P0)

### 3.1 Backend Architecture (Rust Cargo Workspace)
- **`crates/core` (`gaming_core`)**: Framework-agnostic domain and application layer with zero dependencies on `tauri`, `sqlx`, or OS-specific crates.
  - **Models (`src/models/`)**: `Game`, `Platform`, `GameSource`, `Installation` (`InstallationStatus`), `PlaySession`, `GameSummary`, `GameDetails`, `AccessScope` (`PublicOnly` | `IncludeProtected`), and input/filter DTOs.
  - **Ports (`src/ports/`)**: `GameRepository` and `OsAdapter` traits.
  - **Controllers (`src/controllers/`)**: Single-responsibility action modules under `games/` (`create_game`, `list_games`, `get_game_details`, `update_game`, `delete_game`), `installations/` (`verify_installation`, `open_install_folder`), and `launcher/` (`launch_game`).
- **`crates/infra` (`gaming_infra`)**:
  - **SQLite Migration (`migrations/20261126000001_init_p0_schema.sql`)**: `platforms` (seeded with `local`), `games`, `game_sources`, `installations`, and `play_sessions` using UUID v7 `TEXT` primary keys, `is_protected` flags, and `PRAGMA foreign_keys = ON`.
  - **Repositories (`src/repositories/`)**: `SqliteGameRepository` split into `games/`, `installations/`, and `sessions/`, enforcing `AccessScope` on all queries.
- **`crates/adapters` (`gaming_adapters`)**:
  - Separate platform directories (`src/linux/` and `src/windows/`), each split by interaction type (`filesystem.rs`, `directories.rs`, `process.rs`) with direct argument-vector process launching (no shell string concatenation).
- **`src-tauri` (`gaming_organization`)**:
  - Thin Tauri 2 shell initializing SQLite in `app_data_dir()` (`gaming_organization.db`), `AppState`, `tauri-plugin-dialog`, `tauri-plugin-opener`, `IpcError` mapping, and 8 IPC commands under `src/commands/{games,installations,launcher}/`.

### 3.2 Frontend Architecture (`src/`)
- **Theming (`src/themes/`)**: `tokens.css` (semantic CSS Custom Properties) and `global.css`.
- **i18n (`src/i18n/`)**: `I18nContext` with `en-US.json` and `pt-BR.json` dictionaries and persisted locale preference.
- **IPC Layer (`src/ipc/`)**: Manual TypeScript DTOs, `invoke()` wrappers (`games.ts`), native file/folder pickers (`dialogs.ts`), and Zod error parsing (`types.ts`).
- **Features (`src/features/`)**:
  - `library/`: `LibraryContext`, `LibraryHeader` (search, status filter, language switcher, Add Game button), `GameGrid`, `GameCard`, `AddGameModal`.
  - `game-details/`: `GameDetailsPanel` (Play, Open Folder, Verify Installation, Edit, Delete, recent launch history) and `EditGameForm`.

### 3.3 Agent Workspace Setup (`.agent/`)
- **Rules (`.agent/rules/`)**: `architecture-and-structure.md` and `coding-standards-and-tooling.md`.
- **Skills (`.agent/skills/`)**: `add-sqlite-migration`, `add-tauri-command`, `add-ui-feature`, `verify-quality`, and `apis-and-databases-integration` (with references for Steam, Epic/GOG/Amazon, and metadata/media APIs).

---

## 4. Verification Status

| Area | Verification | Status |
| :--- | :--- | :--- |
| Rust Formatting & Linting | `cargo fmt --all -- --check` & `cargo clippy --workspace --all-targets -- -D warnings` | Passing |
| Rust Automated Tests | `cargo test --workspace` (`gaming_core`: 4 tests, `gaming_infra`: 3 tests, `gaming_adapters`: 2 tests) | Passing |
| Frontend Lint & Format | `npm run check` (`biome check .`, 58 files) | Passing |
| Frontend Build & Typecheck | `npm run build` (`tsc && vite build`) | Passing |
| Frontend Unit Tests | `npm test` (`vitest run`: 3 test files, 3 tests) | Passing |
| Interactive Desktop Smoke Test | `npm run tauri dev` (manual UI + Windows build validation) | Pending manual execution |

---

## 5. Recommended Next Steps (P1)

1. Run a quick manual smoke test with `npm run tauri dev` to validate the P0 desktop window end-to-end.
2. Plan and implement **P1 — Core Organizer** in incremental slices:
   - Unified **Protected Library** unlock/auto-lock flow (`AccessScope::IncludeProtected`).
   - **Collections, Tags, and Smart Filters** (`AND`/`OR` rule engine).
   - **Emulator Manager** (auto-detection, profiles, ROM directory scanning).
   - **Theme & Layout Engine** (`manifest.json` + `styles.css` loader).
   - **Local Save & Config Manager**.
   - **Steam Integration** (using `.agent/skills/apis-and-databases-integration/references/steam.md`).
