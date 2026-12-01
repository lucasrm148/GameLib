---
name: add-tauri-command
description: >-
  Use this skill when exposing a crates/core use case to the React frontend via
  a Tauri 2 command in src-tauri and adding its manual TypeScript IPC contract
  in src/ipc/.
---

# Add Tauri IPC Command

Follow this runbook to wire a new backend operation cleanly across `core` -> `src-tauri` -> `src/ipc/`.

## Steps

1. **Implement the use case in `crates/core`**:
   - Define input/output structs and domain error variants (`thiserror`).
   - Enforce `AccessScope` for any operation touching library or save data.
2. **Add a thin Tauri command in `src-tauri/src/commands/`**:
   - Keep the command handler thin: extract `tauri::State<'_, AppState>`, call the `crates/core` use case, and map domain errors into a serializable `IpcError { code, message, details? }`.
   - Never embed business logic or direct SQL queries inside `src-tauri`.
3. **Register the command** in `src-tauri/src/lib.rs` inside `tauri::generate_handler![...]`.
4. **Define the manual TypeScript contract in `src/ipc/`**:
   - Add matching request/response interfaces (and optional Zod schema for boundary validation).
   - Export a typed async wrapper function calling `invoke<Response>("command_name", { payload })`.
   - Never call `invoke()` directly from React components; components must import from `src/ipc/`.
5. **Add i18n error mappings** if new `IpcError.code` values are user-facing (`src/i18n/en-US.json` and `src/i18n/pt-BR.json`).

## Verification

```bash
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run build
```
