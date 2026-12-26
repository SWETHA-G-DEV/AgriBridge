//! Matching: /api/matches/listing?listing_id=... and /api/matches/demand?demand_id=...

use axum::{
    Json,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::auth::{ApiError, api_error, current_user, require_role};
use crate::score::score;
use crate::{AppState, paise_to_rupees};

#[derive(Debug, Deserialize)]
pub struct ListingParam {
    pub listing_id: String,
}

#[derive(Debug, Deserialize)]
pub struct DemandParam {
    pub demand_id: String,
}

fn db_error(error: sqlx::Error) -> ApiError {
    eprintln!("Match query failed: {error}");
    let bad_input = matches!(
        &error,
        sqlx::Error::Database(db) if db.code().is_some_and(|c| c.starts_with("22"))
    );
    if bad_input {
        api_error(StatusCode::BAD_REQUEST, "Invalid id")
    } else {
        api_error(StatusCode::INTERNAL_SERVER_ERROR, "Could not fetch matches")
    }
}

type DemandMatchRow = (
    String,
    String,
    i32,
    i32,
    Option<i64>,
    String,
    i32,
    i32,
    Option<i64>,
);

/// Farmer: which buyer demands fit my listing?
pub async fn matches_for_listing(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(param): Query<ListingParam>,
) -> Result<Json<Value>, ApiError> {
    let user = current_user(&state.pool, &headers).await?;
    require_role(&user, "farmer")?;

    let rows = sqlx::query_as::<_, DemandMatchRow>(
        "SELECT
            d.id::text,
            u.name,
            d.qty_min_kg,
            d.qty_max_kg,
            d.offer_paise,
            d.needed_by::text,
            (d.needed_by - l.harvest_date)::int4,
            l.quantity_kg,
            l.asking_paise
         FROM listings l
         JOIN demands d ON d.commodity_id = l.commodity_id AND d.status = 'open'
         JOIN users u ON u.id = d.buyer_id
         WHERE l.id = $1::uuid
           AND l.farmer_id = $2::uuid
           AND l.status = 'open'
           AND l.quantity_kg >= d.qty_min_kg
           AND d.needed_by >= l.harvest_date
           AND (d.needed_from IS NULL OR l.harvest_date >= d.needed_from)
           AND (d.radius_km IS NULL OR l.lat IS NULL OR 6371 * acos(least(1,
                sin(radians(d.lat)) * sin(radians(l.lat))
                + cos(radians(d.lat)) * cos(radians(l.lat)) * cos(radians(l.lon - d.lon)))) <= d.radius_km)",
    )
    .bind(param.listing_id.trim())
    .bind(&user.id)
    .fetch_all(&state.pool)
    .await
    .map_err(db_error)?;

    let mut scored: Vec<(u32, Value)> = rows
        .into_iter()
        .map(
            |(id, buyer, qty_min, qty_max, offer, needed_by, slack, quantity, asking)| {
                let s = score(quantity, qty_min, qty_max, asking, offer, slack);
                (
                    s.total(),
                    json!({
                        "demand_id": id,
                        "buyer_name": buyer,
                        "qty_min_kg": qty_min,
                        "qty_max_kg": qty_max,
                        "offer_price": offer.map(paise_to_rupees),
                        "needed_by": needed_by,
                        "score": s.total(),
                        "score_breakdown": {
                            "price": s.price,
                            "quantity": s.quantity,
                            "timing": s.timing
                        }
                    }),
                )
            },
        )
        .collect();

    scored.sort_by(|a, b| b.0.cmp(&a.0));
    let matches: Vec<Value> = scored.into_iter().map(|(_, v)| v).collect();
    let count = matches.len();

    Ok(Json(json!({
        "success": true,
        "count": count,
        "matches": matches
    })))
}

type ListingMatchRow = (
    String,
    String,
    String,
    i32,
    Option<i64>,
    String,
    i32,
    i32,
    i32,
    Option<i64>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<String>,
    Option<String>,
);

/// Buyer: which farmer listings fit my demand?
pub async fn matches_for_demand(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(param): Query<DemandParam>,
) -> Result<Json<Value>, ApiError> {
    let user = current_user(&state.pool, &headers).await?;
    require_role(&user, "buyer")?;

    let rows = sqlx::query_as::<_, ListingMatchRow>(
        "SELECT
            l.id::text,
            u.name,
            l.village,
            l.quantity_kg,
            l.asking_paise,
            l.harvest_date::text,
            (d.needed_by - l.harvest_date)::int4,
            d.qty_min_kg,
            d.qty_max_kg,
            d.offer_paise,
            l.transport_mode,
            l.vehicle_type,
            l.transport_paise,
            l.variety,
            l.grade
         FROM demands d
         JOIN listings l ON l.commodity_id = d.commodity_id AND l.status = 'open'
         JOIN users u ON u.id = l.farmer_id
         WHERE d.id = $1::uuid
           AND d.buyer_id = $2::uuid
           AND d.status = 'open'
           AND l.quantity_kg >= d.qty_min_kg
           AND d.needed_by >= l.harvest_date
           AND (d.needed_from IS NULL OR l.harvest_date >= d.needed_from)
           AND (d.radius_km IS NULL OR l.lat IS NULL OR 6371 * acos(least(1,
                sin(radians(d.lat)) * sin(radians(l.lat))
                + cos(radians(d.lat)) * cos(radians(l.lat)) * cos(radians(l.lon - d.lon)))) <= d.radius_km)",
    )
    .bind(param.demand_id.trim())
    .bind(&user.id)
    .fetch_all(&state.pool)
    .await
    .map_err(db_error)?;

    let mut scored: Vec<(u32, Value)> = rows
        .into_iter()
        .map(
            |(
                id,
                farmer,
                village,
                quantity,
                asking,
                harvest,
                slack,
                qty_min,
                qty_max,
                offer,
                mode,
                vehicle,
                cost,
                variety,
                grade,
            )| {
                let s = score(quantity, qty_min, qty_max, asking, offer, slack);
                (
                    s.total(),
                    json!({
                        "listing_id": id,
                        "farmer_name": farmer,
                        "variety": variety,
                        "grade": grade,
                        "village": village,
                        "quantity_kg": quantity,
                        "asking_price": asking.map(paise_to_rupees),
                        "harvest_date": harvest,
                        "transport_mode": mode,
                        "vehicle_type": vehicle,
                        "transport_cost": cost.map(paise_to_rupees),
                        "score": s.total(),
                        "score_breakdown": {
                            "price": s.price,
                            "quantity": s.quantity,
                            "timing": s.timing
                        }
                    }),
                )
            },
        )
        .collect();

    scored.sort_by(|a, b| b.0.cmp(&a.0));
    let matches: Vec<Value> = scored.into_iter().map(|(_, v)| v).collect();
    let count = matches.len();

    Ok(Json(json!({
        "success": true,
        "count": count,
        "matches": matches
    })))
}
