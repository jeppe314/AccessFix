use axum::{extract::State, routing::get, Json, Router};
use serde::Serialize;

use crate::db::models::ScanType;
use crate::error::AppResult;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/pricing", get(get_pricing))
        .route("/health", get(health))
}

#[derive(Debug, Serialize)]
pub struct PricingTier {
    pub id: String,
    pub name: String,
    pub price_sek: i32,
    pub max_pages: i32,
    pub features: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct PricingResponse {
    pub tiers: Vec<PricingTier>,
    pub currency: String,
}

async fn get_pricing() -> Json<PricingResponse> {
    Json(PricingResponse {
        currency: "SEK".into(),
        tiers: vec![
            PricingTier {
                id: "preview".into(),
                name: "Free Preview".into(),
                price_sek: 0,
                max_pages: ScanType::Preview.max_pages(),
                features: vec![
                    "Scan 1 public URL".into(),
                    "Top 3 issues".into(),
                    "Basic score".into(),
                    "Issue count by severity".into(),
                ],
            },
            PricingTier {
                id: "single_page".into(),
                name: "Single Page Report".into(),
                price_sek: ScanType::SinglePage.price_sek(),
                max_pages: ScanType::SinglePage.max_pages(),
                features: vec![
                    "Full scan for 1 page".into(),
                    "All detected issues".into(),
                    "Screenshots & WCAG refs".into(),
                    "AI explanations & fix tasks".into(),
                    "Markdown export".into(),
                    "Cursor prompts".into(),
                ],
            },
            PricingTier {
                id: "small_site".into(),
                name: "Small Website Report".into(),
                price_sek: ScanType::SmallSite.price_sek(),
                max_pages: ScanType::SmallSite.max_pages(),
                features: vec![
                    "Scan up to 5 pages".into(),
                    "Full report with grouping".into(),
                    "Prioritized fix list".into(),
                    "PDF & Markdown export".into(),
                    "Cursor-ready prompts".into(),
                ],
            },
            PricingTier {
                id: "pro".into(),
                name: "Pro Report".into(),
                price_sek: ScanType::Pro.price_sek(),
                max_pages: ScanType::Pro.max_pages(),
                features: vec![
                    "Scan up to 25 pages".into(),
                    "Component grouping".into(),
                    "Retest checklist".into(),
                    "Detailed report".into(),
                ],
            },
        ],
    })
}

async fn health(State(state): State<AppState>) -> AppResult<Json<serde_json::Value>> {
    let db_ok = sqlx::query("SELECT 1")
        .execute(&state.db)
        .await
        .is_ok();

    Ok(Json(serde_json::json!({
        "status": if db_ok { "ok" } else { "degraded" },
        "database": db_ok,
    })))
}
