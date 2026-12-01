# Gaming Organization — Architecture & Project Structure

## Product & Core Principles
- **Local-first & Independent**: All core features must work locally and offline with zero dependency on a proprietary server or Gaming Organization account.
- **Cross-platform (Windows & Linux)**: Both OSes are first-class targets. Never scatter `#[cfg(target_os = ...)]` or OS conditionals inside business logic; isolate OS differences behind trait-based adapters.
- **Core Independence**: Domain entities and use cases must remain completely independent of Tauri, React, SQLite, store APIs, emulators, and cloud providers so the same Core can power both the desktop UI and the future local MCP Server (P4).
- **Roadmap Discipline**: Follow the specification roadmap (`P0` -> `P1` -> `P2` -> `P3` -> `P4` -> `P5`). Present a plan (affected files, risks, acceptance criteria) before large implementations, and ask for a decision instead of inventing requirements when ambiguous.

## Repository Layout

### Backend (Rust — Cargo Workspace)
Use a multi-crate Cargo Workspace following an **MVC-aligned structure** with **small, single-responsibility files** organized into thematic directories (avoid grouping unrelated responsibilities into large monolithic files):

```text
Cargo.toml                  # Workspace root
crates/
  core/                     # Models (models/), trait boundaries (ports/), and themed controllers (controllers/<theme>/<action>.rs)
  infra/                    # SQLite persistence (sqlx + migrations) split by database/ and repositories/<theme>/<action>.rs
  adapters/                 # OS-specific adapters split into linux/ and windows/ directories, with one file per interaction type (filesystem.rs, directories.rs, process.rs)
src-tauri/                  # Thin Tauri 2 desktop shell: commands/<theme>/<action>.rs, app state wiring, window/event plumbing
# Future (P4):
# crates/mcp/               # Local STDIO MCP Server consuming `crates/core`
```

**Dependency Direction (Strict)**:
- `crates/core` -> **zero** dependency on `tauri`, `sqlx`, or OS-specific crates.
- `crates/infra` -> depends on `crates/core`.
- `crates/adapters` -> depends on `crates/core`.
- `src-tauri` -> depends on `crates/core`, `crates/infra`, `crates/adapters`.

### Frontend (React 19 + TypeScript)

```text
src/
  features/                 # Vertical feature slices (e.g., library/, game-details/, settings/)
  ipc/                      # Manual TypeScript IPC contracts, invoke wrappers, error types, optional Zod schemas
  i18n/                     # Localization setup and translation dictionaries (en-US, pt-BR)
  themes/                   # Base design tokens (CSS Custom Properties) and theme loader
  shared/                   # Reusable UI primitives, hooks, and utilities
```

- The frontend must not own core business rules; it handles UI state, IPC calls, layout composition, and theming.

## Domain & Data Invariants
- **Logical vs. Physical Separation**: Always separate `Game` (logical identity), `Platform` (store/origin), `GameSource` (ownership/origin link), and `Installation` (physical path, executable, status). Never conflate store ownership with local installation.
- **Primary Keys**: Use **UUID v7** stored as `TEXT` for all entity primary keys to guarantee chronological sortability and collision-free future multi-device sync.
- **Protected Library Policy (`AccessScope`)**: Never implement ad-hoc hiding per module. All Core queries and repositories must accept a central `AccessScope` (`PublicOnly` | `IncludeProtected`) and enforce `is_protected` filtering consistently from P0 onward. While locked, protected items must never leak into search, filters, notifications, logs, statistics, or MCP responses.
- **Large Assets**: Store metadata in SQLite; store covers, banners, saves, and backups on the filesystem (or cloud in P2) with path/hash references in SQLite.

## Security & Safety Guardrails
- Never store credentials, API keys, or OAuth tokens in plaintext in SQLite, config files, or logs; use OS secure storage (Keyring / Credential Manager).
- Never launch games or emulators by concatenating raw strings into a shell command; always pass validated executable paths and explicit argument vectors.
- Never execute untrusted plugin code in Tauri's privileged context or grant CSS themes automatic filesystem/system access.
