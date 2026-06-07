use std::sync::Arc;

use redis::aio::ConnectionManager;
use sqlx::PgPool;

use crate::config::Config;
use crate::services::ai_service::AiService;
use crate::services::email_service::EmailService;
use crate::services::export_service::ExportService;
use crate::services::payment_service::PaymentService;
use crate::services::report_service::ReportService;
use crate::services::scan_service::ScanService;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub redis: ConnectionManager,
    pub config: Arc<Config>,
    pub scan_service: Arc<ScanService>,
    pub report_service: Arc<ReportService>,
    pub ai_service: Arc<AiService>,
    pub payment_service: Arc<PaymentService>,
    pub email_service: Arc<EmailService>,
    pub export_service: Arc<ExportService>,
}
