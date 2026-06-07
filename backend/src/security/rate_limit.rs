use sqlx::PgPool;

use crate::config::Config;
use crate::error::{AppError, AppResult};
use crate::db::queries;

pub async fn check_scan_rate_limit(pool: &PgPool, config: &Config, identifier: &str) -> AppResult<()> {
    let allowed = queries::check_rate_limit(
        pool,
        identifier,
        "create_scan",
        config.rate_limit_scans_per_hour as i32,
    )
    .await?;

    if !allowed {
        return Err(AppError::RateLimited(
            "Too many scans. Please try again later.".into(),
        ));
    }

    Ok(())
}
