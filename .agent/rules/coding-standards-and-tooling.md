# Gaming Organization — Coding Standards & Tooling

## Language & Internationalization
- **English everywhere in code & docs**: Source code, identifiers, filenames, SQL schemas/migrations, commit messages, and technical documentation (`.agent/`, `docs/`, comments) must be in English.
- **UI i18n from P0**: Never hardcode user-facing strings in React components. Every UI label, message, and error display must use i18n keys with both `pt-BR` and `en-US` translations maintained in `src/i18n/`.

## Rust Backend Standards
- **Database (`sqlx`)**: Use `sqlx` with SQLite `bundled` feature, async Tokio runtime, explicit runtime SQL queries (`sqlx::query` / `sqlx::query_as`), and `sqlx::migrate!` for versioned migrations in `crates/infra/migrations/`.
- **Error Handling**: Use structured domain errors (`thiserror`) in `crates/core` and map them cleanly to serializable IPC error payloads at the `src-tauri` boundary. Avoid `.unwrap()` / `.expect()` in production paths.
- **Formatting & Linting**: Always pass `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- **Testing**: Write unit tests in `crates/core` (with mock/in-memory traits) and integration tests in `crates/infra` using SQLite in-memory databases (`sqlite::memory:`) running real migrations.

## Frontend Standards (React + TypeScript)
- **IPC Contracts**: Maintain TypeScript DTOs and `invoke()` wrappers manually in `src/ipc/`. Keep Tauri `invoke` calls isolated to `src/ipc/`—never call `invoke()` directly inside UI components. Validate boundary payloads with Zod where helpful.
- **State Management**: Use React Context + custom hooks in P0. Do not introduce external state libraries unless explicitly approved.
- **Styling & Themeability**: Use native CSS / CSS Modules backed exclusively by semantic CSS Custom Properties (`--color-*`, `--space-*`, `--radius-*`, `--font-*`, `--shadow-*`) defined in `src/themes/`. Avoid hardcoded color hexes or inline styles so external VS Code-style themes (`manifest.json` + `styles.css`) can override appearance cleanly.
- **Performance**: Keep runtime overhead minimal (target idle RAM < 300 MB). Avoid heavy dependencies and unnecessary re-renders.

## Package Manager & Quality Tooling
- **Package Manager**: Use `npm` exclusively (keep `src-tauri/tauri.conf.json` aligned with `npm run dev` / `npm run build`).
- **Lint & Format**: Use **Biome** for TypeScript, CSS, and JSON linting/formatting.
- **Frontend Tests**: Use **Vitest** for unit/component tests.

## Post-Modification Documentation (Mandatory)
At the end of every code or architecture modification, always:
1. **Create a modification report** at `docs/changes/relatorio_modificacao<N>.md`, where `<N>` is the next sequential modification number (`1`, `2`, `3`, ...), summarizing what changed, affected files, and verification results.
2. **Update the Project Epic** at `docs/PROJECT_EPIC.md` to reflect completed tasks, in-progress milestones, and any scope updates.
3. **Update the Status Report** at `docs/PROJECT_STATUS_REPORT.md` with the current implementation state and latest test/check results.
