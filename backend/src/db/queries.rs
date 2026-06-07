use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::db::models::*;
use crate::error::{AppError, AppResult};

pub async fn create_scan(
    pool: &PgPool,
    email: &str,
    url: &str,
    scan_type: ScanType,
) -> AppResult<Scan> {
    let max_pages = scan_type.max_pages();
    let scan = sqlx::query_as::<_, Scan>(
        r#"
        INSERT INTO scans (email, url, scan_type, max_pages, status)
        VALUES ($1, $2, $3, $4, 'queued')
        RETURNING *
        "#,
    )
    .bind(email)
    .bind(url)
    .bind(scan_type)
    .bind(max_pages)
    .fetch_one(pool)
    .await?;
    Ok(scan)
}

pub async fn get_scan(pool: &PgPool, id: Uuid) -> AppResult<Scan> {
    sqlx::query_as::<_, Scan>("SELECT * FROM scans WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Scan {id} not found")))
}

pub async fn update_scan_status(
    pool: &PgPool,
    id: Uuid,
    status: ScanStatus,
    error_message: Option<&str>,
) -> AppResult<()> {
    let now = Utc::now();
    let (started_at, completed_at) = match status {
        ScanStatus::Crawling | ScanStatus::Scanning => (Some(now), None),
        ScanStatus::Completed | ScanStatus::Failed => (None, Some(now)),
        _ => (None, None),
    };

    sqlx::query(
        r#"
        UPDATE scans SET
            status = $2,
            error_message = COALESCE($3, error_message),
            started_at = COALESCE(started_at, $4),
            completed_at = COALESCE($5, completed_at),
            updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(id)
    .bind(status)
    .bind(error_message)
    .bind(started_at)
    .bind(completed_at)
    .fetch_optional(pool)
    .await?;
    Ok(())
}

pub async fn update_scan_score(
    pool: &PgPool,
    id: Uuid,
    score: i32,
    executive_summary: &str,
) -> AppResult<()> {
    sqlx::query(
        "UPDATE scans SET score = $2, executive_summary = $3, updated_at = NOW() WHERE id = $1",
    )
    .bind(id)
    .bind(score)
    .bind(executive_summary)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn mark_scan_paid(pool: &PgPool, id: Uuid) -> AppResult<()> {
    sqlx::query("UPDATE scans SET paid = TRUE, updated_at = NOW() WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn create_scan_event(
    pool: &PgPool,
    scan_id: Uuid,
    event_type: &str,
    message: &str,
) -> AppResult<ScanEvent> {
    let event = sqlx::query_as::<_, ScanEvent>(
        "INSERT INTO scan_events (scan_id, event_type, message) VALUES ($1, $2, $3) RETURNING *",
    )
    .bind(scan_id)
    .bind(event_type)
    .bind(message)
    .fetch_one(pool)
    .await?;
    Ok(event)
}

pub async fn get_scan_events(pool: &PgPool, scan_id: Uuid) -> AppResult<Vec<ScanEvent>> {
    let events = sqlx::query_as::<_, ScanEvent>(
        "SELECT * FROM scan_events WHERE scan_id = $1 ORDER BY created_at ASC",
    )
    .bind(scan_id)
    .fetch_all(pool)
    .await?;
    Ok(events)
}

pub async fn create_scan_page(
    pool: &PgPool,
    scan_id: Uuid,
    url: &str,
) -> AppResult<ScanPage> {
    let page = sqlx::query_as::<_, ScanPage>(
        "INSERT INTO scan_pages (scan_id, url) VALUES ($1, $2) RETURNING *",
    )
    .bind(scan_id)
    .bind(url)
    .fetch_one(pool)
    .await?;
    Ok(page)
}

pub async fn update_scan_page(
    pool: &PgPool,
    id: Uuid,
    title: Option<&str>,
    status_code: Option<i32>,
    screenshot_path: Option<&str>,
    status: PageStatus,
) -> AppResult<()> {
    sqlx::query(
        r#"
        UPDATE scan_pages SET
            title = COALESCE($2, title),
            status_code = COALESCE($3, status_code),
            screenshot_path = COALESCE($4, screenshot_path),
            status = $5,
            scanned_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(id)
    .bind(title)
    .bind(status_code)
    .bind(screenshot_path)
    .bind(status)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_scan_pages(pool: &PgPool, scan_id: Uuid) -> AppResult<Vec<ScanPage>> {
    let pages = sqlx::query_as::<_, ScanPage>(
        "SELECT * FROM scan_pages WHERE scan_id = $1 ORDER BY created_at ASC",
    )
    .bind(scan_id)
    .fetch_all(pool)
    .await?;
    Ok(pages)
}

pub async fn create_issue(
    pool: &PgPool,
    scan_id: Uuid,
    page_id: Option<Uuid>,
    rule_id: &str,
    wcag_refs: &[String],
    severity: IssueSeverity,
    selector: Option<&str>,
    html_snippet: Option<&str>,
    screenshot_path: Option<&str>,
    raw_message: &str,
    component_type: Option<&str>,
) -> AppResult<Issue> {
    let issue = sqlx::query_as::<_, Issue>(
        r#"
        INSERT INTO issues (
            scan_id, page_id, rule_id, wcag_refs, severity,
            selector, html_snippet, screenshot_path, raw_message, component_type
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        RETURNING *
        "#,
    )
    .bind(scan_id)
    .bind(page_id)
    .bind(rule_id)
    .bind(wcag_refs)
    .bind(severity)
    .bind(selector)
    .bind(html_snippet)
    .bind(screenshot_path)
    .bind(raw_message)
    .bind(component_type)
    .fetch_one(pool)
    .await?;
    Ok(issue)
}

pub async fn update_issue_ai(
    pool: &PgPool,
    id: Uuid,
    summary: &str,
    impact: &str,
    fix: &str,
    task: &str,
    cursor_prompt: &str,
    acceptance: &str,
) -> AppResult<()> {
    sqlx::query(
        r#"
        UPDATE issues SET
            ai_summary = $2, ai_impact = $3, ai_fix = $4,
            ai_task = $5, ai_cursor_prompt = $6, ai_acceptance_criteria = $7,
            updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(id)
    .bind(summary)
    .bind(impact)
    .bind(fix)
    .bind(task)
    .bind(cursor_prompt)
    .bind(acceptance)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_issues(pool: &PgPool, scan_id: Uuid) -> AppResult<Vec<Issue>> {
    let issues = sqlx::query_as::<_, Issue>(
        r#"
        SELECT * FROM issues WHERE scan_id = $1
        ORDER BY
            CASE severity
                WHEN 'critical' THEN 1
                WHEN 'serious' THEN 2
                WHEN 'moderate' THEN 3
                WHEN 'minor' THEN 4
            END,
            created_at ASC
        "#,
    )
    .bind(scan_id)
    .fetch_all(pool)
    .await?;
    Ok(issues)
}

pub async fn get_severity_counts(pool: &PgPool, scan_id: Uuid) -> AppResult<Vec<SeverityCount>> {
    let counts = sqlx::query_as::<_, SeverityCount>(
        r#"
        SELECT severity, COUNT(*) as count
        FROM issues WHERE scan_id = $1
        GROUP BY severity
        "#,
    )
    .bind(scan_id)
    .fetch_all(pool)
    .await?;
    Ok(counts)
}

pub async fn create_payment(
    pool: &PgPool,
    scan_id: Uuid,
    amount: i32,
    currency: &str,
    session_id: &str,
) -> AppResult<Payment> {
    let payment = sqlx::query_as::<_, Payment>(
        r#"
        INSERT INTO payments (scan_id, amount, currency, provider_session_id, status)
        VALUES ($1, $2, $3, $4, 'pending')
        RETURNING *
        "#,
    )
    .bind(scan_id)
    .bind(amount)
    .bind(currency)
    .bind(session_id)
    .fetch_one(pool)
    .await?;
    Ok(payment)
}

pub async fn complete_payment(pool: &PgPool, session_id: &str, payment_id: &str) -> AppResult<Option<Uuid>> {
    let result: Option<(Uuid,)> = sqlx::query_as(
        r#"
        UPDATE payments SET
            status = 'completed',
            provider_payment_id = $2,
            updated_at = NOW()
        WHERE provider_session_id = $1
        RETURNING scan_id
        "#,
    )
    .bind(session_id)
    .bind(payment_id)
    .fetch_optional(pool)
    .await?;

    Ok(result.map(|r| r.0))
}

pub async fn list_scans_admin(pool: &PgPool, limit: i64) -> AppResult<Vec<Scan>> {
    let scans = sqlx::query_as::<_, Scan>(
        "SELECT * FROM scans ORDER BY created_at DESC LIMIT $1",
    )
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(scans)
}

pub async fn list_users_admin(pool: &PgPool) -> AppResult<Vec<User>> {
    let users = sqlx::query_as::<_, User>(
        "SELECT id, email, is_admin, created_at FROM users ORDER BY created_at DESC",
    )
    .fetch_all(pool)
    .await?;
    Ok(users)
}

pub async fn list_failed_scans(pool: &PgPool) -> AppResult<Vec<Scan>> {
    let scans = sqlx::query_as::<_, Scan>(
        "SELECT * FROM scans WHERE status = 'failed' ORDER BY created_at DESC LIMIT 50",
    )
    .fetch_all(pool)
    .await?;
    Ok(scans)
}

pub async fn get_or_create_user(pool: &PgPool, email: &str) -> AppResult<User> {
    if let Some(user) = sqlx::query_as::<_, User>(
        "SELECT id, email, is_admin, created_at FROM users WHERE email = $1",
    )
    .bind(email)
    .fetch_optional(pool)
    .await?
    {
        return Ok(user);
    }

    let user = sqlx::query_as::<_, User>(
        "INSERT INTO users (email) VALUES ($1) RETURNING id, email, is_admin, created_at",
    )
    .bind(email)
    .fetch_one(pool)
    .await?;
    Ok(user)
}

pub async fn check_rate_limit(
    pool: &PgPool,
    identifier: &str,
    action: &str,
    max_count: i32,
) -> AppResult<bool> {
    let allowed: bool = sqlx::query_scalar(
        r#"
        WITH current_window AS (
            SELECT COUNT(*)::INT as cnt
            FROM rate_limits
            WHERE identifier = $1
              AND action = $2
              AND window_start > NOW() - INTERVAL '1 hour'
        )
        SELECT (SELECT cnt FROM current_window) < $3
        "#,
    )
    .bind(identifier)
    .bind(action)
    .bind(max_count)
    .fetch_one(pool)
    .await?;

    if allowed {
        sqlx::query(
            r#"
            INSERT INTO rate_limits (identifier, action, count, window_start)
            VALUES ($1, $2, 1, date_trunc('hour', NOW()))
            ON CONFLICT (identifier, action, window_start)
            DO UPDATE SET count = rate_limits.count + 1
            "#,
        )
        .bind(identifier)
        .bind(action)
        .execute(pool)
        .await?;
    }

    Ok(allowed)
}

pub async fn list_user_scans(pool: &PgPool, email: &str) -> AppResult<Vec<Scan>> {
    let scans = sqlx::query_as::<_, Scan>(
        "SELECT * FROM scans WHERE email = $1 ORDER BY created_at DESC",
    )
    .bind(email)
    .fetch_all(pool)
    .await?;
    Ok(scans)
}

pub async fn delete_scan(pool: &PgPool, id: Uuid) -> AppResult<()> {
    sqlx::query("DELETE FROM scans WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
