use std::sync::Arc;

use crate::config::Config;

pub mod api;
pub mod config;
pub mod logs;
pub mod models;
pub mod services;
pub mod utils;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub http_client: reqwest::Client,
}
