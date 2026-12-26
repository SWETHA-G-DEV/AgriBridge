//! Admin: review pending price observations.

use axum::{
    Json,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::auth::{ApiError, api_error, current_user, require_role};
use crate::{AppState, paise_to_rupees};

#[derive(Debug, Deserialize)]
pub struct StatusParam {
    pub price_id: String,
    pub status: String,
}

fn db_error(error: sqlx::Error) -> ApiError {
    eprintln!("Admin query failed: {error}");
    let bad_input = matches!(
        &error,
        sqlx::Error::Database(db) if db.code().is_some_and(|c| c.starts_with("22"))
    );
    if bad_input {
        api_error(StatusCode::BAD_REQUEST, "Invalid id")
    } else {
        api_error(StatusCode::INTERNAL_SERVER_ERROR, "Admin request failed")
    }
}

type PendingRow = (
    String,
    String,
    String,
    String,
    String,
    i64,
    i64,
    i64,
    String,
);

pub async fn pending_prices(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let user = current_user(&state.pool, &headers).await?;
    require_role(&user, "admin")?;

    let rows = sqlx::query_as::<_, PendingRow>(
        "SELECT
            p.id::text,
            c.name_en,
            m.name_en,
            p.price_date::text,
            p.grade,
            p.min_paise,
            p.modal_paise,
            p.max_paise,
            p.source
         FROM price_observations p

         JOIN commodities c ON c.id = p.commodity_id
         JOIN markets m ON m.id = p.market_id
         WHERE p.status = 'pending'
         ORDER BY p.created_at DESC",
    )
    .fetch_all(&state.pool)
    .await
    .map_err(db_error)?;

    let prices: Vec<Value> = rows
        .into_iter()
        .map(
            |(id, commodity, market, date, grade, min, modal, max, source)| {
                json!({
                    "id": id,
                    "commodity_name_en": commodity,
                    "market_name_en": market,

                    "price_date": date,
                    "grade": grade,
                    "min_price": paise_to_rupees(min),
                    "modal_price": paise_to_rupees(modal),
                    "max_price": paise_to_rupees(max),
                    "source": source
                })
            },
        )
        .collect();

    let count = prices.len();

    Ok(Json(json!({
        "success": true,
        "count": count,
        "unit": "kg",

        "prices": prices
    })))
}

pub async fn set_price_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(param): Query<StatusParam>,
) -> Result<Json<Value>, ApiError> {
    let user = current_user(&state.pool, &headers).await?;
    require_role(&user, "admin")?;

    let status = param.status.trim();
    if status != "approved" && status != "rejected" {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "status must be approved or rejected",
        ));
    }

    let updated = sqlx::query_scalar::<_, String>(
        "WITH changed AS (
           UPDATE price_observations
           SET status = $2::text
           WHERE id = $1::uuid AND status = 'pending'
           RETURNING id, status, modal_paise)
         INSERT INTO audit_log (admin_id, action, price_id, new_paise)
         SELECT $3::uuid, status, id, modal_paise FROM changed
         RETURNING action",
    )
    .bind(param.price_id.trim())
    .bind(status)
    .bind(&user.id)
    .fetch_optional(&state.pool)
    .await
    .map_err(db_error)?;

    match updated {
        Some(status) => Ok(Json(json!({"success": true, "status": status}))),

        None => Err(api_error(
            StatusCode::NOT_FOUND,
            "No pending price with this id",
        )),
    }
}

#[derive(Debug, Deserialize)]
pub struct CreatePrice {
    pub market: String,
    pub commodity: String,
    pub price: f64,
}

pub async fn create_price(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreatePrice>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let user = current_user(&state.pool, &headers).await?;
    require_role(&user, "admin")?;

    let market = body.market.trim();
    let commodity = body.commodity.trim();
    if market.is_empty() || commodity.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "market and commodity are required",
        ));
    }
    if !(body.price.is_finite() && body.price > 0.0 && body.price <= 1_000_000.0) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "price must be a positive number (rupees per kg)",
        ));
    }
    let paise = (body.price * 100.0).round() as i64;

    let updated = sqlx::query_scalar::<_, String>(
        "WITH changed AS (
         UPDATE price_observations p
         SET min_paise = $3::int8, modal_paise = $3::int8, max_paise = $3::int8,
             status = 'approved'
         FROM markets m, commodities c, price_observations old
         WHERE old.id = p.id AND p.market_id = m.id AND p.commodity_id = c.id
           AND (lower(m.name_en) = lower($1::text)
                OR lower(m.name_en) = lower($1::text) || ' market')
           AND lower(c.name_en) = lower($2::text)
           AND p.source = 'ADMIN' AND p.grade = 'FAQ'
           AND p.price_date = CURRENT_DATE
         RETURNING p.id, old.modal_paise AS old_paise)
         INSERT INTO audit_log (admin_id, action, price_id, old_paise, new_paise)
         SELECT $4::uuid, 'updated', id, old_paise, $3::int8 FROM changed
         RETURNING price_id::text",
    )
    .bind(market)
    .bind(commodity)
    .bind(paise)
    .bind(&user.id)
    .fetch_optional(&state.pool)
    .await
    .map_err(db_error)?;

    if let Some(id) = updated {
        return Ok((
            StatusCode::CREATED,
            Json(json!({
                "success": true,
                "id": id,
                "status": "approved",
                "message": "Price updated"
            })),
        ));
    }

    let created = sqlx::query_scalar::<_, String>(
        "WITH changed AS (
         INSERT INTO price_observations
            (market_id, commodity_id, grade, price_date, min_paise, modal_paise, max_paise, source, status)
         SELECT m.id, c.id, 'FAQ', CURRENT_DATE, $3::int8, $3::int8, $3::int8, 'ADMIN', 'approved'
         FROM markets m, commodities c
         WHERE (lower(m.name_en) = lower($1::text)
                OR lower(m.name_en) = lower($1::text) || ' market')
           AND lower(c.name_en) = lower($2::text)
         RETURNING id)
         INSERT INTO audit_log (admin_id, action, price_id, new_paise)
         SELECT $4::uuid, 'created', id, $3::int8 FROM changed
         RETURNING price_id::text",
    )
    .bind(market)
    .bind(commodity)
    .bind(paise)
    .bind(&user.id)
    .fetch_optional(&state.pool)
    .await
    .map_err(db_error)?;

    match created {
        Some(id) => Ok((
            StatusCode::CREATED,
            Json(json!({
                "success": true,
                "id": id,
                "status": "approved",
                "message": "Price saved"
            })),
        )),
        None => Err(api_error(
            StatusCode::BAD_REQUEST,
            "Unknown market or commodity",
        )),
    }
}
