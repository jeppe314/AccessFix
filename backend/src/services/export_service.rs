use std::io::BufWriter;

use genpdf::{elements, fonts, PaperSize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::services::report_service::ReportService;

pub struct ExportService {
    db: PgPool,
    report_service: ReportService,
}

impl ExportService {
    pub fn new(db: PgPool) -> Self {
        let report_service = ReportService::new(db.clone());
        Self { db, report_service }
    }

    pub async fn export_markdown(&self, scan_id: Uuid) -> AppResult<String> {
        self.report_service.require_full_access(scan_id).await?;
        let report = self.report_service.get_report(scan_id).await?;
        let scan = &report.scan;

        let mut md = String::new();
        md.push_str("# AccessFix Accessibility Report\n\n");
        md.push_str(&format!("**URL:** {}\n\n", scan.url));
        md.push_str(&format!("**Score:** {}/100 (heuristic)\n\n", scan.score.unwrap_or(0)));
        md.push_str(&format!("**Pages scanned:** {}\n\n", scan.pages_scanned));
        md.push_str(&format!("**Total issues:** {}\n\n", scan.issue_count));

        if let Some(summary) = &scan.executive_summary {
            md.push_str("## Executive Summary\n\n");
            md.push_str(summary);
            md.push_str("\n\n");
        }

        md.push_str("## Severity Breakdown\n\n");
        for sc in &report.severity_counts {
            md.push_str(&format!("- {:?}: {}\n", sc.severity, sc.count));
        }
        md.push('\n');

        md.push_str("## Issues\n\n");
        for issue in &report.issues {
            md.push_str(&format!("### {:?}: {}\n\n", issue.severity, issue.rule_id));
            if let Some(url) = &issue.page_url {
                md.push_str(&format!("**Page:** {url}\n\n"));
            }
            if !issue.wcag_refs.is_empty() {
                md.push_str(&format!("**WCAG:** {}\n\n", issue.wcag_refs.join(" / ")));
            }
            if let Some(sel) = &issue.selector {
                md.push_str(&format!("**Selector:** `{sel}`\n\n"));
            }
            if let Some(summary) = &issue.ai_summary {
                md.push_str(&format!("#### Problem\n\n{summary}\n\n"));
            }
            if let Some(impact) = &issue.ai_impact {
                md.push_str(&format!("#### Why it matters\n\n{impact}\n\n"));
            }
            if let Some(fix) = &issue.ai_fix {
                md.push_str(&format!("#### Suggested fix\n\n{fix}\n\n"));
            }
            if let Some(criteria) = &issue.ai_acceptance_criteria {
                md.push_str(&format!("#### Acceptance criteria\n\n{criteria}\n\n"));
            }
            md.push_str("---\n\n");
        }

        md.push_str("## Developer Tasks\n\n");
        for (i, task) in report.developer_tasks.iter().enumerate() {
            md.push_str(&format!("{}. **{}** — {}\n", i + 1, task.title, task.description));
        }
        md.push('\n');

        md.push_str("## Disclaimer\n\n");
        md.push_str(&report.disclaimer);
        md.push('\n');

        Ok(md)
    }

    pub async fn export_cursor_prompts(&self, scan_id: Uuid) -> AppResult<String> {
        self.report_service.require_full_access(scan_id).await?;
        let report = self.report_service.get_report(scan_id).await?;

        let mut output = String::new();
        output.push_str("# AccessFix Cursor Prompts\n\n");
        output.push_str(&format!("Generated for: {}\n\n", report.scan.url));
        output.push_str("---\n\n");

        for (i, prompt) in report.cursor_prompts.iter().enumerate() {
            output.push_str(&format!("## Issue {}: {}\n\n", i + 1, prompt.rule_id));
            output.push_str(&prompt.prompt);
            output.push_str("\n\n---\n\n");
        }

        Ok(output)
    }

    pub async fn export_pdf(&self, scan_id: Uuid) -> AppResult<Vec<u8>> {
        self.report_service.require_full_access(scan_id).await?;
        let markdown = self.export_markdown(scan_id).await?;
        self.markdown_to_pdf(&markdown)
    }

    fn markdown_to_pdf(&self, markdown: &str) -> AppResult<Vec<u8>> {
        let font_family = fonts::from_files("/usr/share/fonts/truetype/dejavu", "DejaVuSans", None)
            .or_else(|_| fonts::from_files("/usr/share/fonts/truetype/liberation", "LiberationSans", None))
            .or_else(|_| fonts::from_files("./fonts", "LiberationSans", None))
            .map_err(|e| AppError::Internal(format!("No fonts available for PDF: {e}")))?;

        let mut doc = genpdf::Document::new(font_family);
        doc.set_paper_size(PaperSize::A4);
        doc.set_title("AccessFix Accessibility Report");

        doc.push(elements::Paragraph::new("AccessFix Accessibility Report"));
        doc.push(elements::Break::new(1.0));

        for line in markdown.lines() {
            if line.starts_with("# ") {
                doc.push(elements::Break::new(0.5));
                doc.push(elements::Paragraph::new(line.trim_start_matches("# ")));
            } else if line.starts_with("## ") {
                doc.push(elements::Break::new(0.3));
                doc.push(elements::Paragraph::new(line.trim_start_matches("## ")));
            } else if line.starts_with("### ") {
                doc.push(elements::Paragraph::new(line.trim_start_matches("### ")));
            } else if line.starts_with("---") {
                doc.push(elements::Break::new(0.3));
            } else if !line.is_empty() {
                doc.push(elements::Paragraph::new(line));
            }
        }

        let mut buffer = Vec::new();
        doc.render(&mut BufWriter::new(&mut buffer))
            .map_err(|e| AppError::Internal(format!("PDF generation failed: {e}")))?;

        Ok(buffer)
    }
}
