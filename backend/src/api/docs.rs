use utoipa::OpenApi;

use super::v1::github;

#[derive(OpenApi)]
#[openapi(paths(github::get_github_profile, github::get_github_repos))]
pub struct ApiDoc;
