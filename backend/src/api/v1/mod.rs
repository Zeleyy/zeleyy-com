use axum::{Router, routing::get};

use crate::{AppState, api::paths};

pub mod github;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(paths::v1::profiles::GITHUB, get(github::get_github_profile))
        .route(
            paths::v1::profiles::GITHUB_REPOS,
            get(github::get_github_repos),
        )
}
