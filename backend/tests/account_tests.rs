use uuid::Uuid;

use personal_expense_tracker_api::{
    MIGRATOR,
    account::{VerifiedIdentity, resolve_user},
};

#[path = "support/test_database.rs"]
mod test_database;

async fn remove_test_identity(pool: &sqlx::PgPool, issuer: &str, subject: &str) {
    let user_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT user_id FROM external_identities WHERE issuer=$1 AND subject=$2",
    )
    .bind(issuer)
    .bind(subject)
    .fetch_optional(pool)
    .await
    .expect("find test identity");
    sqlx::query("DELETE FROM external_identities WHERE issuer=$1 AND subject=$2")
        .bind(issuer)
        .bind(subject)
        .execute(pool)
        .await
        .expect("remove test identity");
    if let Some(user_id) = user_id {
        sqlx::query("DELETE FROM app_users WHERE id=$1")
            .bind(user_id)
            .execute(pool)
            .await
            .expect("remove test user");
    }
}

#[tokio::test]
async fn provisions_once_for_concurrent_logins_and_never_links_by_email() {
    let pool = test_database::connect().await;
    MIGRATOR
        .run(&pool)
        .await
        .expect("apply test database migrations");
    let issuer = format!("https://identity-test-{}.", Uuid::new_v4());
    let concurrency_subject = format!("concurrent-{}", Uuid::new_v4());
    let identity = VerifiedIdentity {
        subject: concurrency_subject.clone(),
        email: None,
    };

    let mut tasks = Vec::new();
    for _ in 0..8 {
        let pool = pool.clone();
        let issuer = issuer.clone();
        let identity = identity.clone();
        tasks.push(tokio::spawn(async move {
            resolve_user(&pool, &issuer, &identity)
                .await
                .expect("provision user")
                .expect("active user")
                .id
        }));
    }
    let mut ids = Vec::new();
    for task in tasks {
        ids.push(task.await.expect("join provisioning task"));
    }
    assert!(ids.iter().all(|id| *id == ids[0]));
    let identity_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM external_identities WHERE issuer=$1 AND subject=$2",
    )
    .bind(&issuer)
    .bind(&concurrency_subject)
    .fetch_one(&pool)
    .await
    .expect("count concurrent identity mappings");
    assert_eq!(identity_count, 1);

    let first_subject = format!("email-first-{}", Uuid::new_v4());
    let second_subject = format!("email-second-{}", Uuid::new_v4());
    let email = format!("{}@example.test", Uuid::new_v4());
    let first = VerifiedIdentity {
        subject: first_subject.clone(),
        email: Some(email.to_uppercase()),
    };
    let second = VerifiedIdentity {
        subject: second_subject.clone(),
        email: Some(email.clone()),
    };
    let first_user = resolve_user(&pool, &issuer, &first)
        .await
        .expect("provision first email identity")
        .expect("active first user");
    let second_user = resolve_user(&pool, &issuer, &second)
        .await
        .expect("provision second email identity")
        .expect("active second user");
    assert_ne!(first_user.id, second_user.id);
    assert_eq!(first_user.email.as_deref(), Some(email.as_str()));
    assert_eq!(second_user.email, None);

    let existing = resolve_user(&pool, &issuer, &identity)
        .await
        .expect("resolve existing identity")
        .expect("active existing user");
    assert_eq!(existing.id, ids[0]);

    sqlx::query("UPDATE app_users SET status='disabled' WHERE id=$1")
        .bind(ids[0])
        .execute(&pool)
        .await
        .expect("disable test account");
    assert!(
        resolve_user(&pool, &issuer, &identity)
            .await
            .expect("read disabled account")
            .is_none()
    );

    remove_test_identity(&pool, &issuer, &concurrency_subject).await;
    remove_test_identity(&pool, &issuer, &first_subject).await;
    remove_test_identity(&pool, &issuer, &second_subject).await;
    pool.close().await;
}
