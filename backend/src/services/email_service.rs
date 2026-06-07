use std::sync::Arc;

use uuid::Uuid;

use crate::config::Config;
use crate::error::{AppError, AppResult};

pub struct EmailService {
    config: Arc<Config>,
    http: reqwest::Client,
}

impl EmailService {
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            config,
            http: reqwest::Client::new(),
        }
    }

    pub async fn send_preview_ready(
        &self,
        email: &str,
        scan_id: Uuid,
        url: &str,
        score: i32,
        issue_count: usize,
    ) -> AppResult<()> {
        let report_link = format!(
            "{}/scans/{}/report",
            self.config.frontend_url, scan_id
        );

        let subject = "Your accessibility preview is ready";
        let body = format!(
            "Your AccessFix scan is ready.\n\n\
             URL: {url}\n\
             Score: {score}/100\n\
             Issues found: {issue_count}\n\n\
             View report:\n{report_link}\n\n\
             — AccessFix"
        );

        self.send(email, subject, &body).await
    }

    pub async fn send_paid_report(
        &self,
        email: &str,
        scan_id: Uuid,
        url: &str,
    ) -> AppResult<()> {
        let report_link = format!(
            "{}/scans/{}/report",
            self.config.frontend_url, scan_id
        );

        let subject = "Your full accessibility report is ready";
        let body = format!(
            "Your full AccessFix report is ready.\n\n\
             URL: {url}\n\n\
             Included:\n\
             - Full issue list\n\
             - WCAG references\n\
             - Developer fix tasks\n\
             - Cursor-ready prompts\n\
             - Markdown/PDF export\n\n\
             View report:\n{report_link}\n\n\
             — AccessFix"
        );

        self.send(email, subject, &body).await
    }

    async fn send(&self, to: &str, subject: &str, text: &str) -> AppResult<()> {
        if self.config.resend_api_key.is_none() {
            tracing::info!(to = %to, subject = %subject, "Email skipped (no Resend API key)");
            return Ok(());
        }

        let api_key = self.config.resend_api_key.as_ref().unwrap();

        let payload = serde_json::json!({
            "from": self.config.email_from,
            "to": [to],
            "subject": subject,
            "text": text,
        });

        let response = self
            .http
            .post("https://api.resend.com/emails")
            .header("Authorization", format!("Bearer {api_key}"))
            .json(&payload)
            .send()
            .await
            .map_err(|e| AppError::External(format!("Email send failed: {e}")))?;

        if !response.status().is_success() {
            let body = response.text().await.unwrap_or_default();
            tracing::warn!(body = %body, "Email send failed");
        }

        Ok(())
    }
}
