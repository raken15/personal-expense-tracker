use personal_expense_tracker_api::MIGRATOR;
use rust_decimal::Decimal;
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

// Set DATABASE_URL to a disposable PostgreSQL database to run this integration check.
#[tokio::test]
async fn migrations_enforce_identity_ownership_precision_and_soft_delete_rules() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        eprintln!("skipping PostgreSQL schema test: DATABASE_URL is not set");
        return;
    };

    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&database_url)
        .await
        .expect("connect to disposable PostgreSQL database");
    MIGRATOR
        .run(&pool)
        .await
        .expect("apply database migrations");

    let user_a = Uuid::new_v4();
    let user_b = Uuid::new_v4();
    let identity_a = Uuid::new_v4();
    let category_a = Uuid::new_v4();

    sqlx::query("INSERT INTO app_users (id) VALUES ($1), ($2)")
        .bind(user_a)
        .bind(user_b)
        .execute(&pool)
        .await
        .expect("create fixture users");

    sqlx::query(
        "INSERT INTO external_identities (id, user_id, issuer, subject) VALUES ($1, $2, $3, $4)",
    )
    .bind(identity_a)
    .bind(user_a)
    .bind("https://issuer.example/")
    .bind(format!("subject-{user_a}"))
    .execute(&pool)
    .await
    .expect("create identity");

    let duplicate_identity = sqlx::query(
        "INSERT INTO external_identities (id, user_id, issuer, subject) VALUES ($1, $2, $3, $4)",
    )
    .bind(Uuid::new_v4())
    .bind(user_b)
    .bind("https://issuer.example/")
    .bind(format!("subject-{user_a}"))
    .execute(&pool)
    .await;
    assert!(
        duplicate_identity.is_err(),
        "duplicate identity must be rejected"
    );

    sqlx::query("INSERT INTO categories (id, user_id, name, name_normalized) VALUES ($1, $2, 'Food', 'food')")
        .bind(category_a)
        .bind(user_a)
        .execute(&pool)
        .await
        .expect("create fixture category");

    let duplicate_category = sqlx::query(
        "INSERT INTO categories (id, user_id, name, name_normalized) VALUES ($1, $2, 'Food', 'food')",
    )
    .bind(Uuid::new_v4())
    .bind(user_a)
    .execute(&pool)
    .await;
    assert!(
        duplicate_category.is_err(),
        "duplicate active category name must be rejected"
    );

    let cross_user_category = sqlx::query(
        "INSERT INTO transactions (id, user_id, category_id, category_name_snapshot, kind, amount, currency, occurred_at) VALUES ($1, $2, $3, 'Food', 'expense', 1.00, 'USD', now())",
    )
    .bind(Uuid::new_v4())
    .bind(user_b)
    .bind(category_a)
    .execute(&pool)
    .await;
    assert!(
        cross_user_category.is_err(),
        "cross-user category reference must be rejected"
    );

    let excess_precision = sqlx::query(
        "INSERT INTO transactions (id, user_id, kind, amount, currency, occurred_at) VALUES ($1, $2, 'expense', $3, 'USD', now())",
    )
    .bind(Uuid::new_v4())
    .bind(user_a)
    .bind(Decimal::new(1001, 3))
    .execute(&pool)
    .await;
    assert!(
        excess_precision.is_err(),
        "currency precision must be enforced"
    );

    let excess_storage_scale = sqlx::query(
        "INSERT INTO transactions (id, user_id, kind, amount, currency, occurred_at) VALUES ($1, $2, 'expense', $3, 'KWD', now())",
    )
    .bind(Uuid::new_v4())
    .bind(user_a)
    .bind(Decimal::new(10001, 4))
    .execute(&pool)
    .await;
    assert!(
        excess_storage_scale.is_err(),
        "more than three fractional places must be rejected without rounding"
    );

    let unsupported_currency = sqlx::query(
        "INSERT INTO transactions (id, user_id, kind, amount, currency, occurred_at) VALUES ($1, $2, 'expense', 1.00, 'ZZZ', now())",
    )
    .bind(Uuid::new_v4())
    .bind(user_a)
    .execute(&pool)
    .await;
    assert!(
        unsupported_currency.is_err(),
        "unsupported currency must be rejected"
    );

    sqlx::query("UPDATE categories SET deleted_at = now() WHERE id = $1")
        .bind(category_a)
        .execute(&pool)
        .await
        .expect("soft delete category");
    let replacement_category = Uuid::new_v4();
    sqlx::query("INSERT INTO categories (id, user_id, name, name_normalized) VALUES ($1, $2, 'Food', 'food')")
        .bind(replacement_category)
        .bind(user_a)
        .execute(&pool)
        .await
        .expect("reuse soft-deleted category name");

    let rolled_back_id = Uuid::new_v4();
    let mut transaction = pool.begin().await.expect("start atomic write transaction");
    sqlx::query(
        "INSERT INTO transactions (id, user_id, kind, amount, currency, occurred_at) VALUES ($1, $2, 'expense', 2.50, 'USD', now())",
    )
    .bind(rolled_back_id)
    .bind(user_a)
    .execute(&mut *transaction)
    .await
    .expect("write transaction fixture");
    transaction
        .rollback()
        .await
        .expect("roll back atomic write");

    let persisted_count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM transactions WHERE id = $1")
            .bind(rolled_back_id)
            .fetch_one(&pool)
            .await
            .expect("check rolled-back row");
    assert_eq!(persisted_count, 0, "rolled-back write must leave no row");

    sqlx::query("DELETE FROM categories WHERE user_id IN ($1, $2)")
        .bind(user_a)
        .bind(user_b)
        .execute(&pool)
        .await
        .expect("remove fixture categories");
    sqlx::query("DELETE FROM external_identities WHERE id = $1")
        .bind(identity_a)
        .execute(&pool)
        .await
        .expect("remove fixture identity");
    sqlx::query("DELETE FROM app_users WHERE id IN ($1, $2)")
        .bind(user_a)
        .bind(user_b)
        .execute(&pool)
        .await
        .expect("remove fixture users");

    pool.close().await;
}
