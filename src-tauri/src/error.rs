use serde::Serializer;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Msg(String),
    #[error("Network error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("File error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Data error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Archive error: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("Data error: {0}")]
    B64(#[from] base64::DecodeError),
    #[error("{0}")]
    Tauri(#[from] tauri::Error),
    #[error("{0}")]
    Join(#[from] tokio::task::JoinError),
}

impl serde::Serialize for Error {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

pub fn fail<T>(m: impl Into<String>) -> Result<T> {
    Err(Error::Msg(m.into()))
}
