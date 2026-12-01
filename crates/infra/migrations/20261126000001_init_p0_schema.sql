CREATE TABLE platforms (
    id TEXT PRIMARY KEY NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    kind TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE games (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL,
    description TEXT,
    developer TEXT,
    publisher TEXT,
    release_date TEXT,
    genre TEXT,
    cover_path TEXT,
    banner_path TEXT,
    rating INTEGER CHECK (rating IS NULL OR (rating >= 0 AND rating <= 10)),
    is_protected INTEGER NOT NULL DEFAULT 0 CHECK (is_protected IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_games_is_protected ON games(is_protected);
CREATE INDEX idx_games_title ON games(title);

CREATE TABLE game_sources (
    id TEXT PRIMARY KEY NOT NULL,
    game_id TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
    platform_id TEXT NOT NULL REFERENCES platforms(id) ON DELETE RESTRICT,
    external_id TEXT,
    edition TEXT,
    created_at TEXT NOT NULL
);

CREATE INDEX idx_game_sources_game_id ON game_sources(game_id);

CREATE TABLE installations (
    id TEXT PRIMARY KEY NOT NULL,
    game_source_id TEXT NOT NULL REFERENCES game_sources(id) ON DELETE CASCADE,
    install_path TEXT NOT NULL,
    executable_path TEXT NOT NULL,
    launch_args TEXT NOT NULL DEFAULT '[]',
    working_dir TEXT,
    status TEXT NOT NULL,
    last_verified_at TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_installations_source_id ON installations(game_source_id);

CREATE TABLE play_sessions (
    id TEXT PRIMARY KEY NOT NULL,
    game_id TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
    installation_id TEXT REFERENCES installations(id) ON DELETE SET NULL,
    started_at TEXT NOT NULL,
    ended_at TEXT,
    duration_seconds INTEGER
);

CREATE INDEX idx_play_sessions_game_id ON play_sessions(game_id);

INSERT INTO platforms (id, slug, name, kind, created_at)
VALUES ('01900000-0000-7000-8000-000000000001', 'local', 'Local', 'local', '2026-11-26T00:00:00Z');
