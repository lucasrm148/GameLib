---
name: verify-quality
description: >-
  Use this skill before finishing any task or PR to run the full Rust and
  TypeScript quality gates (formatting, linting, typechecking, and tests).
---

# Verify Project Quality Gates

Run these checks before marking an implementation complete.

## Backend (Rust)

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Frontend (TypeScript / React)

```bash
npx biome check .
npm run build
npm test
```

## Architecture & Security Checklist
- [ ] `crates/core` has zero imports from `tauri`, `sqlx`, or OS-specific crates.
- [ ] All queries on protectable entities accept and enforce `AccessScope`.
- [ ] No hardcoded user-facing strings in JSX (both `en-US` and `pt-BR` updated).
- [ ] No hardcoded colors/tokens bypassing CSS Custom Properties.
- [ ] No secrets/tokens written to SQLite, config files, or logs.
- [ ] Windows and Linux compatibility preserved (no unabstracted OS assumptions).
