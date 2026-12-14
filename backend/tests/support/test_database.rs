use std::str::FromStr;

use sqlx::{PgPool, postgres::PgConnectOptions, postgres::PgPoolOptions};

const TEST_DATABASE_NAME: &str = "personal_expense_tracker_test";

pub async fn connect() -> PgPool {
    // Cargo does not load .env automatically. Load it here so IDE test runners work too.
    let _ = dotenvy::dotenv();
    let migration_url = std::env::var("MIGRATION_DATABASE_URL")
        .expect("MIGRATION_DATABASE_URL must be set in backend/.env or the environment");
    let options = PgConnectOptions::from_str(&migration_url)
        .expect("MIGRATION_DATABASE_URL must be a valid PostgreSQL URL")
        .database(TEST_DATABASE_NAME);

    PgPoolOptions::new()
        .max_connections(8)
        .connect_with(options)
        .await
        .expect("connect to personal_expense_tracker_test; create this disposable database first")
}
