use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://accessfix:accessfix@localhost:5432/accessfix".into());

    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect(&database_url)
        .await?;

    let migration = include_str!("../../migrations/001_initial.sql");
    sqlx::raw_sql(migration).execute(&pool).await?;

    println!("Migrations applied successfully.");
    Ok(())
}
