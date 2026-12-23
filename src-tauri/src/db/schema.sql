PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS downloaded_tracks (
    rating_key        TEXT PRIMARY KEY,
    provider          TEXT NOT NULL DEFAULT 'plex',
    album_rating_key  TEXT,
    artist_rating_key TEXT,
    title             TEXT NOT NULL,
    artist_name       TEXT NOT NULL,
    album_title       TEXT NOT NULL,
    track_index       INTEGER,
    disc_index        INTEGER,
    duration_ms       INTEGER NOT NULL DEFAULT 0,
    codec             TEXT NOT NULL DEFAULT 'unknown',
    bitrate_kbps      INTEGER,
    bit_depth         INTEGER,
    sample_rate_hz    INTEGER,
    channels          INTEGER,
    container         TEXT,
    part_key          TEXT NOT NULL DEFAULT '',
    local_path        TEXT NOT NULL,
    file_size_bytes   INTEGER NOT NULL DEFAULT 0,
    cover_path        TEXT,
    downloaded_at     INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS downloaded_albums (
    rating_key              TEXT PRIMARY KEY,
    provider                TEXT NOT NULL DEFAULT 'plex',
    artist_rating_key       TEXT,
    artist_name             TEXT NOT NULL,
    title                   TEXT NOT NULL,
    year                    INTEGER,
    thumb_key               TEXT,
    cover_path              TEXT,
    total_tracks            INTEGER NOT NULL DEFAULT 0,
    downloaded_tracks_count INTEGER NOT NULL DEFAULT 0,
    codec_summary           TEXT,
    updated_at              INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS cover_cache (
    thumb_key        TEXT PRIMARY KEY,
    local_path       TEXT NOT NULL,
    byte_size        INTEGER NOT NULL DEFAULT 0,
    last_accessed_at INTEGER NOT NULL,
    micro_cover      TEXT
);

CREATE TABLE IF NOT EXISTS app_settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_downloaded_tracks_album ON downloaded_tracks(album_rating_key);
CREATE INDEX IF NOT EXISTS idx_downloaded_tracks_artist ON downloaded_tracks(artist_rating_key);
CREATE INDEX IF NOT EXISTS idx_cover_cache_lru ON cover_cache(last_accessed_at);
