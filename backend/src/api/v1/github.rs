use axum::{Json, extract::State};

use crate::{
    AppState,
    api::{error::ErrorResponse, paths},
    models::github::{GithubProfile, GithubRepo},
    services::github::{GithubService, GithubServiceError},
};

#[utoipa::path(
    get,
    path = paths::v1::profiles::GITHUB_FULL,
    tag = "GitHub",
    summary = "Получить профиль GitHub",
    responses(
        (status = 200, description = "Профиль пользователя GitHub", body = GithubProfile),
        (status = 502, description = "Ошибка при обращении к GitHub API", body = ErrorResponse),
        (status = 500, description = "Внутренняя ошибка сервера", body = ErrorResponse),
    )
)]
pub async fn get_github_profile(
    State(state): State<AppState>,
) -> Result<Json<GithubProfile>, GithubServiceError> {
    let service = GithubService::new(&state.http_client, &state.config);
    let profile = service.get_profile().await?;
    Ok(Json(profile))
}

#[utoipa::path(
    get,
    path = paths::v1::profiles::GITHUB_REPOS_FULL,
    tag = "GitHub",
    summary = "Получить список репозиториев GitHub",
    responses(
        (status = 200, description = "Список публичных репозиториев", body = Vec<GithubRepo>),
        (status = 502, description = "Ошибка при обращении к GitHub API", body = ErrorResponse),
        (status = 500, description = "Внутренняя ошибка сервера", body = ErrorResponse),
    )
)]
pub async fn get_github_repos(
    State(state): State<AppState>,
) -> Result<Json<Vec<GithubRepo>>, GithubServiceError> {
    let service = GithubService::new(&state.http_client, &state.config);
    let repos = service.get_repos().await?;
    Ok(Json(repos))
}
