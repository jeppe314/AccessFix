use axum::{
    extract::{Path, Query, State},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::models::{Scan, User};
use crate::db::queries;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/scans", get(list_scans))
        .route("/admin/scans/{id}", get(get_scan))
        .route("/admin/users", get(list_users))
        .route("/admin/errors", get(list_errors))
}

#[derive(Debug, Deserialize)]
pub struct AdminQuery {
    pub email: String,
}

#[derive(Debug, Serialize)]
pub struct AdminStats {
    pub total_scans: i64,
    pub completed_scans: i64,
    pub failed_scans: i64,
    pub paid_scans: i64,
}

async fn verify_admin(state: &AppState, email: &str) -> AppResult<()> {
    if email != state.config.admin_email {
        return Err(AppError::Forbidden("Admin access required".into()));
    }
    Ok(())
}

async fn list_scans(
    State(state): State<AppState>,
    Query(query): Query<AdminQuery>,
) -> AppResult<Json<Vec<Scan>>> {
    verify_admin(&state, &query.email).await?;
    let scans = queries::list_scans_admin(&state.db, 100).await?;
    Ok(Json(scans))
}

async fn get_scan(
    State(state): State<AppState>,
    Query(query): Query<AdminQuery>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Scan>> {
    verify_admin(&state, &query.email).await?;
    let scan = queries::get_scan(&state.db, id).await?;
    Ok(Json(scan))
}

async fn list_users(
    State(state): State<AppState>,
    Query(query): Query<AdminQuery>,
) -> AppResult<Json<Vec<User>>> {
    verify_admin(&state, &query.email).await?;
    let users = queries::list_users_admin(&state.db).await?;
    Ok(Json(users))
}

async fn list_errors(
    State(state): State<AppState>,
    Query(query): Query<AdminQuery>,
) -> AppResult<Json<Vec<Scan>>> {
    verify_admin(&state, &query.email).await?;
    let scans = queries::list_failed_scans(&state.db).await?;
    Ok(Json(scans))
}
