use std::sync::Arc;

use hmac::{Hmac, Mac};
use sha2::Sha256;
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::Config;
use crate::db::models::ScanType;
use crate::db::queries;
use crate::error::{AppError, AppResult};
use crate::services::email_service::EmailService;

type HmacSha256 = Hmac<Sha256>;

#[derive(serde::Serialize)]
pub struct CheckoutResponse {
    pub checkout_url: Option<String>,
    pub session_id: Option<String>,
    pub demo_mode: bool,
    pub message: Option<String>,
}

pub struct PaymentService {
    db: PgPool,
    config: Arc<Config>,
    email: Arc<EmailService>,
    http: reqwest::Client,
}

impl PaymentService {
    pub fn new(db: PgPool, config: Arc<Config>, email: Arc<EmailService>) -> Self {
        Self {
            db,
            config,
            email,
            http: reqwest::Client::new(),
        }
    }

    pub async fn create_checkout(
        &self,
        scan_id: Uuid,
        scan_type: ScanType,
    ) -> AppResult<CheckoutResponse> {
        let scan = queries::get_scan(&self.db, scan_id).await?;
        let amount = scan_type.price_sek();

        if amount == 0 {
            return Err(AppError::BadRequest("This scan type is free".into()));
        }

        if let Some(stripe_key) = &self.config.stripe_secret_key {
            return self
                .create_stripe_checkout(scan_id, &scan.email, &scan.url, scan_type, amount, stripe_key)
                .await;
        }

        queries::mark_scan_paid(&self.db, scan_id).await?;
        queries::create_payment(&self.db, scan_id, amount, "sek", "demo_session")
            .await?;
        let _ = self
            .email
            .send_paid_report(&scan.email, scan_id, &scan.url)
            .await;

        Ok(CheckoutResponse {
            checkout_url: None,
            session_id: Some("demo_session".into()),
            demo_mode: true,
            message: Some(
                "Payment simulated (no Stripe key configured). Full report unlocked.".into(),
            ),
        })
    }

    async fn create_stripe_checkout(
        &self,
        scan_id: Uuid,
        email: &str,
        url: &str,
        scan_type: ScanType,
        amount: i32,
        stripe_key: &str,
    ) -> AppResult<CheckoutResponse> {
        let product_name = match scan_type {
            ScanType::SinglePage => "AccessFix Single Page Report",
            ScanType::SmallSite => "AccessFix Small Website Report (5 pages)",
            ScanType::Pro => "AccessFix Pro Report (25 pages)",
            ScanType::Preview => "AccessFix Report",
        };

        let success_url = format!(
            "{}/scans/{}/report?payment=success",
            self.config.frontend_url, scan_id
        );
        let cancel_url = format!(
            "{}/scans/{}/report?payment=cancelled",
            self.config.frontend_url, scan_id
        );

        let payload = serde_json::json!({
            "mode": "payment",
            "customer_email": email,
            "success_url": success_url,
            "cancel_url": cancel_url,
            "metadata": { "scan_id": scan_id.to_string() },
            "line_items": [{
                "quantity": 1,
                "price_data": {
                    "currency": "sek",
                    "unit_amount": amount * 100,
                    "product_data": {
                        "name": product_name,
                        "description": format!("Accessibility report for {url}")
                    }
                }
            }]
        });

        let response = self
            .http
            .post("https://api.stripe.com/v1/checkout/sessions")
            .header("Authorization", format!("Bearer {stripe_key}"))
            .form(&flatten_stripe_form(&payload))
            .send()
            .await
            .map_err(|e| AppError::External(format!("Stripe error: {e}")))?;

        if !response.status().is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(AppError::External(format!("Stripe error: {body}")));
        }

        let session: serde_json::Value = response
            .json()
            .await
            .map_err(|e| AppError::External(format!("Stripe parse error: {e}")))?;

        let session_id = session["id"]
            .as_str()
            .ok_or_else(|| AppError::External("Missing session id".into()))?
            .to_string();
        let checkout_url = session["url"].as_str().map(String::from);

        queries::create_payment(&self.db, scan_id, amount, "sek", &session_id).await?;

        Ok(CheckoutResponse {
            checkout_url,
            session_id: Some(session_id),
            demo_mode: false,
            message: None,
        })
    }

    pub async fn handle_webhook(&self, payload: &str, signature: &str) -> AppResult<()> {
        let webhook_secret = self
            .config
            .stripe_webhook_secret
            .as_ref()
            .ok_or_else(|| AppError::Internal("Webhook secret not configured".into()))?;

        verify_stripe_signature(payload, signature, webhook_secret)?;

        let event: serde_json::Value = serde_json::from_str(payload)
            .map_err(|e| AppError::BadRequest(format!("Invalid JSON: {e}")))?;

        if event["type"].as_str() == Some("checkout.session.completed") {
            let session = &event["data"]["object"];
            let session_id = session["id"].as_str().unwrap_or("");
            let payment_intent = session["payment_intent"]
                .as_str()
                .unwrap_or(session_id);

            if let Some(scan_id) =
                queries::complete_payment(&self.db, session_id, payment_intent).await?
            {
                queries::mark_scan_paid(&self.db, scan_id).await?;
                let scan = queries::get_scan(&self.db, scan_id).await?;
                let _ = self
                    .email
                    .send_paid_report(&scan.email, scan_id, &scan.url)
                    .await;
            }
        }

        Ok(())
    }
}

fn flatten_stripe_form(value: &serde_json::Value) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    flatten_json("", value, &mut pairs);
    pairs
}

fn flatten_json(prefix: &str, value: &serde_json::Value, pairs: &mut Vec<(String, String)>) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, val) in map {
                let new_prefix = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}[{key}]")
                };
                flatten_json(&new_prefix, val, pairs);
            }
        }
        serde_json::Value::Array(arr) => {
            for (i, val) in arr.iter().enumerate() {
                flatten_json(&format!("{prefix}[{i}]"), val, pairs);
            }
        }
        serde_json::Value::String(s) => {
            pairs.push((prefix.to_string(), s.clone()));
        }
        serde_json::Value::Number(n) => {
            pairs.push((prefix.to_string(), n.to_string()));
        }
        serde_json::Value::Bool(b) => {
            pairs.push((prefix.to_string(), b.to_string()));
        }
        _ => {}
    }
}

fn verify_stripe_signature(payload: &str, signature: &str, secret: &str) -> AppResult<()> {
    let mut timestamp = None;
    let mut sig = None;

    for part in signature.split(',') {
        let mut kv = part.splitn(2, '=');
        match (kv.next(), kv.next()) {
            (Some("t"), Some(t)) => timestamp = Some(t),
            (Some("v1"), Some(s)) => sig = Some(s),
            _ => {}
        }
    }

    let timestamp = timestamp.ok_or_else(|| AppError::BadRequest("Missing timestamp".into()))?;
    let sig = sig.ok_or_else(|| AppError::BadRequest("Missing signature".into()))?;

    let signed_payload = format!("{timestamp}.{payload}");
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|e| AppError::Internal(format!("HMAC error: {e}")))?;
    mac.update(signed_payload.as_bytes());
    let expected = hex::encode(mac.finalize().into_bytes());

    if expected != sig {
        return Err(AppError::BadRequest("Invalid webhook signature".into()));
    }

    Ok(())
}
