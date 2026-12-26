use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use thiserror::Error;

use crate::{
    config::Config,
    models::github::{GithubProfile, GithubRepo},
    utils::cache::{CachedData, read_cached_json, save_bytes_to_disk},
};

#[derive(Debug, Error)]
pub enum GithubServiceError {
    #[error("Ошибка запроса к GitHub API: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Ошибка файловой системы: {0}")]
    Io(#[from] std::io::Error),
    #[error("Ошибка парсинга JSON: {0}")]
    Json(#[from] serde_json::Error),
}

impl IntoResponse for GithubServiceError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            GithubServiceError::Http(_) => (StatusCode::BAD_GATEWAY, self.to_string()),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()),
        };

        (status, Json(json!({ "detail": message }))).into_response()
    }
}

pub struct GithubService<'a> {
    client: &'a reqwest::Client,
    config: &'a Config,
}

impl<'a> GithubService<'a> {
    pub fn new(client: &'a reqwest::Client, config: &'a Config) -> Self {
        Self { client, config }
    }

    pub async fn get_profile(&self) -> Result<GithubProfile, GithubServiceError> {
        let cached = read_cached_json::<GithubProfile>(
            &self.config.path,
            &self.config.path.github_dir,
            "profile.json",
        )
        .await
        .ok();

        if let Some(ref entry) = cached {
            if !entry.is_expired(self.config.settings.github_cache_ttl_hours) {
                return Ok(entry.data.clone());
            }
        }

        self.fetch_and_save_profile(cached.as_ref()).await
    }

    async fn fetch_and_save_profile(
        &self,
        old_data: Option<&CachedData<GithubProfile>>,
    ) -> Result<GithubProfile, GithubServiceError> {
        let url = format!(
            "https://api.github.com/users/{}",
            self.config.settings.github_username
        );

        let mut profile: GithubProfile = self
            .client
            .get(&url)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        let original_avatar = profile.avatar_url.clone();

        let need_download = match old_data {
            Some(old) => old.meta.original_avatar_url.as_deref() != Some(&original_avatar),
            None => true,
        };

        if need_download {
            profile.avatar_url = self.download_avatar(&original_avatar).await?;
        } else if let Some(old) = old_data {
            profile.avatar_url = old.data.avatar_url.clone();
        }

        let wrapped = CachedData::new(profile.clone(), Some(original_avatar));
        let json_bytes = serde_json::to_vec_pretty(&wrapped)?;

        save_bytes_to_disk(
            &self.config.path,
            &json_bytes,
            &self.config.path.github_dir,
            "profile.json",
            true,
        )
        .await?;

        Ok(profile)
    }

    async fn download_avatar(&self, avatar_url: &str) -> Result<String, GithubServiceError> {
        let bytes = self
            .client
            .get(avatar_url)
            .send()
            .await?
            .error_for_status()?
            .bytes()
            .await?;

        let folder = &self.config.path.github_dir;
        save_bytes_to_disk(&self.config.path, &bytes, folder, "avatar.png", true).await?;

        Ok(self.config.path.get_public_url(folder, "avatar.png"))
    }

    pub async fn get_repos(&self) -> Result<Vec<GithubRepo>, GithubServiceError> {
        if let Ok(entry) = read_cached_json::<Vec<GithubRepo>>(
            &self.config.path,
            &self.config.path.github_dir,
            "repos.json",
        )
        .await
        {
            if !entry.is_expired(self.config.settings.github_cache_ttl_hours) {
                return Ok(entry.data);
            }
        }

        self.fetch_and_save_repos().await
    }

    async fn fetch_and_save_repos(&self) -> Result<Vec<GithubRepo>, GithubServiceError> {
        let url = format!(
            "https://api.github.com/users/{}/repos",
            self.config.settings.github_username
        );

        let repos: Vec<GithubRepo> = self
            .client
            .get(&url)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        let wrapped = CachedData::new(repos.clone(), None);
        let json_bytes = serde_json::to_vec_pretty(&wrapped)?;

        save_bytes_to_disk(
            &self.config.path,
            &json_bytes,
            &self.config.path.github_dir,
            "repos.json",
            true,
        )
        .await?;

        Ok(repos)
    }
}
