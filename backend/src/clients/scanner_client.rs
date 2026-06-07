use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize)]
pub struct ScanPageRequest {
    pub scan_id: String,
    pub url: String,
    pub viewport: Viewport,
    pub options: ScanOptions,
    pub storage_dir: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Viewport {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Serialize)]
pub struct ScanOptions {
    pub run_axe: bool,
    pub capture_screenshot: bool,
    pub run_custom_checks: bool,
}

#[derive(Debug, Deserialize)]
pub struct ScanPageResponse {
    pub url: String,
    pub title: Option<String>,
    pub status_code: Option<i32>,
    pub screenshot_path: Option<String>,
    pub axe_results: Vec<AxeResult>,
    pub custom_results: Vec<CustomResult>,
    pub links: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct AxeResult {
    pub rule_id: String,
    pub impact: Option<String>,
    pub description: String,
    pub help: String,
    pub tags: Vec<String>,
    pub nodes: Vec<AxeNode>,
}

#[derive(Debug, Deserialize)]
pub struct AxeNode {
    pub target: Vec<String>,
    pub html: Option<String>,
    pub failure_summary: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CustomResult {
    pub rule_id: String,
    pub impact: String,
    pub description: String,
    pub help: String,
    pub tags: Vec<String>,
    pub nodes: Vec<AxeNode>,
}

pub struct ScannerClient {
    base_url: String,
    http: reqwest::Client,
}

impl ScannerClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(120))
                .build()
                .expect("Failed to build HTTP client"),
        }
    }

    pub async fn scan_page(&self, request: ScanPageRequest) -> AppResult<ScanPageResponse> {
        let url = format!("{}/scan", self.base_url);
        let response = self
            .http
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| AppError::External(format!("Scanner unreachable: {e}")))?;

        if !response.status().is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(AppError::External(format!("Scanner error: {body}")));
        }

        response
            .json::<ScanPageResponse>()
            .await
            .map_err(|e| AppError::External(format!("Invalid scanner response: {e}")))
    }

    pub async fn health(&self) -> AppResult<bool> {
        let url = format!("{}/health", self.base_url);
        match self.http.get(&url).send().await {
            Ok(r) => Ok(r.status().is_success()),
            Err(_) => Ok(false),
        }
    }
}
