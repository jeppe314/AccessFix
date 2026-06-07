use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    routing::post,
    Json, Router,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::db::models::ScanType;
use crate::error::AppResult;
use crate::services::payment_service::CheckoutResponse;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/scans/{id}/checkout", post(create_checkout))
        .route("/payments/webhook", post(stripe_webhook))
}

#[derive(Debug, Deserialize)]
pub struct CheckoutRequest {
    #[serde(default = "default_upgrade_type")]
    pub scan_type: ScanType,
}

fn default_upgrade_type() -> ScanType {
    ScanType::SinglePage
}

async fn create_checkout(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<CheckoutRequest>,
) -> AppResult<Json<CheckoutResponse>> {
    let response = state
        .payment_service
        .create_checkout(id, body.scan_type)
        .await?;
    Ok(Json(response))
}

async fn stripe_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Result<StatusCode, crate::error::AppError> {
    let signature = headers
        .get("stripe-signature")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    state
        .payment_service
        .handle_webhook(&body, signature)
        .await?;

    Ok(StatusCode::OK)
}
