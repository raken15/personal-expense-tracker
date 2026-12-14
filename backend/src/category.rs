use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

use crate::{account::Account, api::AppState};

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Category {
    pub id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct CategoryInput {
    name: String,
}

fn normalize_name(name: String) -> Result<(String, String), StatusCode> {
    let name: String = name.trim().nfc().collect();
    if name.is_empty() || name.chars().count() > 80 {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let normalized: String = name.to_lowercase().nfc().collect();
    Ok((name, normalized))
}

pub async fn list(
    State(state): State<AppState>,
    axum::Extension(account): axum::Extension<Account>,
) -> Result<Json<Vec<Category>>, StatusCode> {
    let categories = sqlx::query_as::<_, Category>(
        "SELECT id, name, created_at, updated_at FROM categories WHERE user_id=$1 AND deleted_at IS NULL ORDER BY name_normalized, id",
    )
    .bind(account.id)
    .fetch_all(state.pool())
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(Json(categories))
}

pub async fn create(
    State(state): State<AppState>,
    axum::Extension(account): axum::Extension<Account>,
    Json(input): Json<CategoryInput>,
) -> Result<(StatusCode, Json<Category>), StatusCode> {
    let (name, normalized) = normalize_name(input.name)?;
    let id = Uuid::new_v4();
    let category = sqlx::query_as::<_, Category>(
        "INSERT INTO categories (id, user_id, name, name_normalized) VALUES ($1,$2,$3,$4) RETURNING id, name, created_at, updated_at",
    )
    .bind(id)
    .bind(account.id)
    .bind(name)
    .bind(normalized)
    .fetch_one(state.pool())
    .await
    .map_err(map_write_error)?;
    Ok((StatusCode::CREATED, Json(category)))
}

pub async fn update(
    State(state): State<AppState>,
    axum::Extension(account): axum::Extension<Account>,
    Path(id): Path<Uuid>,
    Json(input): Json<CategoryInput>,
) -> Result<Json<Category>, StatusCode> {
    let (name, normalized) = normalize_name(input.name)?;
    let category = sqlx::query_as::<_, Category>(
        "UPDATE categories SET name=$1, name_normalized=$2 WHERE id=$3 AND user_id=$4 AND deleted_at IS NULL RETURNING id, name, created_at, updated_at",
    )
    .bind(name)
    .bind(normalized)
    .bind(id)
    .bind(account.id)
    .fetch_optional(state.pool())
    .await
    .map_err(map_write_error)?
    .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(category))
}

pub async fn delete(
    State(state): State<AppState>,
    axum::Extension(account): axum::Extension<Account>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let result = sqlx::query(
        "UPDATE categories SET deleted_at=now() WHERE id=$1 AND user_id=$2 AND deleted_at IS NULL",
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

fn map_write_error(error: sqlx::Error) -> StatusCode {
    if let sqlx::Error::Database(database_error) = &error {
        if database_error.code().as_deref() == Some("23505") {
            return StatusCode::CONFLICT;
        }
    }
    StatusCode::SERVICE_UNAVAILABLE
}
