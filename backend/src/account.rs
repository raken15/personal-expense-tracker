use serde::Serialize;
use sqlx::{PgPool, Row};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct VerifiedIdentity {
    pub subject: String,
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Account {
    pub id: Uuid,
    pub email: Option<String>,
    pub status: &'static str,
}

pub async fn resolve_user(
    pool: &PgPool,
    issuer: &str,
    identity: &VerifiedIdentity,
) -> Result<Option<Account>, sqlx::Error> {
    let existing = sqlx::query("SELECT u.id, u.email_normalized, u.status FROM app_users u JOIN external_identities i ON i.user_id=u.id WHERE i.issuer=$1 AND i.subject=$2")
        .bind(issuer).bind(&identity.subject).fetch_optional(pool).await?;
    let row = if let Some(row) = existing {
        row
    } else {
        let user_id = Uuid::new_v4();
        let identity_id = Uuid::new_v4();
        let email = identity
            .email
            .as_deref()
            .map(|value| value.trim().to_lowercase())
            .filter(|value| !value.is_empty());
        let mut tx = pool.begin().await?;
        let inserted_user = sqlx::query(
            "INSERT INTO app_users (id, email_normalized) VALUES ($1, $2) ON CONFLICT (email_normalized) DO NOTHING RETURNING id",
        )
        .bind(user_id)
        .bind(&email)
        .fetch_optional(&mut *tx)
        .await?;
        if inserted_user.is_none() {
            sqlx::query("INSERT INTO app_users (id) VALUES ($1)")
                .bind(user_id)
                .execute(&mut *tx)
                .await?;
        }
        let created = sqlx::query("INSERT INTO external_identities (id,user_id,issuer,subject) VALUES ($1,$2,$3,$4) ON CONFLICT (issuer,subject) DO NOTHING RETURNING user_id")
            .bind(identity_id).bind(user_id).bind(issuer).bind(&identity.subject).fetch_optional(&mut *tx).await?;
        if created.is_some() {
            tx.commit().await?;
        } else {
            tx.rollback().await?;
            return Box::pin(resolve_user(pool, issuer, identity)).await;
        }
        sqlx::query("SELECT id, email_normalized, status FROM app_users WHERE id=$1")
            .bind(user_id)
            .fetch_one(pool)
            .await?
    };
    let active: bool = row.try_get::<String, _>("status")? == "active";
    if !active {
        return Ok(None);
    }
    Ok(Some(Account {
        id: row.try_get("id")?,
        email: row.try_get("email_normalized")?,
        status: "active",
    }))
}
