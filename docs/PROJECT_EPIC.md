# Gaming Organization — Project Epic

**Last Updated:** 2026-11-27  
**Active Milestone:** `P1 — Core Organizer`

---

## P0 — Foundation (Completed)
- [x] Multi-crate Cargo Workspace (`crates/core`, `crates/infra`, `crates/adapters`, `src-tauri`)
- [x] SQLite + `sqlx` migrations with UUID v7 PKs and `AccessScope` filtering
- [x] Local game CRUD, installation verification, and safe Windows/Linux launching
- [x] Feature-based React 19 + TypeScript UI with CSS Modules, design tokens, and `en-US` / `pt-BR` i18n
- [x] Quality gates (`rustfmt`, `clippy`, `cargo test`, `biome`, `tsc` + `vite build`, `vitest`)

## P1 — Core Organizer (In Progress)
- [x] **Steam Auto-Loading & Disk Identity**:
  - Default Steam root discovery (Windows & Linux/Flatpak) + `libraryfolders.vdf` + drive `SteamLibrary/` scan + custom folders UI
  - Persistent `.gaming-org-disk.json` (`disk_id` + scan logs) for remount-safe installation tracking
  - `appmanifest_*.acf` parsing, runtime filtering, `steam://rungameid/{appid}` launch, and optional Steam Store API + CDN cover caching
- [ ] Unified **Protected Library** unlock/auto-lock flow (`AccessScope::IncludeProtected`)
- [ ] **Emulator Manager** (auto-detection, profiles, ROM directory discovery)
- [ ] **Collections, Tags, and Smart Filters** (`AND`/`OR` rule engine)
- [x] **Theme & Layout Engine** (`manifest.json` + sanitized `styles.css` loader, declarative slot layouts, built-in presets, `<app_data_dir>/extensions/{themes,layouts}/`, SQLite persistence, `data-go-slot` hooks, unified Settings/Config Menu with dedicated Dialogs & Menus section, commented CSS Guide export, and in-app Visual Theme & Layout Editor)
- [ ] **Local Save & Config Manager**

## P2 — Integrations & Sync (Planned)
- [ ] Google Drive OAuth 2.0 + OS keyring token storage
- [ ] Sync Engine (versioning, conflict resolution, selective sync, Protected Library compliance)
- [ ] Epic Games & GOG integrations
- [ ] Statistics dashboard

## P3 — Extensibility (Planned)
- [ ] Sandboxed Plugin Manager & permission model
- [ ] External theme/layout distribution & documentation

## P4 — AI & MCP (Planned)
- [ ] Local STDIO MCP Server consuming `crates/core`
- [ ] Permission tiers, sensitive-action confirmation, Protected Library enforcement, audit log

## P5 — Stabilization & Distribution (Planned)
- [ ] Cross-platform regression & performance tests
- [ ] Database backup/recovery, packaging, and updates
