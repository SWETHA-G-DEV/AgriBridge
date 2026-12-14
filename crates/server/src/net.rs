//! Net price: modal price minus market fee (fee_bps, 100 bps = 1%).
//! Transport cost is not in the database, so it is not included.

use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::auth::{ApiError, api_error};
use crate::{AppState, paise_to_rupees};

#[derive(Debug, Deserialize)]
pub struct NetParams {
    pub commodity: String,
}

/// Fee in paise for a price, rounded to the nearest paisa.
pub fn fee_paise(modal_paise: i64, fee_bps: i32) -> i64 {
    (modal_paise * fee_bps as i64 + 5_000) / 10_000
}

type NetRow = (String, String, String, String, i64, i32);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fee_cases() {
        assert_eq!(fee_paise(3000, 0), 0);
        assert_eq!(fee_paise(3000, 100), 30);
        assert_eq!(fee_paise(2750, 250), 69);
    }
}

pub async fn net_prices(
    State(state): State<AppState>,
    Query(params): Query<NetParams>,
) -> Result<Json<Value>, ApiError> {
    let commodity = params.commodity.trim();
    if commodity.is_empty() {
        return Err(api_error(StatusCode::BAD_REQUEST, "commodity is required"));
    }

    let rows = sqlx::query_as::<_, NetRow>(
        "SELECT DISTINCT ON (m.id)

            m.name_en,
            m.name_ta,
            c.name_en,
            p.price_date::text,
            p.modal_paise,
            m.fee_bps
         FROM price_observations p
         JOIN commodities c ON c.id = p.commodity_id
         JOIN markets m ON m.id = p.market_id
         WHERE p.status = 'approved'
           AND lower(c.name_en) = lower($1::text)
         ORDER BY m.id, p.price_date DESC",
    )
    .bind(commodity)
    .fetch_all(&state.pool)
    .await
    .map_err(|error| {
        eprintln!("Net price query failed: {error}");
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not fetch net prices",
        )
    })?;

    let mut items: Vec<(i64, Value)> = rows
        .into_iter()
        .map(
            |(market_en, market_ta, commodity_en, date, modal, fee_bps)| {
                let fee = fee_paise(modal, fee_bps);
                let net = modal - fee;
                (
                    net,
                    json!({

                        "market_name_en": market_en,
                        "market_name_ta": market_ta,
                        "commodity_name_en": commodity_en,
                        "price_date": date,
                        "modal_price": paise_to_rupees(modal),
                        "fee_bps": fee_bps,
                        "fee": paise_to_rupees(fee),
                        "net_price": paise_to_rupees(net)
                    }),
                )
            },
        )
        .collect();

    items.sort_by(|a, b| b.0.cmp(&a.0));
    let markets: Vec<Value> = items.into_iter().map(|(_, v)| v).collect();
    let count = markets.len();

    let best = markets.first().cloned();

    Ok(Json(json!({
        "success": true,
        "count": count,
        "unit": "kg",
        "best_market": best,
        "markets": markets
    })))
}
