use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{account::Account, api::AppState, domain::money::Money};

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Transaction {
    pub id: Uuid,
    pub kind: String,
    pub amount: String,
    pub currency: String,
    pub occurred_at: DateTime<Utc>,
    pub category_id: Option<Uuid>,
    pub category_name: Option<String>,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct TransactionInput {
    kind: String,
    amount: String,
    currency: String,
    occurred_at: DateTime<Utc>,
    #[serde(default)]
    category_id: Option<Uuid>,
    #[serde(default)]
    description: Option<String>,
}

#[derive(Deserialize)]
pub struct ListQuery {
    limit: Option<i64>,
    cursor: Option<String>,
}

#[derive(Serialize)]
pub struct TransactionPage {
    items: Vec<Transaction>,
    next_cursor: Option<String>,
    total_count: i64,
}

fn validate(input: TransactionInput) -> Result<(TransactionInput, Decimal), StatusCode> {
    if input.kind != "income" && input.kind != "expense" {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    if input
        .description
        .as_ref()
        .is_some_and(|value| value.chars().count() > 500)
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let money = Money::parse(&input.amount, &input.currency)
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    Ok((input, money.amount()))
}

async fn category_snapshot(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    category_id: Option<Uuid>,
    owner_id: Uuid,
) -> Result<Option<String>, StatusCode> {
    let Some(category_id) = category_id else {
        return Ok(None);
    };
    sqlx::query_scalar::<_, String>(
        "SELECT name FROM categories WHERE id=$1 AND user_id=$2 AND deleted_at IS NULL FOR SHARE",
    )
    .bind(category_id)
    .bind(owner_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map(Some)
    .ok_or(StatusCode::UNPROCESSABLE_ENTITY)
}

pub async fn create(
    State(state): State<AppState>,
    axum::Extension(account): axum::Extension<Account>,
    Json(input): Json<TransactionInput>,
) -> Result<(StatusCode, Json<Transaction>), StatusCode> {
    let (input, amount) = validate(input)?;
    let id = Uuid::new_v4();
    let mut tx = state
        .pool()
        .begin()
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let snapshot = category_snapshot(&mut tx, input.category_id, account.id).await?;
    let transaction = sqlx::query_as::<_, Transaction>(
        "INSERT INTO transactions (id,user_id,category_id,category_name_snapshot,kind,amount,currency,occurred_at,description) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING id,kind,amount::text AS amount,currency,occurred_at,category_id,category_name_snapshot AS category_name,description,created_at,updated_at",
    )
    .bind(id)
    .bind(account.id)
    .bind(input.category_id)
    .bind(snapshot)
    .bind(input.kind)
    .bind(amount)
    .bind(input.currency)
    .bind(input.occurred_at)
    .bind(input.description)
    .fetch_one(&mut *tx)
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    tx.commit()
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    Ok((StatusCode::CREATED, Json(transaction)))
}

pub async fn list(
    State(state): State<AppState>,
    axum::Extension(account): axum::Extension<Account>,
    Query(query): Query<ListQuery>,
) -> Result<Json<TransactionPage>, StatusCode> {
    let limit = query.limit.unwrap_or(50);
    if !(1..=100).contains(&limit) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let cursor = query.cursor.map(parse_cursor).transpose()?;
    let total_count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM transactions WHERE user_id=$1 AND deleted_at IS NULL",
    )
    .bind(account.id)
    .fetch_one(state.pool())
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let rows = sqlx::query_as::<_, Transaction>(
        "SELECT id,kind,amount::text AS amount,currency,occurred_at,category_id,category_name_snapshot AS category_name,description,created_at,updated_at FROM transactions WHERE user_id=$1 AND deleted_at IS NULL AND ($2::timestamptz IS NULL OR (occurred_at,id)<($2,$3)) ORDER BY occurred_at DESC,id DESC LIMIT $4",
    )
    .bind(account.id)
    .bind(cursor.map(|value| value.0))
    .bind(cursor.map(|value| value.1))
    .bind(limit + 1)
    .fetch_all(state.pool())
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let mut items = rows;
    let next_cursor = if items.len() > limit as usize {
        items.pop();
        items.last().map(make_cursor)
    } else {
        None
    };
    Ok(Json(TransactionPage {
        items,
        next_cursor,
        total_count,
    }))
}

pub async fn get(
    State(state): State<AppState>,
    axum::Extension(account): axum::Extension<Account>,
    Path(id): Path<Uuid>,
) -> Result<Json<Transaction>, StatusCode> {
    let transaction = sqlx::query_as::<_, Transaction>(
        "SELECT id,kind,amount::text AS amount,currency,occurred_at,category_id,category_name_snapshot AS category_name,description,created_at,updated_at FROM transactions WHERE id=$1 AND user_id=$2 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(account.id)
    .fetch_optional(state.pool())
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(transaction))
}

pub async fn update(
    State(state): State<AppState>,
    axum::Extension(account): axum::Extension<Account>,
    Path(id): Path<Uuid>,
    Json(input): Json<TransactionInput>,
) -> Result<Json<Transaction>, StatusCode> {
    let (input, amount) = validate(input)?;
    let mut tx = state
        .pool()
        .begin()
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    // Lock the owned active transaction so a failed lookup is indistinguishable from a foreign ID.
    let exists = sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM transactions WHERE id=$1 AND user_id=$2 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .bind(account.id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    if exists.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }
    let snapshot = category_snapshot(&mut tx, input.category_id, account.id).await?;
    let transaction = sqlx::query_as::<_, Transaction>(
        "UPDATE transactions SET category_id=$1,category_name_snapshot=$2,kind=$3,amount=$4,currency=$5,occurred_at=$6,description=$7 WHERE id=$8 AND user_id=$9 AND deleted_at IS NULL RETURNING id,kind,amount::text AS amount,currency,occurred_at,category_id,category_name_snapshot AS category_name,description,created_at,updated_at",
    )
    .bind(input.category_id)
    .bind(snapshot)
    .bind(input.kind)
    .bind(amount)
    .bind(input.currency)
    .bind(input.occurred_at)
    .bind(input.description)
    .bind(id)
    .bind(account.id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    tx.commit()
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(Json(transaction))
}

pub async fn delete(
    State(state): State<AppState>,
    axum::Extension(account): axum::Extension<Account>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let result = sqlx::query(
        "UPDATE transactions SET deleted_at=now() WHERE id=$1 AND user_id=$2 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(account.id)
    .execute(state.pool())
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }
    Ok(StatusCode::NO_CONTENT)
}

fn make_cursor(transaction: &Transaction) -> String {
    URL_SAFE_NO_PAD.encode(format!(
        "{}|{}",
        transaction.occurred_at.to_rfc3339(),
        transaction.id
    ))
}

fn parse_cursor(value: String) -> Result<(DateTime<Utc>, Uuid), StatusCode> {
    let decoded = URL_SAFE_NO_PAD
        .decode(value)
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    let decoded = String::from_utf8(decoded).map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    let (timestamp, id) = decoded
        .split_once('|')
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let timestamp = DateTime::parse_from_rfc3339(timestamp)
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?
        .with_timezone(&Utc);
    let id = Uuid::parse_str(id).map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    Ok((timestamp, id))
}
