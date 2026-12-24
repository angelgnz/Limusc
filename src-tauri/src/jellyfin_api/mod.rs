pub mod library;
pub mod timeline;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use reqwest::{Client, RequestBuilder};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::models::{
    JellyfinPublicInfo, JellyfinQuickConnectInit, JellyfinQuickConnectPoll, JellyfinSession,
};

const JF_CLIENT: &str = "Limusc";
const JF_DEVICE: &str = "Linux Desktop";
const JF_VERSION: &str = "0.1.1";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct PersistedJellyfinAuth {
    server_url: Option<String>,
    server_id: Option<String>,
    server_name: Option<String>,
    access_token: Option<String>,
    user_id: Option<String>,
    username: Option<String>,
}

#[derive(Debug)]
struct JellyfinInner {
    auth: PersistedJellyfinAuth,
}

#[derive(Clone)]
pub struct JellyfinClient {
    http: Client,
    device_id: String,
    auth_file: PathBuf,
    db: Database,
    inner: Arc<RwLock<JellyfinInner>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct PublicSystemInfoApi {
    server_name: Option<String>,
    id: Option<String>,
    version: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct QuickConnectResultApi {
    authenticated: Option<bool>,
    secret: String,
    code: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct AuthResultApi {
    access_token: String,
    server_id: Option<String>,
    user: Option<AuthUserApi>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct AuthUserApi {
    id: String,
    name: Option<String>,
}

pub fn normalize_server_url(raw: &str) -> AppResult<String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(AppError::Config("Ingresa la URL del servidor Jellyfin".into()));
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        Ok(trimmed.to_string())
    } else {
        Ok(format!("http://{trimmed}"))
    }
}

impl JellyfinClient {
    pub fn new(db: Database) -> AppResult<Self> {
        let http = Client::builder()
            .timeout(Duration::from_secs(15))
            .build()
            .map_err(|e| AppError::Plex(e.to_string()))?;

        let device_id = match db.get_setting("jellyfin_device_id")? {
            Some(existing) if !existing.trim().is_empty() => existing,
            _ => {
                let generated = Uuid::new_v4().to_string();
                db.set_setting("jellyfin_device_id", &generated)?;
                generated
            }
        };

        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from(".config"))
            .join("limusc");
        std::fs::create_dir_all(&config_dir)?;
        let auth_file = config_dir.join("jellyfin.json");

        let auth = std::fs::read_to_string(&auth_file)
            .ok()
            .and_then(|raw| serde_json::from_str::<PersistedJellyfinAuth>(&raw).ok())
            .unwrap_or_default();

        Ok(Self {
            http,
            device_id,
            auth_file,
            db,
            inner: Arc::new(RwLock::new(JellyfinInner { auth })),
        })
    }

    fn save_auth_file(&self, auth: &PersistedJellyfinAuth) -> AppResult<()> {
        let json = serde_json::to_string_pretty(auth)?;
        std::fs::write(&self.auth_file, json)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&self.auth_file, std::fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }

    pub(crate) fn apply_headers(&self, req: RequestBuilder, token: Option<&str>) -> RequestBuilder {
        let mut auth = format!(
            "MediaBrowser Client=\"{JF_CLIENT}\", Device=\"{JF_DEVICE}\", DeviceId=\"{}\", Version=\"{JF_VERSION}\"",
            self.device_id
        );
        if let Some(tok) = token {
            auth.push_str(&format!(", Token=\"{tok}\""));
        }
        req.header("Accept", "application/json")
            .header("Authorization", auth)
    }

    pub fn http(&self) -> &Client {
        &self.http
    }

    pub fn db(&self) -> &Database {
        &self.db
    }

    pub async fn session(&self) -> JellyfinSession {
        let inner = self.inner.read().await;
        JellyfinSession {
            authenticated: inner.auth.access_token.is_some()
                && inner.auth.server_url.is_some()
                && inner.auth.user_id.is_some(),
            server_url: inner.auth.server_url.clone(),
            server_id: inner.auth.server_id.clone(),
            server_name: inner.auth.server_name.clone(),
            user_id: inner.auth.user_id.clone(),
            username: inner.auth.username.clone(),
        }
    }

    pub async fn is_connected(&self) -> bool {
        let inner = self.inner.read().await;
        inner.auth.access_token.is_some()
            && inner.auth.server_url.is_some()
            && inner.auth.user_id.is_some()
    }

    pub async fn server_name(&self) -> Option<String> {
        self.inner.read().await.auth.server_name.clone()
    }

    pub async fn active_endpoint(&self) -> AppResult<(String, String, String)> {
        let inner = self.inner.read().await;
        let url = inner
            .auth
            .server_url
            .clone()
            .ok_or_else(|| AppError::Auth("Jellyfin sin servidor configurado".into()))?;
        let token = inner
            .auth
            .access_token
            .clone()
            .ok_or_else(|| AppError::Auth("No autenticado en Jellyfin".into()))?;
        let user_id = inner
            .auth
            .user_id
            .clone()
            .ok_or_else(|| AppError::Auth("Sesión Jellyfin incompleta (falta userId)".into()))?;
        Ok((url, token, user_id))
    }

    pub async fn probe_server(&self, raw_url: &str) -> AppResult<JellyfinPublicInfo> {
        let base_url = normalize_server_url(raw_url)?;
        let info_url = format!("{base_url}/System/Info/Public");
        let resp = self
            .apply_headers(self.http.get(&info_url).timeout(Duration::from_secs(6)), None)
            .send()
            .await
            .map_err(|e| AppError::Plex(format!("No se pudo conectar con Jellyfin: {e}")))?;

        if !resp.status().is_success() {
            return Err(AppError::Plex(format!(
                "Jellyfin respondió {} en /System/Info/Public",
                resp.status()
            )));
        }

        let info: PublicSystemInfoApi = resp.json().await?;
        let qc_enabled = self
            .apply_headers(
                self.http
                    .get(format!("{base_url}/QuickConnect/Enabled"))
                    .timeout(Duration::from_secs(4)),
                None,
            )
            .send()
            .await
            .ok()
            .and_then(|r| if r.status().is_success() { Some(r) } else { None });

        let quick_connect_enabled = match qc_enabled {
            Some(r) => r.json::<bool>().await.unwrap_or(false),
            None => false,
        };

        Ok(JellyfinPublicInfo {
            server_name: info.server_name.unwrap_or_else(|| "Jellyfin".into()),
            id: info.id.unwrap_or_default(),
            version: info.version,
            quick_connect_enabled,
        })
    }

    pub async fn login_with_password(
        &self,
        raw_url: &str,
        username: &str,
        password: &str,
    ) -> AppResult<JellyfinSession> {
        let base_url = normalize_server_url(raw_url)?;
        let info = self.probe_server(&base_url).await.ok();
        let url = format!("{base_url}/Users/AuthenticateByName");
        let body = serde_json::json!({
            "Username": username.trim(),
            "Pw": password,
        });

        let resp = self
            .apply_headers(self.http.post(&url).json(&body), None)
            .send()
            .await
            .map_err(|e| AppError::Auth(format!("Error iniciando sesión en Jellyfin: {e}")))?;

        if !resp.status().is_success() {
            let status = resp.status();
            return Err(AppError::Auth(format!(
                "Credenciales rechazadas por Jellyfin ({status})"
            )));
        }

        let auth_res: AuthResultApi = resp.json().await?;
        self.persist_auth_result(base_url, info.map(|i| i.server_name), auth_res)
            .await
    }

    pub async fn start_quick_connect(&self, raw_url: &str) -> AppResult<JellyfinQuickConnectInit> {
        let base_url = normalize_server_url(raw_url)?;
        let url = format!("{base_url}/QuickConnect/Initiate");
        let resp = self
            .apply_headers(self.http.post(&url), None)
            .send()
            .await
            .map_err(|e| AppError::Auth(format!("No se pudo iniciar Quick Connect: {e}")))?;

        if !resp.status().is_success() {
            let status = resp.status();
            return Err(AppError::Auth(format!(
                "Quick Connect no disponible en el servidor ({status})"
            )));
        }

        let res: QuickConnectResultApi = resp.json().await?;
        Ok(JellyfinQuickConnectInit {
            secret: res.secret,
            code: res.code,
        })
    }

    pub async fn poll_quick_connect(
        &self,
        raw_url: &str,
        secret: &str,
    ) -> AppResult<JellyfinQuickConnectPoll> {
        let base_url = normalize_server_url(raw_url)?;
        let url = format!(
            "{base_url}/QuickConnect/Connect?secret={}",
            urlencoding::encode(secret)
        );
        let resp = self
            .apply_headers(self.http.get(&url), None)
            .send()
            .await?;

        if !resp.status().is_success() {
            return Err(AppError::Auth(format!(
                "Error consultando Quick Connect ({})",
                resp.status()
            )));
        }

        let status: QuickConnectResultApi = resp.json().await?;
        if !status.authenticated.unwrap_or(false) {
            return Ok(JellyfinQuickConnectPoll {
                authenticated: false,
                username: None,
                server_name: None,
            });
        }

        let info = self.probe_server(&base_url).await.ok();
        let exchange_url = format!("{base_url}/Users/AuthenticateWithQuickConnect");
        let resp = self
            .apply_headers(
                self.http
                    .post(&exchange_url)
                    .json(&serde_json::json!({ "Secret": secret })),
                None,
            )
            .send()
            .await?;

        if !resp.status().is_success() {
            return Err(AppError::Auth(format!(
                "Error completando Quick Connect ({})",
                resp.status()
            )));
        }

        let auth_res: AuthResultApi = resp.json().await?;
        let session = self
            .persist_auth_result(base_url, info.map(|i| i.server_name), auth_res)
            .await?;

        Ok(JellyfinQuickConnectPoll {
            authenticated: true,
            username: session.username,
            server_name: session.server_name,
        })
    }

    async fn persist_auth_result(
        &self,
        base_url: String,
        server_name_hint: Option<String>,
        res: AuthResultApi,
    ) -> AppResult<JellyfinSession> {
        let user_id = res.user.as_ref().map(|u| u.id.clone());
        let username = res.user.as_ref().and_then(|u| u.name.clone());
        let server_name = server_name_hint.unwrap_or_else(|| "Jellyfin".into());

        let persisted = PersistedJellyfinAuth {
            server_url: Some(base_url),
            server_id: res.server_id,
            server_name: Some(server_name),
            access_token: Some(res.access_token),
            user_id,
            username,
        };

        let mut inner = self.inner.write().await;
        inner.auth = persisted;
        self.save_auth_file(&inner.auth)?;
        drop(inner);
        Ok(self.session().await)
    }

    pub async fn logout(&self) -> AppResult<()> {
        let mut inner = self.inner.write().await;
        inner.auth = PersistedJellyfinAuth::default();
        let _ = std::fs::remove_file(&self.auth_file);
        Ok(())
    }

    pub async fn get_json<T: serde::de::DeserializeOwned>(&self, path: &str) -> AppResult<T> {
        let (base_url, token, _) = self.active_endpoint().await?;
        let url = format!("{base_url}{path}");
        let resp = self
            .apply_headers(self.http.get(&url), Some(&token))
            .send()
            .await?;
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(AppError::Plex(format!(
                "Jellyfin {path} falló ({status}): {text}"
            )));
        }
        Ok(resp.json().await?)
    }

    pub async fn build_direct_play_url(&self, raw_item_id: &str) -> AppResult<String> {
        let (base_url, token, _) = self.active_endpoint().await?;
        Ok(format!(
            "{base_url}/Audio/{}/stream?static=true&api_key={}",
            urlencoding::encode(raw_item_id),
            urlencoding::encode(&token)
        ))
    }

    pub async fn build_thumb_url(&self, raw_item_id: &str, size: u32) -> AppResult<String> {
        let (base_url, token, _) = self.active_endpoint().await?;
        Ok(format!(
            "{base_url}/Items/{}/Images/Primary?maxWidth={size}&quality=90&api_key={}",
            urlencoding::encode(raw_item_id),
            urlencoding::encode(&token)
        ))
    }
}
