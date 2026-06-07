use axum::{
    extract::{Path, State},
    http::HeaderMap,
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::models::{Scan, ScanEvent, ScanType};
use crate::error::AppResult;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/scans", post(create_scan))
        .route("/scans/{id}", get(get_scan).delete(delete_scan))
        .route("/scans/{id}/events", get(get_events))
        .route("/dashboard/{email}", get(list_scans))
}

#[derive(Debug, Deserialize)]
pub struct CreateScanRequest {
    pub url: String,
    pub email: String,
    #[serde(default = "default_scan_type")]
    pub scan_type: ScanType,
}

fn default_scan_type() -> ScanType {
    ScanType::Preview
}

#[derive(Debug, Serialize)]
pub struct CreateScanResponse {
    pub scan: Scan,
}

async fn create_scan(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateScanRequest>,
) -> AppResult<Json<CreateScanResponse>> {
    if body.email.is_empty() || !body.email.contains('@') {
        return Err(crate::error::AppError::BadRequest("Valid email required".into()));
    }

    let client_ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .unwrap_or("unknown");

    let scan = state
        .scan_service
        .create_scan(&body.email, &body.url, body.scan_type, client_ip)
        .await?;

    Ok(Json(CreateScanResponse { scan }))
}

async fn get_scan(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Scan>> {
    let scan = state.scan_service.get_scan(id).await?;
    Ok(Json(scan))
}

async fn get_events(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<ScanEvent>>> {
    let events = state.scan_service.get_events(id).await?;
    Ok(Json(events))
}

async fn delete_scan(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    state.scan_service.delete_scan(id).await?;
    Ok(Json(serde_json::json!({ "deleted": true })))
}

async fn list_scans(
    State(state): State<AppState>,
    Path(email): Path<String>,
) -> AppResult<Json<Vec<Scan>>> {
    let scans = state.scan_service.list_by_email(&email).await?;
    Ok(Json(scans))
}
