use axum::{
    Extension, Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
    routing::get,
};
use personal_expense_tracker_api::{
    MIGRATOR, account::Account, api::AppState, category, config::Config, summary, transaction,
};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

#[path = "support/test_database.rs"]
mod test_database;

fn app(pool: sqlx::PgPool, owner_id: Uuid) -> Router {
    let config = Config {
        database_url: String::new(),
        bind_address: "127.0.0.1:3000".to_owned(),
        auth0_issuer: None,
        auth0_audience: None,
        allowed_origins: Vec::new(),
        request_limit_per_minute: 10_000,
        write_limit_per_minute: 10_000,
    };
    let state = AppState::new(pool, None, &config);
    Router::new()
        .route("/categories", get(category::list).post(category::create))
        .route(
            "/categories/{id}",
            axum::routing::patch(category::update).delete(category::delete),
        )
        .route(
            "/transactions",
            get(transaction::list).post(transaction::create),
        )
        .route(
            "/transactions/{id}",
            get(transaction::get)
                .patch(transaction::update)
                .delete(transaction::delete),
        )
        .route("/reports/summary", get(summary::get))
        .with_state(state)
        .layer(Extension(Account {
            id: owner_id,
            email: None,
            status: "active",
        }))
}

async fn send(
    app: Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> axum::response::Response {
    let mut request = Request::builder().method(method).uri(uri);
    let body = if let Some(body) = body {
        request = request.header(header::CONTENT_TYPE, "application/json");
        Body::from(body.to_string())
    } else {
        Body::empty()
    };
    app.oneshot(request.body(body).expect("build request"))
        .await
        .expect("call protected API handler")
}

async fn response_json(response: axum::response::Response) -> Value {
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read response body");
    serde_json::from_slice(&bytes).expect("parse response JSON")
}

#[tokio::test]
async fn categories_transactions_pagination_and_summaries_are_owner_scoped() {
    let pool = test_database::connect().await;
    MIGRATOR.run(&pool).await.expect("apply test migrations");

    let owner_a = Uuid::new_v4();
    let owner_b = Uuid::new_v4();
    sqlx::query("INSERT INTO app_users (id) VALUES ($1),($2)")
        .bind(owner_a)
        .bind(owner_b)
        .execute(&pool)
        .await
        .expect("create fixture users");

    let app_a = app(pool.clone(), owner_a);
    let app_b = app(pool.clone(), owner_b);
    let created_category = send(
        app_a.clone(),
        "POST",
        "/categories",
        Some(json!({"name":"  Cafe\u{301}  "})),
    )
    .await;
    assert_eq!(created_category.status(), StatusCode::CREATED);
    let category = response_json(created_category).await;
    let category_id = category["id"].as_str().expect("category id");
    assert_eq!(category["name"], "Caf\u{e9}");

    let duplicate = send(
        app_a.clone(),
        "POST",
        "/categories",
        Some(json!({"name":"café"})),
    )
    .await;
    assert_eq!(duplicate.status(), StatusCode::CONFLICT);
    let blank_name = send(
        app_a.clone(),
        "POST",
        "/categories",
        Some(json!({"name":"   "})),
    )
    .await;
    assert_eq!(blank_name.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let other_category = send(
        app_b.clone(),
        "POST",
        "/categories",
        Some(json!({"name":"Cafe"})),
    )
    .await;
    assert_eq!(other_category.status(), StatusCode::CREATED);
    let other_category = response_json(other_category).await;
    let list_a = send(app_a.clone(), "GET", "/categories", None).await;
    let list_a = response_json(list_a).await;
    assert_eq!(list_a.as_array().expect("category list").len(), 1);

    let created_expense = send(
        app_a.clone(),
        "POST",
        "/transactions",
        Some(json!({
            "kind":"expense", "amount":"12.34", "currency":"USD",
            "occurred_at":"2026-12-13T23:59:59Z", "category_id":category_id,
            "description":"Coffee"
        })),
    )
    .await;
    assert_eq!(created_expense.status(), StatusCode::CREATED);
    let expense = response_json(created_expense).await;
    let expense_id = expense["id"].as_str().expect("transaction id").to_owned();
    assert_eq!(expense["amount"], "12.34");
    assert_eq!(expense["category_name"], "Caf\u{e9}");

    let renamed = send(
        app_a.clone(),
        "PATCH",
        &format!("/categories/{category_id}"),
        Some(json!({"name":"Dining"})),
    )
    .await;
    assert_eq!(renamed.status(), StatusCode::OK);
    let fetched_expense = send(
        app_a.clone(),
        "GET",
        &format!("/transactions/{expense_id}"),
        None,
    )
    .await;
    assert_eq!(
        response_json(fetched_expense).await["category_name"],
        "Caf\u{e9}"
    );

    let updated_expense = send(
        app_a.clone(),
        "PATCH",
        &format!("/transactions/{expense_id}"),
        Some(json!({
            "kind":"expense", "amount":"15.34", "currency":"USD",
            "occurred_at":"2026-12-13T23:59:59Z", "category_id":category_id,
            "description":"Coffee updated"
        })),
    )
    .await;
    assert_eq!(updated_expense.status(), StatusCode::OK);
    assert_eq!(
        response_json(updated_expense).await["category_name"],
        "Dining"
    );

    let assigned_foreign_category = send(
        app_a.clone(),
        "POST",
        "/transactions",
        Some(json!({
            "kind":"expense", "amount":"2.00", "currency":"USD",
            "occurred_at":"2026-12-13T12:00:00Z", "category_id":other_category["id"]
        })),
    )
    .await;
    assert_eq!(
        assigned_foreign_category.status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    let created_income = send(
        app_a.clone(),
        "POST",
        "/transactions",
        Some(json!({
            "kind":"income", "amount":"20.00", "currency":"EUR",
            "occurred_at":"2026-12-13T12:00:00Z"
        })),
    )
    .await;
    assert_eq!(created_income.status(), StatusCode::CREATED);
    let income = response_json(created_income).await;
    assert!(income["id"].as_str().is_some());

    let first_page = send(app_a.clone(), "GET", "/transactions?limit=1", None).await;
    let first_page = response_json(first_page).await;
    assert_eq!(first_page["items"].as_array().expect("first page").len(), 1);
    assert_eq!(first_page["total_count"], 2);
    let cursor = first_page["next_cursor"].as_str().expect("next cursor");
    let second_page = send(
        app_a.clone(),
        "GET",
        &format!("/transactions?limit=1&cursor={cursor}"),
        None,
    )
    .await;
    let second_page = response_json(second_page).await;
    assert_eq!(
        second_page["items"].as_array().expect("second page").len(),
        1
    );
    assert_eq!(second_page["total_count"], 2);
    let other_owner_page = send(app_b.clone(), "GET", "/transactions?limit=1", None).await;
    assert_eq!(response_json(other_owner_page).await["total_count"], 0);
    let oversized_page = send(app_a.clone(), "GET", "/transactions?limit=101", None).await;
    assert_eq!(oversized_page.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let summary = send(
        app_a.clone(),
        "GET",
        "/reports/summary?from=2026-12-13&to=2026-12-13",
        None,
    )
    .await;
    assert_eq!(summary.status(), StatusCode::OK);
    let summary = response_json(summary).await;
    assert_eq!(summary.as_array().expect("currency totals").len(), 2);
    assert!(summary.as_array().unwrap().iter().any(|row| {
        row["currency"] == "USD" && row["expenses"] == "15.34" && row["net"] == "-15.34"
    }));
    assert!(summary.as_array().unwrap().iter().any(|row| {
        row["currency"] == "EUR" && row["income"] == "20.00" && row["net"] == "20.00"
    }));
    let summary_b = send(
        app_b.clone(),
        "GET",
        "/reports/summary?from=2026-12-13&to=2026-12-13",
        None,
    )
    .await;
    assert!(
        response_json(summary_b)
            .await
            .as_array()
            .expect("other user's summary")
            .is_empty()
    );
    let excessive_range = send(
        app_a.clone(),
        "GET",
        "/reports/summary?from=2025-12-12&to=2026-12-13",
        None,
    )
    .await;
    assert_eq!(excessive_range.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let deleted_category = send(
        app_a.clone(),
        "DELETE",
        &format!("/categories/{category_id}"),
        None,
    )
    .await;
    assert_eq!(deleted_category.status(), StatusCode::NO_CONTENT);
    let expense_after_category_delete = send(
        app_a.clone(),
        "GET",
        &format!("/transactions/{expense_id}"),
        None,
    )
    .await;
    assert_eq!(
        response_json(expense_after_category_delete).await["category_name"],
        "Dining"
    );
    let listed_after_category_delete = send(app_a.clone(), "GET", "/categories", None).await;
    assert!(
        response_json(listed_after_category_delete)
            .await
            .as_array()
            .expect("active category list")
            .is_empty()
    );
    let assigned_deleted_category = send(
        app_a.clone(),
        "POST",
        "/transactions",
        Some(json!({
            "kind":"expense", "amount":"2.00", "currency":"USD",
            "occurred_at":"2026-12-13T12:00:00Z", "category_id":category_id
        })),
    )
    .await;
    assert_eq!(
        assigned_deleted_category.status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    let deleted_income = send(
        app_a.clone(),
        "DELETE",
        &format!("/transactions/{}", income["id"].as_str().unwrap()),
        None,
    )
    .await;
    assert_eq!(deleted_income.status(), StatusCode::NO_CONTENT);
    let deleted_income_read = send(
        app_a.clone(),
        "GET",
        &format!("/transactions/{}", income["id"].as_str().unwrap()),
        None,
    )
    .await;
    assert_eq!(deleted_income_read.status(), StatusCode::NOT_FOUND);
    let page_after_delete = send(app_a.clone(), "GET", "/transactions?limit=1", None).await;
    assert_eq!(response_json(page_after_delete).await["total_count"], 1);
    let summary_after_income_delete = send(
        app_a.clone(),
        "GET",
        "/reports/summary?from=2026-12-13&to=2026-12-13",
        None,
    )
    .await;
    let summary_after_income_delete = response_json(summary_after_income_delete).await;
    assert_eq!(summary_after_income_delete.as_array().unwrap().len(), 1);
    assert_eq!(summary_after_income_delete[0]["currency"], "USD");

    let foreign_read = send(
        app_b.clone(),
        "GET",
        &format!("/transactions/{expense_id}"),
        None,
    )
    .await;
    assert_eq!(foreign_read.status(), StatusCode::NOT_FOUND);
    let foreign_delete = send(app_b, "DELETE", &format!("/categories/{category_id}"), None).await;
    assert_eq!(foreign_delete.status(), StatusCode::NOT_FOUND);

    sqlx::query("DELETE FROM transactions WHERE user_id IN ($1,$2)")
        .bind(owner_a)
        .bind(owner_b)
        .execute(&pool)
        .await
        .expect("remove fixture transactions");
    sqlx::query("DELETE FROM categories WHERE user_id IN ($1,$2)")
        .bind(owner_a)
        .bind(owner_b)
        .execute(&pool)
        .await
        .expect("remove fixture categories");
    sqlx::query("DELETE FROM app_users WHERE id IN ($1,$2)")
        .bind(owner_a)
        .bind(owner_b)
        .execute(&pool)
        .await
        .expect("remove fixture users");
    pool.close().await;
}
