# Gaming Organization

**Gaming Organization** is a cross-platform (Windows & Linux), local-first desktop application to centralize, organize, and launch game libraries across local executables, emulators, and multiple storefronts.

> **Current Phase:** `P0 — Foundation` (local game registration, unified library, metadata editing, installation verification, safe game launching, SQLite persistence, and `en-US` / `pt-BR` i18n).

---

## Tech Stack

| Layer | Technologies |
| :--- | :--- |
| **Desktop Shell** | Tauri 2 (`tauri-plugin-dialog`, `tauri-plugin-opener`) |
| **Backend** | Rust (Cargo Workspace), Tokio, `thiserror`, UUID v7 |
| **Database** | SQLite via `sqlx` (bundled SQLite + `sqlx::migrate!`) |
| **Frontend** | React 19, TypeScript 5.8, Vite 7, React Context |
| **Styling & Theming** | Native CSS / CSS Modules + semantic CSS Custom Properties |
| **IPC Validation** | Manual TypeScript contracts in `src/ipc/` + Zod |
| **Internationalization** | Lightweight built-in i18n (`en-US` and `pt-BR`) |
| **Quality & Tests** | `rustfmt`, `clippy`, `cargo test` (in-memory SQLite), Biome, Vitest, Testing Library |

---

## Project Structure

The backend follows a **multi-crate Cargo Workspace** with an **MVC-aligned, single-responsibility file layout** so the core domain remains independent from Tauri, SQLite, and OS specifics (enabling reuse by the future local MCP Server in P4).

```text
.
├── Cargo.toml                        # Root Cargo Workspace
├── crates/
│   ├── core/                         # Pure domain models, ports (traits), and themed controllers
│   │   ├── src/models/               # Game, Platform, GameSource, Installation, PlaySession, AccessScope
│   │   ├── src/ports/                # GameRepository & OsAdapter traits
│   │   └── src/controllers/          # games/, installations/, launcher/ (1 action per file)
│   ├── infra/                        # SQLite persistence (sqlx)
│   │   ├── migrations/               # Versioned SQLite migrations
│   │   └── src/
│   │       ├── database/             # Connection setup, WAL, PRAGMA foreign_keys, migrations
│   │       └── repositories/         # games/, installations/, sessions/
│   └── adapters/                     # Cross-platform OS adapters split by platform & interaction
│       └── src/
│           ├── linux/                # filesystem.rs, directories.rs, process.rs
│           └── windows/              # filesystem.rs, directories.rs, process.rs
├── src-tauri/                        # Thin Tauri 2 shell
│   ├── tauri.conf.json
│   ├── capabilities/default.json
│   └── src/
│       ├── lib.rs                    # AppState & SQLite initialization in app_data_dir
│       ├── error.rs                  # Serializable IpcError mapping
│       └── commands/                 # Thin IPC handlers mirroring crates/core controllers
├── src/                              # Feature-based React frontend
│   ├── features/
│   │   ├── library/                  # LibraryContext, header, grid, cards, add-game modal
│   │   └── game-details/             # Game details panel & metadata/launch editor
│   ├── ipc/                          # Manual TypeScript DTOs, invoke() wrappers, native dialogs
│   ├── i18n/                         # I18nContext, en-US.json, pt-BR.json
│   ├── themes/                       # Design tokens (CSS Custom Properties) & global styles
│   └── shared/components/            # Reusable UI primitives
├── .agent/                           # Project architecture rules and workflow skills
└── Gaming_Organization_Project_Specification.md
```

---

## Prerequisites

- **Node.js** (v20+) and **npm**
- **Rust** toolchain (`rustup`, `cargo`, `rustfmt`, `clippy`)
- **Tauri 2 system dependencies**:
  - **Linux**: `webkit2gtk`, `libgtk-3-dev`, `librsvg2-dev`, `libssl-dev`, `pkg-config` (see [Tauri Prerequisites](https://v2.tauri.app/start/prerequisites/))
  - **Windows**: Microsoft C++ Build Tools & WebView2

---

## Getting Started

### 1. Install dependencies

```bash
npm install
```

### 2. Run in development mode (Desktop app)

```bash
npm run tauri dev
```

This starts the Vite dev server on `http://localhost:1420` and launches the Tauri 2 desktop window. The SQLite database (`gaming_organization.db`) is automatically created and migrated inside the OS application data directory.

### 3. Build for production

```bash
npm run tauri build
```

---

## Quality Gates & Testing

### Backend (Rust)

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### Frontend (TypeScript / React)

```bash
npm run check      # Biome lint & format check
npm run format     # Auto-format with Biome
npm run build      # TypeScript typecheck + Vite production build
npm test           # Vitest unit tests
```

---

## Roadmap

- **P0 — Foundation (Done):** Local game CRUD, unified library, installation verification, safe Windows/Linux launching, SQLite + UUID v7 + `AccessScope` groundwork, `en-US` / `pt-BR` i18n.
- **P1 — Core Organizer:** Emulator Manager & ROM discovery, collections/tags/smart filters, Theme & Layout engine, unified Protected Library, local save management, Steam integration.
- **P2 — Sync & Store Integrations:** Google Drive Sync Engine (OAuth 2.0 + conflict resolution), Epic/GOG integrations, statistics.
- **P3 — Extensibility:** Sandboxed Plugin Manager, permission model, external theme/layout distribution.
- **P4 — AI & MCP:** Local STDIO MCP Server consuming `crates/core` with permission levels and Protected Library enforcement.
- **P5 — Stabilization & Distribution:** Packaging, updates, performance tuning, cross-platform regression testing.
