use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppResult;
use crate::models::{Album, AudioSpecs, DiskUsageStats, DownloadedTrackRecord, MediaProvider, Track};

const SCHEMA_SQL: &str = include_str!("schema.sql");

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn ensure_provider_columns(conn: &Connection) -> AppResult<()> {
    let has_col = |table: &str, col: &str| -> bool {
        let sql = format!("PRAGMA table_info({table})");
        conn.prepare(&sql)
            .and_then(|mut stmt| {
                let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
                Ok(rows.filter_map(Result::ok).any(|name| name == col))
            })
            .unwrap_or(false)
    };
    if !has_col("downloaded_tracks", "provider") {
        conn.execute(
            "ALTER TABLE downloaded_tracks ADD COLUMN provider TEXT NOT NULL DEFAULT 'plex'",
            [],
        )?;
    }
    if !has_col("downloaded_albums", "provider") {
        conn.execute(
            "ALTER TABLE downloaded_albums ADD COLUMN provider TEXT NOT NULL DEFAULT 'plex'",
            [],
        )?;
    }
    if !has_col("cover_cache", "micro_cover") {
        conn.execute("ALTER TABLE cover_cache ADD COLUMN micro_cover TEXT", [])?;
    }
    let _ = conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_downloaded_tracks_provider ON downloaded_tracks(provider)",
        [],
    );
    Ok(())
}

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
    data_dir: PathBuf,
    downloads_dir: PathBuf,
    covers_dir: PathBuf,
}

impl Database {
    pub fn open_default() -> AppResult<Self> {
        let data_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("limusc");
        let cache_dir = dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("limusc");

        let downloads_dir = data_dir.join("downloads");
        let covers_dir = cache_dir.join("covers");
        std::fs::create_dir_all(&data_dir)?;
        std::fs::create_dir_all(&downloads_dir)?;
        std::fs::create_dir_all(&covers_dir)?;

        let db_path = data_dir.join("limusc.db");
        let conn = Connection::open(db_path)?;
        conn.execute_batch(SCHEMA_SQL)?;
        conn.execute_batch("PRAGMA synchronous = NORMAL; PRAGMA busy_timeout = 5000;")?;
        ensure_provider_columns(&conn)?;

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
            data_dir,
            downloads_dir,
            covers_dir,
        })
    }

    #[cfg(test)]
    pub fn open_in_memory() -> AppResult<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch(SCHEMA_SQL)?;
        ensure_provider_columns(&conn)?;
        let tmp = std::env::temp_dir().join(format!("limusc-test-{}", uuid::Uuid::new_v4()));
        let downloads_dir = tmp.join("downloads");
        let covers_dir = tmp.join("covers");
        std::fs::create_dir_all(&downloads_dir)?;
        std::fs::create_dir_all(&covers_dir)?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
            data_dir: tmp,
            downloads_dir,
            covers_dir,
        })
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn downloads_dir(&self) -> &Path {
        &self.downloads_dir
    }

    pub fn covers_dir(&self) -> &Path {
        &self.covers_dir
    }

    pub fn upsert_downloaded_track(&self, rec: &DownloadedTrackRecord) -> AppResult<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            r#"
            INSERT INTO downloaded_tracks (
                rating_key, provider, album_rating_key, artist_rating_key,
                title, artist_name, album_title,
                track_index, disc_index, duration_ms,
                codec, bitrate_kbps, bit_depth, sample_rate_hz, channels, container,
                part_key, local_path, file_size_bytes, cover_path, downloaded_at
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10,
                ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21
            )
            ON CONFLICT(rating_key) DO UPDATE SET
                provider = excluded.provider,
                album_rating_key = excluded.album_rating_key,
                artist_rating_key = excluded.artist_rating_key,
                title = excluded.title,
                artist_name = excluded.artist_name,
                album_title = excluded.album_title,
                track_index = excluded.track_index,
                disc_index = excluded.disc_index,
                duration_ms = excluded.duration_ms,
                codec = excluded.codec,
                bitrate_kbps = excluded.bitrate_kbps,
                bit_depth = excluded.bit_depth,
                sample_rate_hz = excluded.sample_rate_hz,
                channels = excluded.channels,
                container = excluded.container,
                part_key = excluded.part_key,
                local_path = excluded.local_path,
                file_size_bytes = excluded.file_size_bytes,
                cover_path = COALESCE(excluded.cover_path, downloaded_tracks.cover_path),
                downloaded_at = excluded.downloaded_at
            "#,
            params![
                rec.rating_key,
                rec.provider.as_str(),
                rec.album_rating_key,
                rec.artist_rating_key,
                rec.title,
                rec.artist_name,
                rec.album_title,
                rec.track_index,
                rec.disc_index,
                rec.duration_ms as i64,
                rec.codec,
                rec.bitrate_kbps,
                rec.bit_depth,
                rec.sample_rate_hz,
                rec.channels,
                rec.container,
                rec.part_key,
                rec.local_path,
                rec.file_size_bytes as i64,
                rec.cover_path,
                rec.downloaded_at,
            ],
        )?;
        drop(conn);
        if let Some(ref album_key) = rec.album_rating_key {
            let _ = self.refresh_downloaded_album_summary(
                rec.provider,
                album_key,
                rec.artist_rating_key.as_deref(),
                &rec.artist_name,
                &rec.album_title,
                None,
                None,
                rec.cover_path.as_deref(),
                None,
            );
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn refresh_downloaded_album_summary(
        &self,
        provider: MediaProvider,
        album_rating_key: &str,
        artist_rating_key: Option<&str>,
        artist_name: &str,
        title: &str,
        year: Option<u32>,
        thumb_key: Option<&str>,
        cover_path: Option<&str>,
        total_tracks: Option<u32>,
    ) -> AppResult<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM downloaded_tracks WHERE album_rating_key = ?1",
            params![album_rating_key],
            |row| row.get(0),
        )?;

        if count == 0 {
            conn.execute(
                "DELETE FROM downloaded_albums WHERE rating_key = ?1",
                params![album_rating_key],
            )?;
            return Ok(());
        }

        let codec_summary: Option<String> = conn
            .query_row(
                r#"
                SELECT codec, bit_depth, sample_rate_hz
                FROM downloaded_tracks
                WHERE album_rating_key = ?1
                LIMIT 1
                "#,
                params![album_rating_key],
                |row| {
                    let codec: String = row.get(0)?;
                    let bit_depth: Option<u32> = row.get(1)?;
                    let sample_rate_hz: Option<u32> = row.get(2)?;
                    let label = match (bit_depth, sample_rate_hz) {
                        (Some(bd), Some(sr)) => {
                            let khz = (sr as f32 / 1000.0).round() as u32;
                            format!("{} {}/{}", codec.to_uppercase(), bd, khz)
                        }
                        _ => codec.to_uppercase(),
                    };
                    Ok(label)
                },
            )
            .optional()?;

        let resolved_total = total_tracks.unwrap_or(count as u32).max(count as u32);
        conn.execute(
            r#"
            INSERT INTO downloaded_albums (
                rating_key, provider, artist_rating_key, artist_name, title, year,
                thumb_key, cover_path, total_tracks, downloaded_tracks_count,
                codec_summary, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
            ON CONFLICT(rating_key) DO UPDATE SET
                provider = excluded.provider,
                artist_rating_key = COALESCE(excluded.artist_rating_key, downloaded_albums.artist_rating_key),
                artist_name = excluded.artist_name,
                title = excluded.title,
                year = COALESCE(excluded.year, downloaded_albums.year),
                thumb_key = COALESCE(excluded.thumb_key, downloaded_albums.thumb_key),
                cover_path = COALESCE(excluded.cover_path, downloaded_albums.cover_path),
                total_tracks = MAX(excluded.total_tracks, downloaded_albums.total_tracks, excluded.downloaded_tracks_count),
                downloaded_tracks_count = excluded.downloaded_tracks_count,
                codec_summary = COALESCE(excluded.codec_summary, downloaded_albums.codec_summary),
                updated_at = excluded.updated_at
            "#,
            params![
                album_rating_key,
                provider.as_str(),
                artist_rating_key,
                artist_name,
                title,
                year,
                thumb_key,
                cover_path,
                resolved_total,
                count,
                codec_summary,
                now_unix(),
            ],
        )?;
        Ok(())
    }

    pub fn get_downloaded_track(&self, rating_key: &str) -> AppResult<Option<DownloadedTrackRecord>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let rec = conn
            .query_row(
                r#"
                SELECT
                    rating_key, provider, album_rating_key, artist_rating_key,
                    title, artist_name, album_title,
                    track_index, disc_index, duration_ms,
                    codec, bitrate_kbps, bit_depth, sample_rate_hz, channels, container,
                    part_key, local_path, file_size_bytes, cover_path, downloaded_at
                FROM downloaded_tracks
                WHERE rating_key = ?1
                "#,
                params![rating_key],
                row_to_downloaded_track,
            )
            .optional()?;
        Ok(rec)
    }

    pub fn list_downloaded_tracks(&self) -> AppResult<Vec<DownloadedTrackRecord>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            r#"
            SELECT
                rating_key, provider, album_rating_key, artist_rating_key,
                title, artist_name, album_title,
                track_index, disc_index, duration_ms,
                codec, bitrate_kbps, bit_depth, sample_rate_hz, channels, container,
                part_key, local_path, file_size_bytes, cover_path, downloaded_at
            FROM downloaded_tracks
            ORDER BY downloaded_at DESC
            "#,
        )?;
        let rows = stmt
            .query_map([], row_to_downloaded_track)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn get_downloaded_album_tracks(&self, album_rating_key: &str) -> AppResult<Vec<Track>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            r#"
            SELECT
                rating_key, provider, album_rating_key, artist_rating_key,
                title, artist_name, album_title,
                track_index, disc_index, duration_ms,
                codec, bitrate_kbps, bit_depth, sample_rate_hz, channels, container,
                part_key, local_path, file_size_bytes, cover_path, downloaded_at
            FROM downloaded_tracks
            WHERE album_rating_key = ?1
            ORDER BY COALESCE(disc_index, 1) ASC, COALESCE(track_index, 0) ASC, title ASC
            "#,
        )?;
        let rows = stmt
            .query_map(params![album_rating_key], row_to_downloaded_track)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows.into_iter().map(downloaded_record_to_track).collect())
    }

    pub fn list_downloaded_albums(&self) -> AppResult<Vec<Album>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            r#"
            SELECT
                d.rating_key, d.provider, d.artist_rating_key, d.artist_name, d.title, d.year,
                d.thumb_key, d.cover_path, d.total_tracks, d.downloaded_tracks_count,
                d.codec_summary, c.micro_cover
            FROM downloaded_albums d
            LEFT JOIN cover_cache c ON c.thumb_key = d.thumb_key
            ORDER BY d.artist_name ASC, COALESCE(d.year, 0) ASC, d.title ASC
            "#,
        )?;
        let rows = stmt
            .query_map([], |row| {
                let provider_str: String = row.get(1)?;
                let leaf_count: u32 = row.get(8)?;
                let downloaded_count: u32 = row.get(9)?;
                Ok(Album {
                    rating_key: row.get(0)?,
                    provider: MediaProvider::from_db(&provider_str),
                    artist_rating_key: row.get(2)?,
                    artist_name: row.get(3)?,
                    title: row.get(4)?,
                    year: row.get(5)?,
                    thumb_key: row.get(6)?,
                    cover_path: row.get(7)?,
                    cover_placeholder: row.get(11)?,
                    leaf_count: leaf_count.max(downloaded_count),
                    downloaded_count,
                    is_downloaded: downloaded_count > 0,
                    codec_summary: row.get(10)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn count_downloaded_tracks_for_album(&self, album_rating_key: &str) -> AppResult<u32> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let count: u32 = conn.query_row(
            "SELECT COUNT(*) FROM downloaded_tracks WHERE album_rating_key = ?1",
            params![album_rating_key],
            |row| row.get(0),
        )?;
        Ok(count)
    }

    pub fn get_album_cover_path(&self, album_rating_key: &str) -> AppResult<Option<String>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let cover = conn
            .query_row(
                "SELECT cover_path FROM downloaded_albums WHERE rating_key = ?1",
                params![album_rating_key],
                |row| row.get::<_, Option<String>>(0),
            )
            .optional()?
            .flatten();
        Ok(cover)
    }

    pub fn delete_downloaded_track(&self, rating_key: &str) -> AppResult<Option<DownloadedTrackRecord>> {
        let existing = self.get_downloaded_track(rating_key)?;
        if let Some(ref rec) = existing {
            let conn = self.conn.lock().expect("db mutex poisoned");
            conn.execute(
                "DELETE FROM downloaded_tracks WHERE rating_key = ?1",
                params![rating_key],
            )?;
            drop(conn);
            let _ = std::fs::remove_file(&rec.local_path);
            if let Some(ref album_key) = rec.album_rating_key {
                let _ = self.refresh_downloaded_album_summary(
                    rec.provider,
                    album_key,
                    rec.artist_rating_key.as_deref(),
                    &rec.artist_name,
                    &rec.album_title,
                    None,
                    None,
                    None,
                    None,
                );
            }
        }
        Ok(existing)
    }

    pub fn delete_downloaded_album(&self, album_rating_key: &str) -> AppResult<u64> {
        let tracks = self.get_downloaded_album_tracks(album_rating_key)?;
        let mut removed = 0u64;
        for track in tracks {
            if self.delete_downloaded_track(&track.rating_key)?.is_some() {
                removed += 1;
            }
        }
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            "DELETE FROM downloaded_albums WHERE rating_key = ?1",
            params![album_rating_key],
        )?;
        Ok(removed)
    }

    pub fn get_disk_usage(&self) -> AppResult<DiskUsageStats> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let (track_count, audio_bytes): (i64, i64) = conn.query_row(
            "SELECT COUNT(*), COALESCE(SUM(file_size_bytes), 0) FROM downloaded_tracks",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let album_count: i64 =
            conn.query_row("SELECT COUNT(*) FROM downloaded_albums", [], |row| row.get(0))?;
        let cover_cache_bytes: i64 = conn.query_row(
            "SELECT COALESCE(SUM(byte_size), 0) FROM cover_cache",
            [],
            |row| row.get(0),
        )?;
        Ok(DiskUsageStats {
            track_count: track_count.max(0) as u64,
            album_count: album_count.max(0) as u64,
            audio_bytes: audio_bytes.max(0) as u64,
            cover_cache_bytes: cover_cache_bytes.max(0) as u64,
            total_bytes: (audio_bytes.max(0) + cover_cache_bytes.max(0)) as u64,
            downloads_dir: self.downloads_dir.to_string_lossy().into_owned(),
        })
    }

    pub fn get_cached_cover_entry(
        &self,
        thumb_key: &str,
    ) -> AppResult<Option<(String, Option<String>)>> {
        let entry: Option<(String, Option<String>)> = {
            let conn = self.conn.lock().expect("db mutex poisoned");
            conn.query_row(
                "SELECT local_path, micro_cover FROM cover_cache WHERE thumb_key = ?1",
                params![thumb_key],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
        };
        if let Some((ref p, _)) = entry {
            if Path::new(p).exists() {
                return Ok(entry);
            } else {
                let conn = self.conn.lock().expect("db mutex poisoned");
                let _ = conn.execute(
                    "DELETE FROM cover_cache WHERE thumb_key = ?1",
                    params![thumb_key],
                );
            }
        }
        Ok(None)
    }

    pub fn get_cached_cover(&self, thumb_key: &str) -> AppResult<Option<String>> {
        Ok(self.get_cached_cover_entry(thumb_key)?.map(|(p, _)| p))
    }

    pub fn load_cover_cache_map(&self) -> AppResult<HashMap<String, (String, Option<String>)>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT thumb_key, local_path, micro_cover FROM cover_cache WHERE thumb_key NOT LIKE '%@%'",
        )?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut map = HashMap::with_capacity(rows.len());
        for (k, p, m) in rows {
            map.insert(k, (p, m));
        }
        Ok(map)
    }

    pub fn list_covers_missing_micro(&self, limit: usize) -> AppResult<Vec<(String, String)>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            r#"
            SELECT thumb_key, local_path
            FROM cover_cache
            WHERE micro_cover IS NULL AND thumb_key NOT LIKE '%@%'
            ORDER BY last_accessed_at DESC
            LIMIT ?1
            "#,
        )?;
        let rows = stmt
            .query_map(params![limit as i64], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn set_cover_micro(&self, thumb_key: &str, micro_cover: &str) -> AppResult<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            "UPDATE cover_cache SET micro_cover = ?2 WHERE thumb_key = ?1",
            params![thumb_key, micro_cover],
        )?;
        Ok(())
    }

    pub fn upsert_cached_cover(
        &self,
        thumb_key: &str,
        local_path: &str,
        byte_size: u64,
        micro_cover: Option<&str>,
    ) -> AppResult<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            r#"
            INSERT INTO cover_cache (thumb_key, local_path, byte_size, last_accessed_at, micro_cover)
            VALUES (?1, ?2, ?3, ?4, ?5)
            ON CONFLICT(thumb_key) DO UPDATE SET
                local_path = excluded.local_path,
                byte_size = excluded.byte_size,
                last_accessed_at = excluded.last_accessed_at,
                micro_cover = COALESCE(excluded.micro_cover, cover_cache.micro_cover)
            "#,
            params![thumb_key, local_path, byte_size as i64, now_unix(), micro_cover],
        )?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> AppResult<Option<String>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let val = conn
            .query_row(
                "SELECT value FROM app_settings WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()?;
        Ok(val)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> AppResult<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            r#"
            INSERT INTO app_settings (key, value)
            VALUES (?1, ?2)
            ON CONFLICT(key) DO UPDATE SET value = excluded.value
            "#,
            params![key, value],
        )?;
        Ok(())
    }

    pub fn delete_setting(&self, key: &str) -> AppResult<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute("DELETE FROM app_settings WHERE key = ?1", params![key])?;
        Ok(())
    }

    pub fn search_offline_tracks(
        &self,
        query: &str,
        provider_filter: Option<MediaProvider>,
    ) -> AppResult<Vec<Track>> {
        let pattern = format!("%{}%", query.trim().to_lowercase());
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            r#"
            SELECT
                rating_key, provider, album_rating_key, artist_rating_key,
                title, artist_name, album_title,
                track_index, disc_index, duration_ms,
                codec, bitrate_kbps, bit_depth, sample_rate_hz, channels, container,
                part_key, local_path, file_size_bytes, cover_path, downloaded_at
            FROM downloaded_tracks
            WHERE (LOWER(title) LIKE ?1
                OR LOWER(artist_name) LIKE ?1
                OR LOWER(album_title) LIKE ?1)
              AND (?2 IS NULL OR provider = ?2)
            ORDER BY artist_name ASC, album_title ASC, COALESCE(track_index, 0) ASC
            LIMIT 50
            "#,
        )?;
        let prov = provider_filter.map(|p| p.as_str().to_string());
        let rows = stmt
            .query_map(params![pattern, prov], row_to_downloaded_track)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows.into_iter().map(downloaded_record_to_track).collect())
    }
}

fn row_to_downloaded_track(row: &rusqlite::Row<'_>) -> rusqlite::Result<DownloadedTrackRecord> {
    let provider_str: String = row.get(1)?;
    Ok(DownloadedTrackRecord {
        rating_key: row.get(0)?,
        provider: MediaProvider::from_db(&provider_str),
        album_rating_key: row.get(2)?,
        artist_rating_key: row.get(3)?,
        title: row.get(4)?,
        artist_name: row.get(5)?,
        album_title: row.get(6)?,
        track_index: row.get(7)?,
        disc_index: row.get(8)?,
        duration_ms: row.get::<_, i64>(9)?.max(0) as u64,
        codec: row.get(10)?,
        bitrate_kbps: row.get(11)?,
        bit_depth: row.get(12)?,
        sample_rate_hz: row.get(13)?,
        channels: row.get(14)?,
        container: row.get(15)?,
        part_key: row.get(16)?,
        local_path: row.get(17)?,
        file_size_bytes: row.get::<_, i64>(18)?.max(0) as u64,
        cover_path: row.get(19)?,
        downloaded_at: row.get(20)?,
    })
}

pub fn downloaded_record_to_track(rec: DownloadedTrackRecord) -> Track {
    let key = match rec.provider {
        MediaProvider::Plex => format!("/library/metadata/{}", rec.rating_key),
        MediaProvider::Jellyfin => format!("/Items/{}", rec.rating_key.trim_start_matches("jf:")),
    };
    Track {
        provider: rec.provider,
        rating_key: rec.rating_key,
        key,
        album_rating_key: rec.album_rating_key,
        artist_rating_key: rec.artist_rating_key,
        title: rec.title,
        artist_name: rec.artist_name,
        album_title: rec.album_title,
        track_index: rec.track_index,
        disc_index: rec.disc_index,
        duration_ms: rec.duration_ms,
        thumb_key: None,
        part_key: rec.part_key,
        file_size_bytes: Some(rec.file_size_bytes),
        specs: AudioSpecs {
            codec: rec.codec,
            bitrate_kbps: rec.bitrate_kbps,
            bit_depth: rec.bit_depth,
            sample_rate_hz: rec.sample_rate_hz,
            channels: rec.channels,
            container: rec.container,
        },
        is_local: true,
        local_path: Some(rec.local_path),
        cover_path: rec.cover_path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_record(provider: MediaProvider, rating_key: &str, album_key: &str) -> DownloadedTrackRecord {
        DownloadedTrackRecord {
            provider,
            rating_key: rating_key.to_string(),
            album_rating_key: Some(album_key.to_string()),
            artist_rating_key: Some("100".to_string()),
            title: "Ten-Day Interval".to_string(),
            artist_name: "Tortoise".to_string(),
            album_title: "TNT".to_string(),
            track_index: Some(1),
            disc_index: Some(1),
            duration_ms: 265_000,
            codec: "flac".to_string(),
            bitrate_kbps: Some(1850),
            bit_depth: Some(24),
            sample_rate_hz: Some(96_000),
            channels: Some(2),
            container: Some("flac".to_string()),
            part_key: "/library/parts/1/1/file.flac".to_string(),
            local_path: format!("/tmp/{rating_key}.flac"),
            file_size_bytes: 54_000_000,
            cover_path: Some("/tmp/tnt.jpg".to_string()),
            downloaded_at: 1_700_000_000,
        }
    }

    #[test]
    fn test_upsert_resolve_and_disk_usage() {
        let db = Database::open_in_memory().unwrap();
        let rec = sample_record(MediaProvider::Plex, "501", "200");
        db.upsert_downloaded_track(&rec).unwrap();

        let fetched = db.get_downloaded_track("501").unwrap().expect("track found");
        assert_eq!(fetched.provider, MediaProvider::Plex);
        assert_eq!(fetched.title, "Ten-Day Interval");

        let albums = db.list_downloaded_albums().unwrap();
        assert_eq!(albums.len(), 1);
        assert_eq!(albums[0].title, "TNT");
        assert_eq!(albums[0].codec_summary.as_deref(), Some("FLAC 24/96"));

        let usage = db.get_disk_usage().unwrap();
        assert_eq!(usage.track_count, 1);
        assert_eq!(usage.album_count, 1);
        assert_eq!(usage.audio_bytes, 54_000_000);
    }

    #[test]
    fn test_plex_and_jellyfin_coexist_without_collision() {
        let db = Database::open_in_memory().unwrap();
        db.upsert_downloaded_track(&sample_record(MediaProvider::Plex, "501", "200"))
            .unwrap();
        db.upsert_downloaded_track(&sample_record(MediaProvider::Jellyfin, "jf:501", "jf:200"))
            .unwrap();

        let albums = db.list_downloaded_albums().unwrap();
        assert_eq!(albums.len(), 2);
        assert_eq!(db.search_offline_tracks("Ten-Day", Some(MediaProvider::Plex)).unwrap().len(), 1);
        assert_eq!(db.search_offline_tracks("Ten-Day", Some(MediaProvider::Jellyfin)).unwrap().len(), 1);
        assert_eq!(db.search_offline_tracks("Ten-Day", None).unwrap().len(), 2);
    }

    #[test]
    fn test_settings_roundtrip() {
        let db = Database::open_in_memory().unwrap();
        assert_eq!(db.get_setting("offline_only").unwrap(), None);
        db.set_setting("offline_only", "true").unwrap();
        assert_eq!(db.get_setting("offline_only").unwrap().as_deref(), Some("true"));
        db.delete_setting("offline_only").unwrap();
        assert_eq!(db.get_setting("offline_only").unwrap(), None);
    }

    #[test]
    fn test_delete_album_cleans_summary() {
        let db = Database::open_in_memory().unwrap();
        db.upsert_downloaded_track(&sample_record(MediaProvider::Plex, "501", "200")).unwrap();
        db.upsert_downloaded_track(&sample_record(MediaProvider::Plex, "502", "200")).unwrap();
        assert_eq!(db.count_downloaded_tracks_for_album("200").unwrap(), 2);
        let removed = db.delete_downloaded_album("200").unwrap();
        assert_eq!(removed, 2);
        assert!(db.list_downloaded_albums().unwrap().is_empty());
    }
}
