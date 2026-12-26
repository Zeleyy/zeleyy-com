use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::path::PathBuf;
use tokio::fs;

use crate::config::PathConfig;

#[derive(Debug, Serialize, Deserialize)]
pub struct CacheMeta {
    pub cached_at: Timestamp,
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_avatar_url: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CachedData<T> {
    pub data: T,
    #[serde(rename = "_meta")]
    pub meta: CacheMeta,
}

impl<T> CachedData<T> {
    pub fn new(data: T, original_avatar_url: Option<String>) -> Self {
        Self {
            data,
            meta: CacheMeta {
                cached_at: Timestamp::now(),
                version: "1.0".to_string(),
                original_avatar_url,
            },
        }
    }

    pub fn is_expired(&self, max_age_hours: u64) -> bool {
        let age = Timestamp::now().duration_since(self.meta.cached_at);
        age > SignedDuration::from_hours(max_age_hours as i64)
    }
}

pub async fn save_bytes_to_disk(
    path_cfg: &PathConfig,
    content: &[u8],
    folder_name: &str,
    file_name: &str,
    is_public: bool,
) -> Result<PathBuf, std::io::Error> {
    let dir = path_cfg.get_directory(folder_name, is_public)?;
    let file_path = dir.join(file_name);
    fs::write(&file_path, content).await?;
    Ok(file_path)
}

pub async fn read_cached_json<T: DeserializeOwned>(
    path_cfg: &PathConfig,
    folder_name: &str,
    file_name: &str,
) -> Result<CachedData<T>, Box<dyn std::error::Error + Send + Sync>> {
    let dir = path_cfg.get_directory(folder_name, true)?;
    let file_path = dir.join(file_name);
    let content = fs::read_to_string(file_path).await?;
    let parsed = serde_json::from_str(&content)?;
    Ok(parsed)
}
