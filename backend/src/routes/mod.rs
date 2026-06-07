pub mod scans;
pub mod reports;
pub mod payments;
pub mod exports;
pub mod admin;
pub mod public;

use axum::Router;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;

use crate::state::AppState;

pub fn create_router(state: AppState) -> Router {
    let storage_path = state.config.storage_path.clone();

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .nest("/api", api_routes(state.clone()))
        .nest_service("/storage", ServeDir::new(storage_path))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

fn api_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .merge(scans::routes())
        .merge(reports::routes())
        .merge(payments::routes())
        .merge(exports::routes())
        .merge(admin::routes())
        .merge(public::routes())
        .with_state(state)
}
