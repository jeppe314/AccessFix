mod config;
mod error;
mod state;
mod db;
mod security;
mod clients;
mod services;
mod routes;

use std::sync::Arc;

use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::Config;
use crate::services::ai_service::AiService;
use crate::services::email_service::EmailService;
use crate::services::export_service::ExportService;
use crate::services::payment_service::PaymentService;
use crate::services::report_service::ReportService;
use crate::services::scan_service::ScanService;
use crate::state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "accessfix_backend=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Arc::new(Config::from_env());

    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;

    run_migrations(&db).await?;

    let redis_client = redis::Client::open(config.redis_url.as_str())?;
    let redis = redis::aio::ConnectionManager::new(redis_client).await?;

    tokio::fs::create_dir_all(&config.storage_path).await?;

    let ai_service = Arc::new(AiService::new(db.clone(), config.clone()));
    let email_service = Arc::new(EmailService::new(config.clone()));
    let report_service = Arc::new(ReportService::new(db.clone()));
    let export_service = Arc::new(ExportService::new(db.clone()));
    let payment_service = Arc::new(PaymentService::new(
        db.clone(),
        config.clone(),
        email_service.clone(),
    ));
    let scan_service = Arc::new(ScanService::new(
        db.clone(),
        config.clone(),
        ai_service.clone(),
    ));

    let state = AppState {
        db,
        redis,
        config: config.clone(),
        scan_service,
        report_service,
        ai_service,
        payment_service,
        email_service,
        export_service,
    };

    let app = routes::create_router(state);
    let addr = format!("{}:{}", config.api_host, config.api_port);
    let listener = TcpListener::bind(&addr).await?;
    tracing::info!("AccessFix API listening on {addr}");

    axum::serve(listener, app).await?;
    Ok(())
}

async fn run_migrations(pool: &sqlx::PgPool) -> anyhow::Result<()> {
    let migration = include_str!("../migrations/001_initial.sql");
    sqlx::raw_sql(migration).execute(pool).await?;
    Ok(())
}
