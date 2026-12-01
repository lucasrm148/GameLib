CREATE TABLE user_settings (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

INSERT OR IGNORE INTO user_settings (key, value, updated_at)
VALUES
    ('active_theme_id', 'dark-modern', '2026-11-27T00:00:00Z'),
    ('active_layout_id', 'default-grid', '2026-11-27T00:00:00Z');
