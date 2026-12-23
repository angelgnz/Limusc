use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Error de autenticación Plex: {0}")]
    Auth(String),

    #[error("Error de conexión con Plex: {0}")]
    Plex(String),

    #[error("Error de base de datos local: {0}")]
    Database(String),

    #[error("Error del motor de audio: {0}")]
    Audio(String),

    #[error("Error en gestor de descargas: {0}")]
    Download(String),

    #[error("Pista no disponible en modo Solo Offline: {0}")]
    OfflineTrackUnavailable(String),

    #[error("Error de entrada/salida: {0}")]
    Io(#[from] std::io::Error),

    #[error("Error de configuración: {0}")]
    Config(String),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            AppError::Auth(_) => "AUTH_ERROR",
            AppError::Plex(_) => "PLEX_ERROR",
            AppError::Database(_) => "DB_ERROR",
            AppError::Audio(_) => "AUDIO_ERROR",
            AppError::Download(_) => "DOWNLOAD_ERROR",
            AppError::OfflineTrackUnavailable(_) => "OFFLINE_UNAVAILABLE",
            AppError::Io(_) => "IO_ERROR",
            AppError::Config(_) => "CONFIG_ERROR",
        }
    }
}

#[derive(Debug, Serialize)]
struct SerializedError<'a> {
    code: &'a str,
    message: String,
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        SerializedError {
            code: self.code(),
            message: self.to_string(),
        }
        .serialize(serializer)
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(err: rusqlite::Error) -> Self {
        AppError::Database(err.to_string())
    }
}

impl From<reqwest::Error> for AppError {
    fn from(err: reqwest::Error) -> Self {
        AppError::Plex(err.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        AppError::Config(err.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
