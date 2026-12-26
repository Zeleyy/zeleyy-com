use axum::Router;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::AppState;

pub mod docs;
pub mod error;
pub mod paths;
pub mod v1;

pub fn routes() -> Router<AppState> {
    let api_router = Router::new().nest(paths::API_V1, v1::routes());

    Router::new()
        .merge(api_router)
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", docs::ApiDoc::openapi()))
}
