use std::collections::HashMap;
use std::sync::Arc;

use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::db::models::*;
use crate::db::queries;
use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize)]
pub struct ReportResponse {
    pub scan: ScanSummary,
    pub pages: Vec<PageSummary>,
    pub severity_counts: Vec<SeverityCount>,
    pub issues: Vec<IssueResponse>,
    pub top_priority: Vec<IssueResponse>,
    pub developer_tasks: Vec<DeveloperTask>,
    pub cursor_prompts: Vec<CursorPrompt>,
    pub retest_checklist: Vec<String>,
    pub methodology: String,
    pub disclaimer: String,
    pub locked: bool,
    pub preview_limit: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct ScanSummary {
    pub id: Uuid,
    pub url: String,
    pub status: ScanStatus,
    pub scan_type: ScanType,
    pub score: Option<i32>,
    pub paid: bool,
    pub executive_summary: Option<String>,
    pub issue_count: usize,
    pub pages_scanned: usize,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Serialize)]
pub struct PageSummary {
    pub id: Uuid,
    pub url: String,
    pub title: Option<String>,
    pub status_code: Option<i32>,
    pub screenshot_url: Option<String>,
    pub issue_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct IssueResponse {
    pub id: Uuid,
    pub page_url: Option<String>,
    pub rule_id: String,
    pub wcag_refs: Vec<String>,
    pub severity: IssueSeverity,
    pub selector: Option<String>,
    pub html_snippet: Option<String>,
    pub screenshot_url: Option<String>,
    pub raw_message: String,
    pub ai_summary: Option<String>,
    pub ai_impact: Option<String>,
    pub ai_fix: Option<String>,
    pub ai_task: Option<String>,
    pub ai_cursor_prompt: Option<String>,
    pub ai_acceptance_criteria: Option<String>,
    pub component_type: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DeveloperTask {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub severity: IssueSeverity,
    pub page_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CursorPrompt {
    pub issue_id: Uuid,
    pub rule_id: String,
    pub prompt: String,
}

pub struct ReportService {
    db: PgPool,
}

impl ReportService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn get_report(&self, scan_id: Uuid) -> AppResult<ReportResponse> {
        let scan = queries::get_scan(&self.db, scan_id).await?;
        let pages = queries::get_scan_pages(&self.db, scan_id).await?;
        let issues = queries::get_issues(&self.db, scan_id).await?;
        let severity_counts = queries::get_severity_counts(&self.db, scan_id).await?;

        let page_map: HashMap<Uuid, &ScanPage> = pages.iter().map(|p| (p.id, p)).collect();

        let is_preview = scan.scan_type == ScanType::Preview && !scan.paid;
        let locked = is_preview;
        let preview_limit = if locked { Some(3) } else { None };

        let all_issues: Vec<IssueResponse> = issues
            .iter()
            .map(|i| issue_to_response(i, &page_map))
            .collect();

        let visible_issues: Vec<IssueResponse> = if let Some(limit) = preview_limit {
            all_issues.iter().take(limit).cloned().collect()
        } else {
            all_issues.clone()
        };

        let top_priority: Vec<IssueResponse> = all_issues.iter().take(5).cloned().collect();

        let developer_tasks: Vec<DeveloperTask> = all_issues
            .iter()
            .filter_map(|i| {
                i.ai_task.as_ref().map(|task| DeveloperTask {
                    id: i.id,
                    title: i.rule_id.clone(),
                    description: task.clone(),
                    severity: i.severity,
                    page_url: i.page_url.clone(),
                })
            })
            .collect();

        let cursor_prompts: Vec<CursorPrompt> = if locked {
            vec![]
        } else {
            all_issues
                .iter()
                .filter_map(|i| {
                    i.ai_cursor_prompt.as_ref().map(|p| CursorPrompt {
                        issue_id: i.id,
                        rule_id: i.rule_id.clone(),
                        prompt: p.clone(),
                    })
                })
                .collect()
        };

        let page_summaries: Vec<PageSummary> = pages
            .iter()
            .map(|p| {
                let issue_count = issues.iter().filter(|i| i.page_id == Some(p.id)).count();
                PageSummary {
                    id: p.id,
                    url: p.url.clone(),
                    title: p.title.clone(),
                    status_code: p.status_code,
                    screenshot_url: p
                        .screenshot_path
                        .as_ref()
                        .map(|s| format!("/storage/{s}")),
                    issue_count,
                }
            })
            .collect();

        let retest_checklist = build_retest_checklist(&all_issues);

        Ok(ReportResponse {
            scan: ScanSummary {
                id: scan.id,
                url: scan.url.clone(),
                status: scan.status,
                scan_type: scan.scan_type,
                score: scan.score,
                paid: scan.paid,
                executive_summary: if locked {
                    scan.executive_summary
                        .as_ref()
                        .map(|s| truncate_summary(s, 200))
                } else {
                    scan.executive_summary
                },
                issue_count: issues.len(),
                pages_scanned: pages.len(),
                created_at: scan.created_at,
                completed_at: scan.completed_at,
            },
            pages: page_summaries,
            severity_counts,
            issues: visible_issues,
            top_priority: top_priority
                .into_iter()
                .take(if locked { 3 } else { 5 })
                .collect(),
            developer_tasks: if locked {
                developer_tasks.into_iter().take(1).collect()
            } else {
                developer_tasks
            },
            cursor_prompts,
            retest_checklist: if locked { vec![] } else { retest_checklist },
            methodology: METHODOLOGY.into(),
            disclaimer: DISCLAIMER.into(),
            locked,
            preview_limit,
        })
    }

    pub async fn require_full_access(&self, scan_id: Uuid) -> AppResult<()> {
        let scan = queries::get_scan(&self.db, scan_id).await?;
        if scan.scan_type == ScanType::Preview && !scan.paid {
            return Err(AppError::PaymentRequired);
        }
        Ok(())
    }
}

fn issue_to_response(issue: &Issue, pages: &HashMap<Uuid, &ScanPage>) -> IssueResponse {
    let page_url = issue
        .page_id
        .and_then(|pid| pages.get(&pid).map(|p| p.url.clone()));

    IssueResponse {
        id: issue.id,
        page_url,
        rule_id: issue.rule_id.clone(),
        wcag_refs: issue.wcag_refs.clone(),
        severity: issue.severity,
        selector: issue.selector.clone(),
        html_snippet: issue.html_snippet.clone(),
        screenshot_url: issue
            .screenshot_path
            .as_ref()
            .map(|s| format!("/storage/{s}")),
        raw_message: issue.raw_message.clone(),
        ai_summary: issue.ai_summary.clone(),
        ai_impact: issue.ai_impact.clone(),
        ai_fix: issue.ai_fix.clone(),
        ai_task: issue.ai_task.clone(),
        ai_cursor_prompt: issue.ai_cursor_prompt.clone(),
        ai_acceptance_criteria: issue.ai_acceptance_criteria.clone(),
        component_type: issue.component_type.clone(),
    }
}

fn truncate_summary(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}...", &s[..max])
    }
}

fn build_retest_checklist(issues: &[IssueResponse]) -> Vec<String> {
    let mut checklist = vec![
        "Re-run AccessFix scan after fixes are deployed".into(),
        "Verify all critical and serious issues are resolved".into(),
        "Test keyboard navigation on all interactive elements".into(),
        "Test with a screen reader (NVDA, VoiceOver, or JAWS)".into(),
    ];

    for issue in issues.iter().take(10) {
        if let Some(criteria) = &issue.ai_acceptance_criteria {
            checklist.push(format!("{}: {}", issue.rule_id, criteria));
        }
    }

    checklist
}

const METHODOLOGY: &str = "AccessFix uses Playwright browser automation with axe-core and custom DOM checks. \
Pages are rendered at 1440×900 desktop viewport. Issues are detected automatically, then enriched with \
AI-generated explanations and developer tasks. The accessibility score is a heuristic (100 minus severity-weighted penalties) \
and is not a legal compliance certification.";

const DISCLAIMER: &str = "AccessFix provides automated and AI-assisted accessibility analysis. It is not a full manual \
accessibility audit, legal compliance certification, or guarantee of WCAG conformance. Automated tools can detect many \
technical issues, but some accessibility problems require manual testing with keyboard navigation, screen readers, \
and real user flows.";
