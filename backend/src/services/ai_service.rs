use std::sync::Arc;

use sqlx::PgPool;
use uuid::Uuid;

use crate::clients::ai_client::AiClient;
use crate::config::Config;
use crate::db::models::IssueSeverity;
use crate::db::queries;
use crate::error::AppResult;

pub struct AiService {
    db: PgPool,
    client: AiClient,
}

impl AiService {
    pub fn new(db: PgPool, config: Arc<Config>) -> Self {
        Self {
            db,
            client: AiClient::new(
                config.openai_api_key.clone(),
                &config.openai_base_url,
                &config.openai_model,
            ),
        }
    }

    pub async fn enrich_scan(&self, scan_id: Uuid) -> AppResult<()> {
        let scan = queries::get_scan(&self.db, scan_id).await?;
        let pages = queries::get_scan_pages(&self.db, scan_id).await?;
        let issues = queries::get_issues(&self.db, scan_id).await?;

        for issue in &issues {
            let page_url = issue
                .page_id
                .and_then(|pid| pages.iter().find(|p| p.id == pid))
                .map(|p| p.url.as_str())
                .unwrap_or(&scan.url);

            let enrichment = self
                .client
                .enrich_issue(
                    &issue.rule_id,
                    &issue.raw_message,
                    issue.selector.as_deref(),
                    issue.html_snippet.as_deref(),
                    page_url,
                    &issue.wcag_refs,
                )
                .await?;

            queries::update_issue_ai(
                &self.db,
                issue.id,
                &enrichment.summary,
                &enrichment.impact,
                &enrichment.fix,
                &enrichment.task,
                &enrichment.cursor_prompt,
                &enrichment.acceptance_criteria,
            )
            .await?;
        }

        Ok(())
    }

    pub async fn generate_report_summary(&self, scan_id: Uuid) -> AppResult<()> {
        let scan = queries::get_scan(&self.db, scan_id).await?;
        let issues = queries::get_issues(&self.db, scan_id).await?;
        let severity_counts = queries::get_severity_counts(&self.db, scan_id).await?;

        let critical = severity_counts
            .iter()
            .find(|s| s.severity == IssueSeverity::Critical)
            .map(|s| s.count)
            .unwrap_or(0);
        let serious = severity_counts
            .iter()
            .find(|s| s.severity == IssueSeverity::Serious)
            .map(|s| s.count)
            .unwrap_or(0);

        let score = calculate_score(&issues);

        let summary = self
            .client
            .generate_executive_summary(
                &scan.url,
                score,
                issues.len() as i64,
                critical,
                serious,
            )
            .await?;

        queries::update_scan_score(&self.db, scan_id, score, &summary).await?;
        Ok(())
    }
}

pub fn calculate_score(issues: &[crate::db::models::Issue]) -> i32 {
    let mut score = 100i32;
    for issue in issues {
        score -= issue.severity.score_penalty();
    }
    score.clamp(0, 100)
}
