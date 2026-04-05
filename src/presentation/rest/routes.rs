use std::sync::Arc;

use axum::Router;
use tower_http::trace::TraceLayer;

use crate::{AppState, presentation::rest::routes::hooks::hooks_v1_router};

pub mod hooks;

pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .nest("/hooks/v1", hooks_v1_router())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
