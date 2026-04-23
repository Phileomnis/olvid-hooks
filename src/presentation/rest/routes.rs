use std::sync::Arc;

use axum::Router;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::SwaggerUi;

use crate::{AppState, presentation::rest::routes::hooks::hooks_v1_router};

pub mod hooks;

pub fn router(state: Arc<AppState>) -> Router {
    #[derive(OpenApi)]
    struct ApiDoc;
    
    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .nest("/hooks/v1", hooks_v1_router())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
        .split_for_parts();

    router
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", api.clone()))
}
