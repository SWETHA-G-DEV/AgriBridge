//! Buyer demands: POST /api/demands and GET /api/demands.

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
pub struct CreateDemand {
    /// English commodity name, for example "Tomato"
    pub commodity: String,
    pub qty_min_kg: i32,
    pub qty_max_kg: i32,
    /// Format: YYYY-MM-DD
    pub needed_by: String,
    /// Optional offer price in rupees per kg
    pub offer_price: Option<f64>,
    pub needed_from: Option<String>,
    pub radius_km: Option<i32>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct DemandFilters {
    pub commodity: Option<String>,
}

pub async fn create_demand(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateDemand>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let user = current_user(&state.pool, &headers).await?;
    require_role(&user, "buyer")?;

    let commodity = body.commodity.trim();
    let needed_by = body.needed_by.trim();

    if commodity.is_empty() || needed_by.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "commodity and needed_by are required",
        ));
    }

    if body.qty_min_kg < 1 || body.qty_max_kg > 1_000_000 || body.qty_min_kg > body.qty_max_kg {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "quantity must satisfy 1 <= qty_min_kg <= qty_max_kg <= 1000000",
        ));
    }

    let needed_from = body
        .needed_from
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty());
    if needed_from.is_some_and(|from| from > needed_by) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "From date must not be after To date",
        ));
    }
    let lat = body.lat.filter(|v| v.abs() <= 90.0);
    let lon = body.lon.filter(|v| v.abs() <= 180.0);
    if body
        .radius_km
        .is_some_and(|r| !(1..=500).contains(&r) || lat.is_none() || lon.is_none())
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Radius needs your location and must be 1 to 500 km",
        ));
    }

    let offer_paise: Option<i64> = match body.offer_price {
        None => None,
        Some(price) if price.is_finite() && price > 0.0 && price <= 1_000_000.0 => {
            Some((price * 100.0).round() as i64)
        }
        Some(_) => {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "offer_price must be a positive number (rupees per kg)",
            ));
        }
    };

    let result = sqlx::query_scalar::<_, String>(
        "INSERT INTO demands
            (buyer_id, commodity_id, qty_min_kg, qty_max_kg, needed_by, offer_paise, needed_from, radius_km, lat, lon)
         SELECT $1::uuid, c.id, $3::int4, $4::int4, $5::date, $6::int8, $7::date, $8::int4, round($9::float8::numeric, 3), round($10::float8::numeric, 3)
         FROM commodities c
         WHERE lower(c.name_en) = lower($2::text)
         RETURNING id::text",
    )
    .bind(&user.id)
    .bind(commodity)
    .bind(body.qty_min_kg)
    .bind(body.qty_max_kg)
    .bind(needed_by)
    .bind(offer_paise)
    .bind(needed_from)
    .bind(body.radius_km)
    .bind(lat)
    .bind(lon)
    .fetch_optional(&state.pool)
    .await;

    match result {
        Ok(Some(id)) => Ok((
            StatusCode::CREATED,
            Json(json!({
                "success": true,
                "id": id,
                "status": "open",
                "message": "Demand created"
            })),
        )),
        Ok(None) => Err(api_error(StatusCode::BAD_REQUEST, "Unknown commodity")),

        Err(error) => {
            eprintln!("Demand insert failed: {error}");
            let bad_input = matches!(
                &error,
                sqlx::Error::Database(db)
                    if db.code().is_some_and(|c| c.starts_with("22") || c.starts_with("23"))
            );
            if bad_input {
                Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "Invalid data (check needed_by format YYYY-MM-DD)",
                ))
            } else {
                Err(api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Could not create demand",
                ))
            }
        }
    }
}

type DemandRow = (
    String,
    String,
    String,
    i32,
    i32,
    String,
    Option<i64>,
    String,
    String,
);

pub async fn list_demands(
    State(state): State<AppState>,

    headers: HeaderMap,
    Query(filters): Query<DemandFilters>,
) -> Result<Json<Value>, ApiError> {
    current_user(&state.pool, &headers).await?;

    let commodity = filters
        .commodity
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty());

    let rows = sqlx::query_as::<_, DemandRow>(
        "SELECT
            d.id::text,
            c.name_en,
            c.name_ta,

            d.qty_min_kg,
            d.qty_max_kg,
            d.needed_by::text,
            d.offer_paise,
            d.status,
            u.name
         FROM demands d
         JOIN commodities c ON c.id = d.commodity_id
         JOIN users u ON u.id = d.buyer_id
         WHERE d.status = 'open'
           AND ($1::text IS NULL OR lower(c.name_en) = lower($1::text))
         ORDER BY d.created_at DESC",
    )
    .bind(commodity)
    .fetch_all(&state.pool)
    .await
    .map_err(|error| {
        eprintln!("Demand query failed: {error}");
        api_error(StatusCode::INTERNAL_SERVER_ERROR, "Could not fetch demands")
    })?;

    let demands: Vec<Value> = rows
        .into_iter()
        .map(
            |(id, name_en, name_ta, qty_min, qty_max, needed_by, offer, status, buyer)| {
                json!({
                    "id": id,
                    "commodity_name_en": name_en,
                    "commodity_name_ta": name_ta,
                    "qty_min_kg": qty_min,
                    "qty_max_kg": qty_max,
                    "needed_by": needed_by,

                    "offer_price": offer.map(paise_to_rupees),
                    "status": status,
                    "buyer_name": buyer
                })
            },
        )
        .collect();

    let count = demands.len();

    Ok(Json(json!({
        "success": true,
        "count": count,
        "unit": "kg",
        "demands": demands
    })))
}
