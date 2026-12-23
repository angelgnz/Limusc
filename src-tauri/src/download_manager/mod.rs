pub mod micro_cover;

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use futures_util::StreamExt;
use tauri::{AppHandle, Emitter};
use tokio::io::AsyncWriteExt;
use tokio::sync::{mpsc, Semaphore};
use tracing::{debug, error, info};

use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::models::{
    Album, CoverAsset, DownloadProgressEvent, DownloadStatus, DownloadedTrackRecord, Track,
};
use crate::providers::MediaHub;

const MAX_CONCURRENT_DOWNLOADS: usize = 2;
const MAX_CONCURRENT_COVER_FETCHES: usize = 6;

#[derive(Debug)]
struct DownloadJob {
    track: Track,
    album_meta: Option<Album>,
}

pub fn cover_cache_key(thumb_key: &str, size: u32) -> String {
    if size <= 256 {
        thumb_key.to_string()
    } else {
        format!("{thumb_key}@{size}")
    }
}

#[derive(Clone)]
pub struct DownloadManager {
    tx: mpsc::UnboundedSender<DownloadJob>,
    cover_semaphore: Arc<Semaphore>,
    db: Database,
    hub: MediaHub,
    app: AppHandle,
}

impl DownloadManager {
    pub fn spawn(app: AppHandle, db: Database, hub: MediaHub) -> Self {
        let (tx, mut rx) = mpsc::unbounded_channel::<DownloadJob>();
        let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_DOWNLOADS));
        let cover_semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_COVER_FETCHES));

        let mgr = Self {
            tx,
            cover_semaphore,
            db: db.clone(),
            hub: hub.clone(),
            app: app.clone(),
        };

        // Low-priority background backfill for already-cached covers missing micro_cover.
        let bf_app = app.clone();
        let bf_db = db.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(800)).await;
            for _ in 0..25 {
                let db_list = bf_db.clone();
                let missing = match tokio::task::spawn_blocking(move || {
                    db_list.list_covers_missing_micro(40)
                })
                .await
                {
                    Ok(Ok(rows)) => rows,
                    _ => break,
                };
                if missing.is_empty() {
                    break;
                }
                let db_work = bf_db.clone();
                let batch = tokio::task::spawn_blocking(move || {
                    let mut out = HashMap::new();
                    for (thumb_key, local_path) in missing {
                        let Ok(bytes) = std::fs::read(&local_path) else {
                            continue;
                        };
                        if let Some(uri) = micro_cover::build_micro_cover_data_uri(&bytes) {
                            let _ = db_work.set_cover_micro(&thumb_key, &uri);
                            out.insert(thumb_key, uri);
                        }
                    }
                    out
                })
                .await
                .unwrap_or_default();
                if !batch.is_empty() {
                    let _ = bf_app.emit("covers:placeholders", &batch);
                } else {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(15)).await;
            }
        });

        tauri::async_runtime::spawn(async move {
            while let Some(job) = rx.recv().await {
                let permit = semaphore.clone().acquire_owned().await;
                let Ok(permit) = permit else { break };
                let app_c = app.clone();
                let db_c = db.clone();
                let hub_c = hub.clone();

                tauri::async_runtime::spawn(async move {
                    let _permit = permit;
                    if let Err(err) = execute_download(&app_c, &db_c, &hub_c, &job).await {
                        error!("Download failed for {}: {err}", job.track.title);
                        let _ = app_c.emit(
                            "download:progress",
                            DownloadProgressEvent {
                                rating_key: job.track.rating_key.clone(),
                                album_rating_key: job.track.album_rating_key.clone(),
                                title: job.track.title.clone(),
                                status: DownloadStatus::Failed,
                                bytes_downloaded: 0,
                                total_bytes: job.track.file_size_bytes.unwrap_or(0),
                                percent: 0.0,
                                error: Some(err.to_string()),
                            },
                        );
                    }
                });
            }
        });

        mgr
    }

    pub fn enqueue_track(&self, track: Track, album_meta: Option<Album>) -> AppResult<()> {
        let _ = self.app.emit(
            "download:progress",
            DownloadProgressEvent {
                rating_key: track.rating_key.clone(),
                album_rating_key: track.album_rating_key.clone(),
                title: track.title.clone(),
                status: DownloadStatus::Queued,
                bytes_downloaded: 0,
                total_bytes: track.file_size_bytes.unwrap_or(0),
                percent: 0.0,
                error: None,
            },
        );
        self.tx
            .send(DownloadJob { track, album_meta })
            .map_err(|_| AppError::Download("Cola de descargas cerrada".into()))
    }

    pub fn enqueue_album(&self, album: Album, tracks: Vec<Track>) -> AppResult<usize> {
        let count = tracks.len();
        for track in tracks {
            self.enqueue_track(track, Some(album.clone()))?;
        }
        Ok(count)
    }

    /// Lightweight disk cache for cover thumbnails only (never audio).
    pub async fn get_or_fetch_cover(&self, thumb_key: &str, size: u32) -> AppResult<CoverAsset> {
        let cache_key = cover_cache_key(thumb_key, size);
        let db = self.db.clone();
        let key = cache_key.clone();
        let existing = tokio::task::spawn_blocking(move || db.get_cached_cover_entry(&key))
            .await
            .map_err(|e| AppError::Download(e.to_string()))??;
        if let Some((path, micro)) = existing {
            if size <= 256 && micro.is_none() {
                let db_m = self.db.clone();
                let key_m = cache_key.clone();
                let path_m = path.clone();
                let generated = tokio::task::spawn_blocking(move || {
                    let bytes = std::fs::read(&path_m).ok()?;
                    let uri = micro_cover::build_micro_cover_data_uri(&bytes)?;
                    let _ = db_m.set_cover_micro(&key_m, &uri);
                    Some(uri)
                })
                .await
                .unwrap_or(None);
                return Ok(CoverAsset {
                    path,
                    placeholder: generated,
                });
            }
            return Ok(CoverAsset {
                path,
                placeholder: micro,
            });
        }

        let _permit = self
            .cover_semaphore
            .acquire()
            .await
            .map_err(|_| AppError::Download("Semáforo de carátulas cerrado".into()))?;

        let db = self.db.clone();
        let key = cache_key.clone();
        let existing = tokio::task::spawn_blocking(move || db.get_cached_cover_entry(&key))
            .await
            .map_err(|e| AppError::Download(e.to_string()))??;
        if let Some((path, micro)) = existing {
            return Ok(CoverAsset {
                path,
                placeholder: micro,
            });
        }

        fetch_and_cache_cover(&self.db, &self.hub, thumb_key, &cache_key, size).await
    }
}

fn sanitize_segment(input: &str) -> String {
    let out: String = input
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if out.is_empty() {
        "item".to_string()
    } else {
        out
    }
}

fn hash_key(key: &str) -> String {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

async fn fetch_and_cache_cover(
    db: &Database,
    hub: &MediaHub,
    thumb_key: &str,
    cache_key: &str,
    size: u32,
) -> AppResult<CoverAsset> {
    let url = hub.build_thumb_url(thumb_key, size).await?;
    let resp = hub.plex.http().get(&url).send().await?;
    if !resp.status().is_success() {
        return Err(AppError::Download(format!(
            "No se pudo descargar carátula ({})",
            resp.status()
        )));
    }
    let bytes = resp.bytes().await?;
    let file_name = format!("{}_{size}.jpg", hash_key(thumb_key));
    let dest: PathBuf = db.covers_dir().join(file_name);
    tokio::fs::write(&dest, &bytes).await?;
    let dest_str = dest.to_string_lossy().into_owned();
    let db_c = db.clone();
    let key_c = cache_key.to_string();
    let path_c = dest_str.clone();
    let byte_size = bytes.len() as u64;
    let should_gen_micro = size <= 256;
    let placeholder = tokio::task::spawn_blocking(move || -> AppResult<Option<String>> {
        let micro = if should_gen_micro {
            micro_cover::build_micro_cover_data_uri(&bytes)
        } else {
            None
        };
        db_c.upsert_cached_cover(&key_c, &path_c, byte_size, micro.as_deref())?;
        Ok(micro)
    })
    .await
    .map_err(|e| AppError::Download(e.to_string()))??;
    Ok(CoverAsset {
        path: dest_str,
        placeholder,
    })
}

async fn execute_download(
    app: &AppHandle,
    db: &Database,
    hub: &MediaHub,
    job: &DownloadJob,
) -> AppResult<()> {
    let track = &job.track;
    let url = hub.build_direct_play_url(track).await?;
    let resp = hub.plex.http().get(&url).send().await?;
    if !resp.status().is_success() {
        return Err(AppError::Download(format!(
            "Servidor respondió {} al descargar {}",
            resp.status(),
            track.title
        )));
    }

    let total_bytes = resp
        .content_length()
        .or(track.file_size_bytes)
        .unwrap_or(0);

    let ext = track
        .specs
        .container
        .as_deref()
        .or_else(|| {
            Path::new(&track.part_key)
                .extension()
                .and_then(|e| e.to_str())
        })
        .unwrap_or("flac");

    let provider_dir = track.provider.as_str();
    let artist_dir = sanitize_segment(track.artist_rating_key.as_deref().unwrap_or("artist"));
    let album_dir = sanitize_segment(track.album_rating_key.as_deref().unwrap_or("album"));
    let target_dir = db.downloads_dir().join(provider_dir).join(artist_dir).join(album_dir);
    tokio::fs::create_dir_all(&target_dir).await?;

    let final_path = target_dir.join(format!("{}.{}", sanitize_segment(&track.rating_key), ext));
    let part_path = target_dir.join(format!("{}.{}.part", sanitize_segment(&track.rating_key), ext));

    let mut file = tokio::fs::File::create(&part_path).await?;
    let mut stream = resp.bytes_stream();
    let mut downloaded: u64 = 0;
    let mut last_emit = Instant::now() - Duration::from_secs(1);

    while let Some(chunk_res) = stream.next().await {
        let chunk = chunk_res.map_err(|e| AppError::Download(e.to_string()))?;
        file.write_all(&chunk).await?;
        downloaded += chunk.len() as u64;

        let now = Instant::now();
        if now.duration_since(last_emit) >= Duration::from_millis(150) {
            last_emit = now;
            let percent = if total_bytes > 0 {
                (downloaded as f32 / total_bytes as f32 * 100.0).min(99.9)
            } else {
                0.0
            };
            let _ = app.emit(
                "download:progress",
                DownloadProgressEvent {
                    rating_key: track.rating_key.clone(),
                    album_rating_key: track.album_rating_key.clone(),
                    title: track.title.clone(),
                    status: DownloadStatus::Downloading,
                    bytes_downloaded: downloaded,
                    total_bytes,
                    percent,
                    error: None,
                },
            );
        }
    }

    file.flush().await?;
    drop(file);
    tokio::fs::rename(&part_path, &final_path).await?;

    let cover_path = if let Some(ref thumb) = track.thumb_key.as_ref().or_else(|| {
        job.album_meta.as_ref().and_then(|a| a.thumb_key.as_ref())
    }) {
        match fetch_and_cache_cover(db, hub, thumb, &cover_cache_key(thumb, 512), 512).await {
            Ok(asset) => Some(asset.path),
            Err(err) => {
                debug!("Cover fetch skipped during download: {err}");
                None
            }
        }
    } else {
        None
    };

    let record = DownloadedTrackRecord {
        provider: track.provider,
        rating_key: track.rating_key.clone(),
        album_rating_key: track.album_rating_key.clone(),
        artist_rating_key: track.artist_rating_key.clone(),
        title: track.title.clone(),
        artist_name: track.artist_name.clone(),
        album_title: track.album_title.clone(),
        track_index: track.track_index,
        disc_index: track.disc_index,
        duration_ms: track.duration_ms,
        codec: track.specs.codec.clone(),
        bitrate_kbps: track.specs.bitrate_kbps,
        bit_depth: track.specs.bit_depth,
        sample_rate_hz: track.specs.sample_rate_hz,
        channels: track.specs.channels,
        container: track.specs.container.clone(),
        part_key: track.part_key.clone(),
        local_path: final_path.to_string_lossy().into_owned(),
        file_size_bytes: downloaded,
        cover_path: cover_path.clone(),
        downloaded_at: now_unix(),
    };
    db.upsert_downloaded_track(&record)?;

    if let (Some(ref album_key), Some(ref album)) = (&track.album_rating_key, &job.album_meta) {
        let _ = db.refresh_downloaded_album_summary(
            album.provider,
            album_key,
            album.artist_rating_key.as_deref(),
            &album.artist_name,
            &album.title,
            album.year,
            album.thumb_key.as_deref(),
            cover_path.as_deref(),
            Some(album.leaf_count),
        );
    }

    info!(
        "Downloaded {} ({} bytes) -> {}",
        track.title, downloaded, record.local_path
    );
    let _ = app.emit(
        "download:progress",
        DownloadProgressEvent {
            rating_key: track.rating_key.clone(),
            album_rating_key: track.album_rating_key.clone(),
            title: track.title.clone(),
            status: DownloadStatus::Completed,
            bytes_downloaded: downloaded,
            total_bytes: downloaded.max(total_bytes),
            percent: 100.0,
            error: None,
        },
    );

    Ok(())
}
