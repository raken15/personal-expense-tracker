use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use chrono::{Days, NaiveDate, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::{account::Account, api::AppState};

#[derive(Deserialize)]
pub struct SummaryQuery {
    from: NaiveDate,
    to: NaiveDate,
}

#[derive(Debug, Serialize, FromRow)]
pub struct CurrencyTotal {
    currency: String,
    income: String,
    expenses: String,
    net: String,
}

pub async fn get(
    State(state): State<AppState>,
    axum::Extension(account): axum::Extension<Account>,
    Query(query): Query<SummaryQuery>,
) -> Result<Json<Vec<CurrencyTotal>>, StatusCode> {
    let days = (query.to - query.from).num_days();
    if !(0..366).contains(&days) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let start = Utc.from_utc_datetime(
        &query
            .from
            .and_hms_opt(0, 0, 0)
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?,
    );
    let end_date = query
        .to
        .checked_add_days(Days::new(1))
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let end = Utc.from_utc_datetime(
        &end_date
            .and_hms_opt(0, 0, 0)
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?,
    );
    let totals = sqlx::query_as::<_, CurrencyTotal>(
        "SELECT currency, coalesce(sum(amount) FILTER (WHERE kind='income'),0)::text AS income, coalesce(sum(amount) FILTER (WHERE kind='expense'),0)::text AS expenses, (coalesce(sum(amount) FILTER (WHERE kind='income'),0)-coalesce(sum(amount) FILTER (WHERE kind='expense'),0))::text AS net FROM transactions WHERE user_id=$1 AND deleted_at IS NULL AND occurred_at >= $2 AND occurred_at < $3 GROUP BY currency ORDER BY currency",
    )
    .bind(account.id)
    .bind(start)
    .bind(end)
    .fetch_all(state.pool())
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(Json(totals))
}
