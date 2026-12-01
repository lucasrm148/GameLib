---
name: add-sqlite-migration
description: >-
  Use this skill when creating or modifying SQLite tables, indexes, or queries
  in crates/infra using sqlx migrations, UUID v7 primary keys, and AccessScope
  filtering.
---

# Add SQLite Migration & Repository Query

Follow this runbook whenever changing the database schema or persistence layer.

## Steps

1. **Create a versioned migration file** in `crates/infra/migrations/` using the format `YYYYMMDDHHMMSS_<snake_case_description>.sql`.
2. **Apply schema invariants**:
   - Primary keys: `id TEXT PRIMARY KEY NOT NULL` (stores UUID v7).
   - Timestamps: `created_at TEXT NOT NULL`, `updated_at TEXT NOT NULL` (ISO-8601 UTC).
   - Protected entities: include `is_protected INTEGER NOT NULL DEFAULT 0` (boolean `0`/`1`) and index it when queried frequently.
   - Enforce `FOREIGN KEY (...) REFERENCES ... ON DELETE CASCADE` (or `RESTRICT` where appropriate) and ensure `PRAGMA foreign_keys = ON;` is enabled on connection initialization.
3. **Update domain & repository traits** in `crates/core` first:
   - Keep `crates/core` free of `sqlx` types.
   - Require `scope: AccessScope` on every read/search/aggregate repository method that touches protectable entities.
4. **Implement explicit runtime queries** in `crates/infra`:
   - Use `sqlx::query` / `sqlx::query_as` (runtime queries, no compile-time `DATABASE_URL` requirement).
   - When `scope == AccessScope::PublicOnly`, always filter `AND is_protected = 0`.
5. **Write an in-memory integration test** in `crates/infra`:
   - Spin up `SqlitePool::connect("sqlite::memory:")`.
   - Run `sqlx::migrate!("./migrations").run(&pool).await`.
   - Verify CRUD behavior, foreign key constraints, and that `AccessScope::PublicOnly` never returns `is_protected = 1` rows.

## Verification

```bash
cargo test -p infra
cargo clippy --workspace --all-targets -- -D warnings
```
