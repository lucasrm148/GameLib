ALTER TABLE installations ADD COLUMN launch_uri TEXT;
ALTER TABLE installations ADD COLUMN disk_id TEXT;

CREATE INDEX idx_installations_disk_id ON installations(disk_id);

CREATE TABLE library_scan_paths (
    id TEXT PRIMARY KEY NOT NULL,
    platform_slug TEXT NOT NULL,
    path TEXT NOT NULL UNIQUE,
    disk_id TEXT,
    created_at TEXT NOT NULL
);

INSERT OR IGNORE INTO platforms (id, slug, name, kind, created_at)
VALUES ('01900000-0000-7000-8000-000000000002', 'steam', 'Steam', 'store', '2026-11-27T00:00:00Z');
