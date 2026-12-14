//! GET /api/prices with optional filters.

use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{AppState, paise_to_rupees};

/// Optional query parameters: /api/prices?commodity=Tomato&market=Salem&status=approved
#[derive(Debug, Deserialize)]
pub struct PriceFilters {
    pub commodity: Option<String>,
    pub market: Option<String>,
    pub status: Option<String>,
}

/// Trim a filter value; an empty value means "no filter".
fn clean(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|v| !v.is_empty())
}

pub async fn list_prices(
    State(state): State<AppState>,
    Query(filters): Query<PriceFilters>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let observations = agribridge_storage::price_repository::list_price_observations_filtered(
        &state.pool,
        clean(filters.commodity.as_deref()),
        clean(filters.market.as_deref()),
        clean(filters.status.as_deref()),
    )
    .await
    .map_err(|error| {
        eprintln!("Price query failed: {error}");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"success": false, "message": "Could not fetch prices"})),
        )
    })?;

    let prices: Vec<Value> = observations
        .into_iter()
        .map(|p| {
            json!({
                "market_name_en": p.market_name_en,
                "market_name_ta": p.market_name_ta,
                "commodity_name_en": p.commodity_name_en,
                "commodity_name_ta": p.commodity_name_ta,
                "grade": p.grade,
                "price_date": p.price_date,
                "min_price": paise_to_rupees(p.min_paise),
                "modal_price": paise_to_rupees(p.modal_paise),
                "max_price": paise_to_rupees(p.max_paise),
                "currency": "INR",
                "source": p.source,
                "status": p.status
            })
        })
        .collect();

    let count = prices.len();

    Ok(Json(json!({
        "success": true,
        "count": count,
        "unit": "kg",
        "prices": prices
    })))
}
