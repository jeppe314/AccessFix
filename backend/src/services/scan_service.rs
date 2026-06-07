use std::sync::Arc;

use sqlx::PgPool;
use uuid::Uuid;

use crate::clients::scanner_client::{ScanOptions, ScanPageRequest, ScannerClient, Viewport};
use crate::clients::storage_client::StorageClient;
use crate::config::Config;
use crate::db::models::*;
use crate::db::queries;
use crate::error::{AppError, AppResult};
use crate::security::url_validation::{normalize_url, validate_url};
use crate::services::ai_service::AiService;

pub struct ScanService {
    db: PgPool,
    config: Arc<Config>,
    scanner: ScannerClient,
    storage: StorageClient,
    ai: Arc<AiService>,
}

impl ScanService {
    pub fn new(db: PgPool, config: Arc<Config>, ai: Arc<AiService>) -> Self {
        Self {
            scanner: ScannerClient::new(&config.scanner_url),
            storage: StorageClient::new(&config.storage_path),
            db,
            config,
            ai,
        }
    }

    pub async fn create_scan(
        &self,
        email: &str,
        url: &str,
        scan_type: ScanType,
        client_ip: &str,
    ) -> AppResult<Scan> {
        crate::security::rate_limit::check_scan_rate_limit(
            &self.db,
            &self.config,
            client_ip,
        )
        .await?;

        let validated_url = validate_url(url)?;
        queries::get_or_create_user(&self.db, email).await?;
        let scan = queries::create_scan(&self.db, email, &validated_url, scan_type).await?;

        queries::create_scan_event(
            &self.db,
            scan.id,
            "created",
            &format!("Scan created for {validated_url}"),
        )
        .await?;

        let scan_id = scan.id;
        let service = self.clone_refs();
        tokio::spawn(async move {
            if let Err(e) = service.process_scan(scan_id).await {
                tracing::error!(scan_id = %scan_id, error = %e, "Scan processing failed");
                let _ = queries::update_scan_status(
                    &service.db,
                    scan_id,
                    ScanStatus::Failed,
                    Some(&e.to_string()),
                )
                .await;
                let _ = queries::create_scan_event(
                    &service.db,
                    scan_id,
                    "failed",
                    &format!("Scan failed: {e}"),
                )
                .await;
            }
        });

        Ok(scan)
    }

    fn clone_refs(&self) -> ScanService {
        ScanService {
            db: self.db.clone(),
            config: self.config.clone(),
            scanner: ScannerClient::new(&self.config.scanner_url),
            storage: StorageClient::new(&self.config.storage_path),
            ai: self.ai.clone(),
        }
    }

    pub async fn process_scan(&self, scan_id: Uuid) -> AppResult<()> {
        let scan = queries::get_scan(&self.db, scan_id).await?;

        queries::update_scan_status(&self.db, scan_id, ScanStatus::Crawling, None).await?;
        queries::create_scan_event(&self.db, scan_id, "crawling", "Discovering pages to scan")
            .await?;

        let storage_dir = self
            .storage
            .ensure_dir(&format!("scans/{scan_id}"))
            .await?;

        let mut urls_to_scan = vec![scan.url.clone()];
        let mut scanned_urls: Vec<String> = Vec::new();
        let max_pages = scan.max_pages as usize;

        queries::update_scan_status(&self.db, scan_id, ScanStatus::Scanning, None).await?;

        while !urls_to_scan.is_empty() && scanned_urls.len() < max_pages {
            let url = urls_to_scan.remove(0);
            if scanned_urls.contains(&url) {
                continue;
            }

            queries::create_scan_event(
                &self.db,
                scan_id,
                "scanning",
                &format!("Scanning {url}"),
            )
            .await?;

            let page = queries::create_scan_page(&self.db, scan_id, &url).await?;

            let result = self
                .scanner
                .scan_page(ScanPageRequest {
                    scan_id: scan_id.to_string(),
                    url: url.clone(),
                    viewport: Viewport {
                        width: 1440,
                        height: 900,
                    },
                    options: ScanOptions {
                        run_axe: true,
                        capture_screenshot: true,
                        run_custom_checks: true,
                    },
                    storage_dir: storage_dir.to_string_lossy().to_string(),
                })
                .await;

            match result {
                Ok(response) => {
                    let screenshot = response.screenshot_path.as_deref();
                    queries::update_scan_page(
                        &self.db,
                        page.id,
                        response.title.as_deref(),
                        response.status_code,
                        screenshot,
                        PageStatus::Completed,
                    )
                    .await?;

                    self.store_axe_results(scan_id, page.id, &response.axe_results)
                        .await?;
                    self.store_custom_results(scan_id, page.id, &response.custom_results)
                        .await?;

                    if scanned_urls.len() + 1 < max_pages {
                        for link in &response.links {
                            if let Some(normalized) = normalize_url(link, &scan.url) {
                                if !scanned_urls.contains(&normalized)
                                    && !urls_to_scan.contains(&normalized)
                                {
                                    urls_to_scan.push(normalized);
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    queries::update_scan_page(
                        &self.db,
                        page.id,
                        None,
                        None,
                        None,
                        PageStatus::Failed,
                    )
                    .await?;
                    tracing::warn!(url = %url, error = %e, "Page scan failed");
                }
            }

            scanned_urls.push(url);
        }

        queries::create_scan_event(
            &self.db,
            scan_id,
            "enriching",
            "Generating AI explanations and report",
        )
        .await?;
        queries::update_scan_status(&self.db, scan_id, ScanStatus::Enriching, None).await?;

        self.ai.enrich_scan(scan_id).await?;
        self.ai.generate_report_summary(scan_id).await?;

        queries::update_scan_status(&self.db, scan_id, ScanStatus::Completed, None).await?;
        queries::create_scan_event(
            &self.db,
            scan_id,
            "completed",
            "Scan completed successfully",
        )
        .await?;

        Ok(())
    }

    async fn store_axe_results(
        &self,
        scan_id: Uuid,
        page_id: Uuid,
        results: &[crate::clients::scanner_client::AxeResult],
    ) -> AppResult<()> {
        for result in results {
            let severity = IssueSeverity::from_impact(result.impact.as_deref().unwrap_or("minor"));
            let wcag_refs = extract_wcag_refs(&result.tags);
            let component = infer_component_type(&result.rule_id);

            for node in &result.nodes {
                let selector = node.target.first().map(|s| s.as_str());
                let message = node
                    .failure_summary
                    .as_deref()
                    .or(Some(result.help.as_str()))
                    .unwrap_or(&result.description);

                queries::create_issue(
                    &self.db,
                    scan_id,
                    Some(page_id),
                    &result.rule_id,
                    &wcag_refs,
                    severity,
                    selector,
                    node.html.as_deref(),
                    None,
                    message,
                    component.as_deref(),
                )
                .await?;
            }
        }
        Ok(())
    }

    async fn store_custom_results(
        &self,
        scan_id: Uuid,
        page_id: Uuid,
        results: &[crate::clients::scanner_client::CustomResult],
    ) -> AppResult<()> {
        for result in results {
            let severity = IssueSeverity::from_impact(&result.impact);
            let wcag_refs = extract_wcag_refs(&result.tags);
            let component = infer_component_type(&result.rule_id);

            for node in &result.nodes {
                let selector = node.target.first().map(|s| s.as_str());
                queries::create_issue(
                    &self.db,
                    scan_id,
                    Some(page_id),
                    &result.rule_id,
                    &wcag_refs,
                    severity,
                    selector,
                    node.html.as_deref(),
                    None,
                    &result.help,
                    component.as_deref(),
                )
                .await?;
            }
        }
        Ok(())
    }

    pub async fn get_scan(&self, id: Uuid) -> AppResult<Scan> {
        queries::get_scan(&self.db, id).await
    }

    pub async fn get_events(&self, id: Uuid) -> AppResult<Vec<ScanEvent>> {
        queries::get_scan_events(&self.db, id).await
    }

    pub async fn delete_scan(&self, id: Uuid) -> AppResult<()> {
        queries::delete_scan(&self.db, id).await
    }

    pub async fn list_by_email(&self, email: &str) -> AppResult<Vec<Scan>> {
        queries::list_user_scans(&self.db, email).await
    }
}

fn extract_wcag_refs(tags: &[String]) -> Vec<String> {
    tags.iter()
        .filter_map(|t| {
            if t.starts_with("wcag") {
                Some(map_wcag_tag(t))
            } else {
                None
            }
        })
        .collect()
}

fn map_wcag_tag(tag: &str) -> String {
    match tag {
        "wcag2a" => "WCAG 2.0 Level A".into(),
        "wcag2aa" => "WCAG 2.0 Level AA".into(),
        "wcag21a" => "WCAG 2.1 Level A".into(),
        "wcag21aa" => "WCAG 2.1 Level AA".into(),
        "wcag22aa" => "WCAG 2.2 Level AA".into(),
        t if t.starts_with("wcag") && t.len() >= 8 => {
            let num = &t[4..];
            if num.len() >= 3 {
                format!("WCAG {}.{}.{}", &num[0..1], &num[1..2], &num[2..])
            } else {
                t.to_string()
            }
        }
        other => other.to_string(),
    }
}

fn infer_component_type(rule_id: &str) -> Option<String> {
    let lower = rule_id.to_lowercase();
    if lower.contains("label") || lower.contains("form") || lower.contains("input") {
        Some("form".into())
    } else if lower.contains("heading") {
        Some("heading".into())
    } else if lower.contains("link") {
        Some("link".into())
    } else if lower.contains("button") {
        Some("button".into())
    } else if lower.contains("image") || lower.contains("alt") {
        Some("image".into())
    } else if lower.contains("color") || lower.contains("contrast") {
        Some("visual".into())
    } else if lower.contains("aria") {
        Some("aria".into())
    } else {
        Some("general".into())
    }
}
