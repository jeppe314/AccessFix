use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "scan_status", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ScanStatus {
    Pending,
    Queued,
    Crawling,
    Scanning,
    Enriching,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "scan_type", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ScanType {
    Preview,
    SinglePage,
    SmallSite,
    Pro,
}

impl ScanType {
    pub fn max_pages(&self) -> i32 {
        match self {
            ScanType::Preview => 1,
            ScanType::SinglePage => 1,
            ScanType::SmallSite => 5,
            ScanType::Pro => 25,
        }
    }

    pub fn price_sek(&self) -> i32 {
        match self {
            ScanType::Preview => 0,
            ScanType::SinglePage => 399,
            ScanType::SmallSite => 1499,
            ScanType::Pro => 4499,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "issue_severity", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum IssueSeverity {
    Critical,
    Serious,
    Moderate,
    Minor,
}

impl IssueSeverity {
    pub fn from_impact(impact: &str) -> Self {
        match impact {
            "critical" => IssueSeverity::Critical,
            "serious" => IssueSeverity::Serious,
            "moderate" => IssueSeverity::Moderate,
            _ => IssueSeverity::Minor,
        }
    }

    pub fn score_penalty(&self) -> i32 {
        match self {
            IssueSeverity::Critical => 12,
            IssueSeverity::Serious => 6,
            IssueSeverity::Moderate => 3,
            IssueSeverity::Minor => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "page_status", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum PageStatus {
    Pending,
    Scanning,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "issue_status", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum IssueStatus {
    Open,
    Fixed,
    Ignored,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "payment_status", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    Pending,
    Completed,
    Failed,
    Refunded,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub is_admin: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Scan {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub email: String,
    pub url: String,
    pub status: ScanStatus,
    pub scan_type: ScanType,
    pub max_pages: i32,
    pub score: Option<i32>,
    pub paid: bool,
    pub executive_summary: Option<String>,
    pub error_message: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct ScanPage {
    pub id: Uuid,
    pub scan_id: Uuid,
    pub url: String,
    pub title: Option<String>,
    pub status_code: Option<i32>,
    pub screenshot_path: Option<String>,
    pub status: PageStatus,
    pub error_message: Option<String>,
    pub scanned_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Issue {
    pub id: Uuid,
    pub scan_id: Uuid,
    pub page_id: Option<Uuid>,
    pub rule_id: String,
    pub wcag_refs: Vec<String>,
    pub severity: IssueSeverity,
    pub selector: Option<String>,
    pub html_snippet: Option<String>,
    pub screenshot_path: Option<String>,
    pub raw_message: String,
    pub ai_summary: Option<String>,
    pub ai_impact: Option<String>,
    pub ai_fix: Option<String>,
    pub ai_task: Option<String>,
    pub ai_cursor_prompt: Option<String>,
    pub ai_acceptance_criteria: Option<String>,
    pub component_type: Option<String>,
    pub status: IssueStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct ScanEvent {
    pub id: Uuid,
    pub scan_id: Uuid,
    pub event_type: String,
    pub message: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Payment {
    pub id: Uuid,
    pub scan_id: Uuid,
    pub provider: String,
    pub provider_payment_id: Option<String>,
    pub provider_session_id: Option<String>,
    pub amount: i32,
    pub currency: String,
    pub status: PaymentStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct SeverityCount {
    pub severity: IssueSeverity,
    pub count: i64,
}
