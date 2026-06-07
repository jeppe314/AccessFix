use axum::{
    extract::{Path, State},
    routing::get,
    Json, Router,
};
use uuid::Uuid;

use crate::error::AppResult;
use crate::services::report_service::ReportResponse;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/scans/{id}/report", get(get_report))
        .route("/sample-report", get(sample_report))
}

async fn get_report(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ReportResponse>> {
    let report = state.report_service.get_report(id).await?;

    if report.scan.status == crate::db::models::ScanStatus::Completed {
        if report.scan.score.is_some() && report.scan.scan_type == crate::db::models::ScanType::Preview {
            let scan = state.scan_service.get_scan(id).await?;
            if scan.completed_at.is_some() {
                let _ = state
                    .email_service
                    .send_preview_ready(
                        &scan.email,
                        id,
                        &scan.url,
                        scan.score.unwrap_or(0),
                        report.scan.issue_count,
                    )
                    .await;
            }
        }
    }

    Ok(Json(report))
}

async fn sample_report(State(state): State<AppState>) -> AppResult<Json<ReportResponse>> {
    Ok(Json(build_sample_report()))
}

fn build_sample_report() -> ReportResponse {
    use crate::db::models::*;
    use crate::services::report_service::*;
    use chrono::Utc;

    ReportResponse {
        scan: ScanSummary {
            id: Uuid::nil(),
            url: "https://example.com/contact".into(),
            status: ScanStatus::Completed,
            scan_type: ScanType::SinglePage,
            score: Some(72),
            paid: true,
            executive_summary: Some(
                "This sample report demonstrates AccessFix output for a contact page. \
                 The page has several form accessibility issues that should be prioritized.".into(),
            ),
            issue_count: 8,
            pages_scanned: 1,
            created_at: Utc::now(),
            completed_at: Some(Utc::now()),
        },
        pages: vec![PageSummary {
            id: Uuid::nil(),
            url: "https://example.com/contact".into(),
            title: Some("Contact Us".into()),
            status_code: Some(200),
            screenshot_url: None,
            issue_count: 8,
        }],
        severity_counts: vec![
            SeverityCount { severity: IssueSeverity::Serious, count: 3 },
            SeverityCount { severity: IssueSeverity::Moderate, count: 4 },
            SeverityCount { severity: IssueSeverity::Minor, count: 1 },
        ],
        issues: vec![IssueResponse {
            id: Uuid::nil(),
            page_url: Some("https://example.com/contact".into()),
            rule_id: "label".into(),
            wcag_refs: vec!["WCAG 3.3.2 Labels or Instructions".into(), "WCAG 4.1.2 Name, Role, Value".into()],
            severity: IssueSeverity::Serious,
            selector: Some("form.contact-form input[type=\"email\"]".into()),
            html_snippet: Some("<input name=\"email\" type=\"email\" placeholder=\"Email\" />".into()),
            screenshot_url: None,
            raw_message: "Form elements must have labels".into(),
            ai_summary: Some("The email input in your contact form has no accessible label. Screen reader users may not know what the field is for.".into()),
            ai_impact: Some("Placeholder text is not a reliable substitute for a label. It may disappear when the user types.".into()),
            ai_fix: Some("Add a visible label connected to the input using for and id.".into()),
            ai_task: Some("Add accessible label to email input in contact form".into()),
            ai_cursor_prompt: Some("You are fixing WCAG 2.2 AA accessibility issues...\n\nIssue: The email input has no accessible label.\n\nRequired fix: Add a visible label using htmlFor/id.".into()),
            ai_acceptance_criteria: Some("- Input has accessible name\n- Placeholder is not the only label\n- axe-core no longer reports this issue".into()),
            component_type: Some("form".into()),
        }],
        top_priority: vec![],
        developer_tasks: vec![DeveloperTask {
            id: Uuid::nil(),
            title: "label".into(),
            description: "Add accessible label to email input in contact form".into(),
            severity: IssueSeverity::Serious,
            page_url: Some("https://example.com/contact".into()),
        }],
        cursor_prompts: vec![],
        retest_checklist: vec![
            "Re-run AccessFix scan after fixes".into(),
            "Test keyboard navigation".into(),
        ],
        methodology: "Automated scan with axe-core and custom checks.".into(),
        disclaimer: "Not a legal compliance certification.".into(),
        locked: false,
        preview_limit: None,
    }
}
