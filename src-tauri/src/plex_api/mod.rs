pub mod library;
pub mod timeline;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use reqwest::{Client, RequestBuilder};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::models::{
    ConnectionStatusEvent, PlexConnection, PlexPinAuth, PlexPinPollResult, PlexServer, PlexSession,
};

const PLEX_PRODUCT: &str = "Limusc";
const PLEX_VERSION: &str = "0.1.2";
const PLEX_PLATFORM: &str = "Linux";
const PLEX_DEVICE: &str = "Linux Desktop";
const PLEX_TV_BASE: &str = "https://plex.tv";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct PersistedAuth {
    token: Option<String>,
    username: Option<String>,
    email: Option<String>,
    active_server_id: Option<String>,
    active_server_name: Option<String>,
    active_server_uri: Option<String>,
    active_server_local: bool,
    active_server_relay: bool,
    music_section_key: Option<String>,
}

#[derive(Debug)]
struct PlexInner {
    auth: PersistedAuth,
    active_server: Option<PlexServer>,
    offline_only: bool,
    servers: Vec<PlexServer>,
}

#[derive(Clone)]
pub struct PlexClient {
    http: Client,
    client_id: String,
    auth_file: PathBuf,
    db: Database,
    inner: Arc<RwLock<PlexInner>>,
}

#[derive(Debug, Deserialize)]
struct PinApiResponse {
    id: u64,
    code: String,
    #[serde(rename = "authToken")]
    auth_token: Option<String>,
    #[serde(rename = "expiresIn")]
    expires_in: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct PlexUserResponse {
    username: Option<String>,
    title: Option<String>,
    email: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PlexResource {
    name: String,
    provides: String,
    #[serde(rename = "clientIdentifier")]
    client_identifier: String,
    #[serde(default)]
    owned: bool,
    #[serde(default)]
    connections: Vec<PlexResourceConnection>,
}

#[derive(Debug, Deserialize)]
struct PlexResourceConnection {
    protocol: String,
    address: String,
    port: u16,
    uri: String,
    #[serde(default)]
    local: bool,
    #[serde(default)]
    relay: bool,
}

impl PlexClient {
    pub fn new(db: Database) -> AppResult<Self> {
        let http = Client::builder()
            .timeout(Duration::from_secs(15))
            .build()
            .map_err(|e| AppError::Plex(e.to_string()))?;

        let client_id = match db.get_setting("plex_client_id")? {
            Some(existing) if !existing.trim().is_empty() => existing,
            _ => {
                let generated = Uuid::new_v4().to_string();
                db.set_setting("plex_client_id", &generated)?;
                generated
            }
        };

        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from(".config"))
            .join("limusc");
        std::fs::create_dir_all(&config_dir)?;
        let auth_file = config_dir.join("auth.json");

        let auth = Self::load_auth_file(&auth_file).unwrap_or_default();
        let offline_only = db
            .get_setting("offline_only")?
            .map(|v| v == "true")
            .unwrap_or(false);

        let active_server = if let (Some(id), Some(name), Some(uri)) = (
            auth.active_server_id.clone(),
            auth.active_server_name.clone(),
            auth.active_server_uri.clone(),
        ) {
            Some(PlexServer {
                client_identifier: id,
                name,
                owned: true,
                active_uri: Some(uri.clone()),
                is_local: auth.active_server_local,
                is_relay: auth.active_server_relay,
                connections: vec![PlexConnection {
                    uri,
                    local: auth.active_server_local,
                    relay: auth.active_server_relay,
                    protocol: "https".to_string(),
                    address: String::new(),
                    port: 32400,
                    reachable: false,
                    latency_ms: None,
                }],
            })
        } else {
            None
        };

        Ok(Self {
            http,
            client_id,
            auth_file,
            db,
            inner: Arc::new(RwLock::new(PlexInner {
                auth,
                active_server,
                offline_only,
                servers: Vec::new(),
            })),
        })
    }

    fn load_auth_file(path: &PathBuf) -> Option<PersistedAuth> {
        let data = std::fs::read_to_string(path).ok()?;
        serde_json::from_str(&data).ok()
    }

    fn save_auth_file(&self, auth: &PersistedAuth) -> AppResult<()> {
        let json = serde_json::to_string_pretty(auth)?;
        std::fs::write(&self.auth_file, json)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&self.auth_file, std::fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }

    pub(crate) fn apply_plex_headers(&self, req: RequestBuilder, token: Option<&str>) -> RequestBuilder {
        let mut r = req
            .header("Accept", "application/json")
            .header("X-Plex-Client-Identifier", &self.client_id)
            .header("X-Plex-Product", PLEX_PRODUCT)
            .header("X-Plex-Version", PLEX_VERSION)
            .header("X-Plex-Platform", PLEX_PLATFORM)
            .header("X-Plex-Device", PLEX_DEVICE)
            .header("X-Plex-Device-Name", PLEX_DEVICE);
        if let Some(t) = token {
            r = r.header("X-Plex-Token", t);
        }
        r
    }

    pub fn client_id(&self) -> &str {
        &self.client_id
    }

    pub fn http(&self) -> &Client {
        &self.http
    }

    pub async fn token(&self) -> Option<String> {
        self.inner.read().await.auth.token.clone()
    }

    pub async fn is_offline_only(&self) -> bool {
        self.inner.read().await.offline_only
    }

    pub async fn set_offline_only(&self, offline: bool) -> AppResult<ConnectionStatusEvent> {
        self.db
            .set_setting("offline_only", if offline { "true" } else { "false" })?;
        let mut inner = self.inner.write().await;
        inner.offline_only = offline;
        Ok(Self::build_connection_status(&inner, None))
    }

    pub async fn is_connected(&self) -> bool {
        let inner = self.inner.read().await;
        !inner.offline_only
            && inner.auth.token.is_some()
            && inner
                .active_server
                .as_ref()
                .and_then(|s| s.active_uri.as_ref())
                .is_some()
    }

    pub async fn connection_status(&self) -> ConnectionStatusEvent {
        let inner = self.inner.read().await;
        Self::build_connection_status(&inner, None)
    }

    fn build_connection_status(inner: &PlexInner, msg: Option<String>) -> ConnectionStatusEvent {
        if inner.offline_only {
            return ConnectionStatusEvent {
                connected: false,
                plex_connected: false,
                jellyfin_connected: false,
                server_name: inner.active_server.as_ref().map(|s| s.name.clone()),
                jellyfin_server_name: None,
                is_local: false,
                is_relay: false,
                offline_only: true,
                message: msg.or_else(|| Some("Modo Solo Offline activo".to_string())),
            };
        }
        if let Some(ref srv) = inner.active_server {
            let connected = inner.auth.token.is_some() && srv.active_uri.is_some();
            ConnectionStatusEvent {
                connected,
                plex_connected: connected,
                jellyfin_connected: false,
                server_name: Some(srv.name.clone()),
                jellyfin_server_name: None,
                is_local: srv.is_local,
                is_relay: srv.is_relay,
                offline_only: false,
                message: msg,
            }
        } else {
            ConnectionStatusEvent {
                connected: false,
                plex_connected: false,
                jellyfin_connected: false,
                server_name: None,
                jellyfin_server_name: None,
                is_local: false,
                is_relay: false,
                offline_only: false,
                message: msg.or_else(|| Some("Sin servidor Plex seleccionado".to_string())),
            }
        }
    }

    pub async fn session(&self) -> PlexSession {
        let inner = self.inner.read().await;
        PlexSession {
            authenticated: inner.auth.token.is_some(),
            client_id: self.client_id.clone(),
            username: inner.auth.username.clone(),
            active_server: inner.active_server.clone(),
            music_section_key: inner.auth.music_section_key.clone(),
            offline_only: inner.offline_only,
            audio_backend: if cfg!(feature = "mpv") {
                "libmpv".to_string()
            } else {
                "stub (mpv no compilado)".to_string()
            },
        }
    }

    pub async fn start_pin_auth(&self) -> AppResult<PlexPinAuth> {
        let url = format!("{PLEX_TV_BASE}/api/v2/pins?strong=true");
        let resp = self
            .apply_plex_headers(self.http.post(&url), None)
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(AppError::Auth(format!(
                "No se pudo solicitar PIN ({status}): {text}"
            )));
        }

        let pin: PinApiResponse = resp.json().await?;
        let auth_url = format!(
            "https://app.plex.tv/auth#?clientID={}&code={}&context%5Bdevice%5D%5Bproduct%5D={}",
            urlencoding::encode(&self.client_id),
            urlencoding::encode(&pin.code),
            urlencoding::encode(PLEX_PRODUCT),
        );

        Ok(PlexPinAuth {
            id: pin.id,
            code: pin.code,
            auth_url,
            expires_in: pin.expires_in,
        })
    }

    pub async fn poll_pin_auth(&self, pin_id: u64) -> AppResult<PlexPinPollResult> {
        let url = format!("{PLEX_TV_BASE}/api/v2/pins/{pin_id}");
        let resp = self
            .apply_plex_headers(self.http.get(&url), None)
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            return Err(AppError::Auth(format!("Error consultando PIN ({status})")));
        }

        let pin: PinApiResponse = resp.json().await?;
        let Some(token) = pin.auth_token.filter(|t| !t.trim().is_empty()) else {
            return Ok(PlexPinPollResult {
                authenticated: false,
                username: None,
                email: None,
            });
        };

        let user = self.fetch_user_profile(&token).await.ok();
        let username = user
            .as_ref()
            .and_then(|u| u.username.clone().or_else(|| u.title.clone()));
        let email = user.as_ref().and_then(|u| u.email.clone());

        let mut inner = self.inner.write().await;
        inner.auth.token = Some(token);
        inner.auth.username = username.clone();
        inner.auth.email = email.clone();
        self.save_auth_file(&inner.auth)?;

        Ok(PlexPinPollResult {
            authenticated: true,
            username,
            email,
        })
    }

    async fn fetch_user_profile(&self, token: &str) -> AppResult<PlexUserResponse> {
        let url = format!("{PLEX_TV_BASE}/api/v2/user");
        let resp = self
            .apply_plex_headers(self.http.get(&url), Some(token))
            .send()
            .await?;
        if !resp.status().is_success() {
            return Err(AppError::Auth("No se pudo obtener perfil de usuario".into()));
        }
        Ok(resp.json().await?)
    }

    pub async fn logout(&self) -> AppResult<()> {
        let mut inner = self.inner.write().await;
        inner.auth = PersistedAuth::default();
        inner.active_server = None;
        inner.servers.clear();
        let _ = std::fs::remove_file(&self.auth_file);
        Ok(())
    }

    pub async fn discover_servers(&self) -> AppResult<Vec<PlexServer>> {
        let token = self
            .token()
            .await
            .ok_or_else(|| AppError::Auth("Inicia sesión en Plex primero".into()))?;

        let url = format!("{PLEX_TV_BASE}/api/v2/resources?includeHttps=1&includeRelay=1");
        let resp = self
            .apply_plex_headers(self.http.get(&url), Some(&token))
            .send()
            .await?;

        if !resp.status().is_success() {
            return Err(AppError::Plex(format!(
                "Error descubriendo servidores ({})",
                resp.status()
            )));
        }

        let resources: Vec<PlexResource> = resp.json().await?;
        let mut servers = Vec::new();

        for res in resources {
            if !res.provides.split(',').any(|p| p.trim() == "server") {
                continue;
            }
            let mut conns: Vec<PlexConnection> = res
                .connections
                .into_iter()
                .map(|c| PlexConnection {
                    uri: c.uri.trim_end_matches('/').to_string(),
                    local: c.local,
                    relay: c.relay,
                    protocol: c.protocol,
                    address: c.address,
                    port: c.port,
                    reachable: false,
                    latency_ms: None,
                })
                .collect();

            // Priority: local direct > remote direct > relay
            conns.sort_by_key(|c| (c.relay, !c.local, c.protocol != "https"));

            let mut active_uri = None;
            let mut is_local = false;
            let mut is_relay = false;

            for conn in &mut conns {
                if let Some(latency) = self.probe_server_uri(&conn.uri, &token).await {
                    conn.reachable = true;
                    conn.latency_ms = Some(latency);
                    if active_uri.is_none() {
                        active_uri = Some(conn.uri.clone());
                        is_local = conn.local;
                        is_relay = conn.relay;
                    }
                }
            }

            if active_uri.is_none() {
                if let Some(first) = conns.first() {
                    active_uri = Some(first.uri.clone());
                    is_local = first.local;
                    is_relay = first.relay;
                }
            }

            servers.push(PlexServer {
                client_identifier: res.client_identifier,
                name: res.name,
                owned: res.owned,
                active_uri,
                is_local,
                is_relay,
                connections: conns,
            });
        }

        // Put servers with reachable local connections first
        servers.sort_by_key(|s| {
            let has_reachable = s.connections.iter().any(|c| c.reachable);
            (!has_reachable, s.is_relay, !s.is_local, !s.owned)
        });

        let mut inner = self.inner.write().await;
        inner.servers = servers.clone();
        if inner.active_server.is_none() {
            if let Some(best) = servers.iter().find(|s| s.active_uri.is_some()) {
                inner.active_server = Some(best.clone());
                inner.auth.active_server_id = Some(best.client_identifier.clone());
                inner.auth.active_server_name = Some(best.name.clone());
                inner.auth.active_server_uri = best.active_uri.clone();
                inner.auth.active_server_local = best.is_local;
                inner.auth.active_server_relay = best.is_relay;
                let _ = self.save_auth_file(&inner.auth);
            }
        }
        Ok(servers)
    }

    async fn probe_server_uri(&self, uri: &str, token: &str) -> Option<u64> {
        let probe_url = format!("{uri}/identity");
        let start = Instant::now();
        let res = self
            .apply_plex_headers(
                self.http.get(&probe_url).timeout(Duration::from_millis(2500)),
                Some(token),
            )
            .send()
            .await
            .ok()?;
        if res.status().is_success() {
            Some(start.elapsed().as_millis() as u64)
        } else {
            None
        }
    }

    pub async fn select_server(&self, server_id: &str) -> AppResult<PlexServer> {
        let server = {
            let inner = self.inner.read().await;
            inner
                .servers
                .iter()
                .find(|s| s.client_identifier == server_id)
                .cloned()
        }
        .ok_or_else(|| AppError::Plex(format!("Servidor {server_id} no encontrado")))?;

        let mut inner = self.inner.write().await;
        inner.active_server = Some(server.clone());
        inner.auth.active_server_id = Some(server.client_identifier.clone());
        inner.auth.active_server_name = Some(server.name.clone());
        inner.auth.active_server_uri = server.active_uri.clone();
        inner.auth.active_server_local = server.is_local;
        inner.auth.active_server_relay = server.is_relay;
        inner.auth.music_section_key = None;
        self.save_auth_file(&inner.auth)?;
        drop(inner);

        // Try discovering music section eagerly
        let _ = self.discover_music_section().await;
        Ok(server)
    }

    pub async fn active_endpoint(&self) -> AppResult<(String, String)> {
        let inner = self.inner.read().await;
        if inner.offline_only {
            return Err(AppError::OfflineTrackUnavailable(
                "Modo Solo Offline activo".into(),
            ));
        }
        let token = inner
            .auth
            .token
            .clone()
            .ok_or_else(|| AppError::Auth("No autenticado en Plex".into()))?;
        let uri = inner
            .active_server
            .as_ref()
            .and_then(|s| s.active_uri.clone())
            .ok_or_else(|| AppError::Plex("Ningún servidor Plex seleccionado".into()))?;
        Ok((uri, token))
    }

    pub async fn music_section_key(&self) -> AppResult<String> {
        if let Some(existing) = self.inner.read().await.auth.music_section_key.clone() {
            return Ok(existing);
        }
        let section = self.discover_music_section().await?;
        Ok(section.key)
    }

    pub async fn get_json<T: serde::de::DeserializeOwned>(&self, path: &str) -> AppResult<T> {
        let (base_uri, token) = self.active_endpoint().await?;
        let sep = if path.contains('?') { '&' } else { '?' };
        let url = format!("{base_uri}{path}{sep}X-Plex-Token={}", urlencoding::encode(&token));
        let resp = self
            .apply_plex_headers(self.http.get(&url), Some(&token))
            .send()
            .await?;
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(AppError::Plex(format!("Plex {path} falló ({status}): {text}")));
        }
        Ok(resp.json().await?)
    }

    pub async fn build_direct_play_url(&self, part_key: &str) -> AppResult<String> {
        let (base_uri, token) = self.active_endpoint().await?;
        let key = if part_key.starts_with('/') {
            part_key.to_string()
        } else {
            format!("/{part_key}")
        };
        let sep = if key.contains('?') { '&' } else { '?' };
        Ok(format!(
            "{base_uri}{key}{sep}X-Plex-Token={}",
            urlencoding::encode(&token)
        ))
    }

    pub async fn build_thumb_url(&self, thumb_key: &str, size: u32) -> AppResult<String> {
        let (base_uri, token) = self.active_endpoint().await?;
        let encoded_thumb = urlencoding::encode(thumb_key);
        Ok(format!(
            "{base_uri}/photo/:/transcode?width={size}&height={size}&minSize=1&upscale=1&url={encoded_thumb}&X-Plex-Token={}",
            urlencoding::encode(&token)
        ))
    }

    pub(crate) async fn set_music_section_key(&self, key: String) -> AppResult<()> {
        let mut inner = self.inner.write().await;
        inner.auth.music_section_key = Some(key);
        self.save_auth_file(&inner.auth)
    }

    pub fn db(&self) -> &Database {
        &self.db
    }
}
