use personal_expense_tracker_api::MIGRATOR;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = std::env::var("DATABASE_URL")?;
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect(&database_url)
        .await?;

    MIGRATOR.run(&pool).await?;
    println!("Database migrations are up to date.");
    pool.close().await;
    Ok(())
}
