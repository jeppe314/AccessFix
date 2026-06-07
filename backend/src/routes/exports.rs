use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::IntoResponse,
    routing::get,
    Router,
};
use uuid::Uuid;

use crate::error::AppResult;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/scans/{id}/export/markdown", get(export_markdown))
        .route("/scans/{id}/export/pdf", get(export_pdf))
        .route("/scans/{id}/export/cursor", get(export_cursor))
}

async fn export_markdown(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let content = state.export_service.export_markdown(id).await?;
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/markdown; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"accessfix-report.md\"",
            ),
        ],
        content,
    ))
}

async fn export_pdf(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let content = state.export_service.export_pdf(id).await?;
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/pdf"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"accessfix-report.pdf\"",
            ),
        ],
        content,
    ))
}

async fn export_cursor(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let content = state.export_service.export_cursor_prompts(id).await?;
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/markdown; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"accessfix-cursor-prompts.md\"",
            ),
        ],
        content,
    ))
}
