use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GithubRepo {
    pub name: String,
    #[serde(alias = "html_url")]
    pub html_url: String,
    pub description: Option<String>,
    pub language: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GithubProfile {
    pub login: String,
    #[serde(alias = "avatar_url")]
    pub avatar_url: String,
    #[serde(alias = "html_url")]
    pub html_url: String,
    #[serde(alias = "public_repos")]
    pub public_repos: u32,
    pub followers: u32,
    pub following: u32,
}
