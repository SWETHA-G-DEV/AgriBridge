//! Farmer listings: POST /api/listings and GET /api/listings.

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
pub struct CreateListing {
    /// English commodity name, for example "Tomato"
    pub commodity: String,
    pub quantity_kg: i32,
    pub village: String,
    /// Format: YYYY-MM-DD
    pub harvest_date: String,
    /// Optional asking price in rupees per kg
    pub asking_price: Option<f64>,
    pub transport_mode: Option<String>,
    pub vehicle_type: Option<String>,
    pub transport_cost: Option<f64>,
    pub variety: Option<String>,
    pub grade: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct ListingFilters {
    pub commodity: Option<String>,
}

pub async fn create_listing(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateListing>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let user = current_user(&state.pool, &headers).await?;
    require_role(&user, "farmer")?;

    let commodity = body.commodity.trim();
    let village = body.village.trim();
    let harvest_date = body.harvest_date.trim();

    if commodity.is_empty() || village.is_empty() || harvest_date.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "commodity, village and harvest_date are required",
        ));
    }
    if body.quantity_kg < 1 || body.quantity_kg > 1_000_000 {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "quantity_kg must be between 1 and 1000000",
        ));
    }

    let variety = body
        .variety
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty());
    let grade = body
        .grade
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty());
    if variety.is_some_and(|v| v.chars().count() > 60)
        || grade.is_some_and(|g| !["A", "B", "C"].contains(&g))
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "variety max 60 letters; grade must be A, B or C",
        ));
    }

    let asking_paise: Option<i64> = match body.asking_price {
        None => None,
        Some(price) if price.is_finite() && price > 0.0 && price <= 1_000_000.0 => {
            Some((price * 100.0).round() as i64)
        }
        Some(_) => {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "asking_price must be a positive number (rupees per kg)",
            ));
        }
    };

    let result = sqlx::query_scalar::<_, String>(
        "INSERT INTO listings
            (farmer_id, commodity_id, quantity_kg, village, harvest_date, asking_paise, transport_mode, vehicle_type, transport_paise, variety, grade, lat, lon)
         SELECT $1::uuid, c.id, $3::int4, $4::text, $5::date, $6::int8, $7::text, $8::text, $9::int8, $10::text, $11::text, round($12::float8::numeric, 3), round($13::float8::numeric, 3)
         FROM commodities c
         WHERE lower(c.name_en) = lower($2::text)
         RETURNING id::text",
    )
    .bind(&user.id)
    .bind(commodity)
    .bind(body.quantity_kg)
    .bind(village)
    .bind(harvest_date)
    .bind(asking_paise)
    .bind(body.transport_mode.as_deref())
    .bind(body.vehicle_type.as_deref())
    .bind(body.transport_cost.map(|c| (c * 100.0).round() as i64))
    .bind(variety)
    .bind(grade)
    .bind(body.lat.filter(|v| v.abs() <= 90.0))
    .bind(body.lon.filter(|v| v.abs() <= 180.0))
    .fetch_optional(&state.pool)
    .await;

    match result {
        Ok(Some(id)) => Ok((
            StatusCode::CREATED,
            Json(json!({
                "success": true,
                "id": id,
                "status": "open",
                "message": "Listing created"
            })),
        )),

        Ok(None) => Err(api_error(StatusCode::BAD_REQUEST, "Unknown commodity")),
        Err(error) => {
            eprintln!("Listing insert failed: {error}");
            // Class 22 = bad data (for example a wrong date), class 23 = constraint.
            let bad_input = matches!(
                &error,
                sqlx::Error::Database(db)
                    if db.code().is_some_and(|c| c.starts_with("22") || c.starts_with("23"))
            );
            if bad_input {
                Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "Invalid data (check harvest_date format YYYY-MM-DD)",
                ))
            } else {
                Err(api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Could not create listing",
                ))
            }
        }
    }
}

type ListingRow = (
    String,
    String,
    String,
    i32,
    String,
    String,
    Option<i64>,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<String>,
    Option<String>,
);

pub async fn list_listings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(filters): Query<ListingFilters>,
) -> Result<Json<Value>, ApiError> {
    current_user(&state.pool, &headers).await?;

    let commodity = filters
        .commodity
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty());

    let rows = sqlx::query_as::<_, ListingRow>(
        "SELECT
            l.id::text,
            c.name_en,
            c.name_ta,
            l.quantity_kg,
            l.village,
            l.harvest_date::text,
            l.asking_paise,
            l.status,
            u.name,
            l.transport_mode,
            l.vehicle_type,
            l.transport_paise,
            l.variety,
            l.grade
         FROM listings l
         JOIN commodities c ON c.id = l.commodity_id
         JOIN users u ON u.id = l.farmer_id
         WHERE l.status = 'open'

           AND ($1::text IS NULL OR lower(c.name_en) = lower($1::text))
         ORDER BY l.created_at DESC",
    )
    .bind(commodity)
    .fetch_all(&state.pool)
    .await
    .map_err(|error| {
        eprintln!("Listing query failed: {error}");
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not fetch listings",
        )
    })?;

    let listings: Vec<Value> = rows
        .into_iter()
        .map(
            |(
                id,
                name_en,
                name_ta,
                quantity_kg,
                village,
                harvest_date,
                asking,
                status,
                farmer,
                mode,
                vehicle,
                transport,
                variety,
                grade,
            )| {
                json!({
                    "id": id,
                    "commodity_name_en": name_en,
                    "commodity_name_ta": name_ta,
                    "quantity_kg": quantity_kg,
                    "village": village,
                    "harvest_date": harvest_date,
                    "asking_price": asking.map(paise_to_rupees),
                    "status": status,
                    "farmer_name": farmer,
                    "variety": variety,
                    "grade": grade,
                    "transport_mode": mode,
                    "vehicle_type": vehicle,
                    "transport_cost": transport.map(paise_to_rupees)
                })
            },
        )
        .collect();

    let count = listings.len();

    Ok(Json(json!({
        "success": true,
        "count": count,
        "unit": "kg",
        "listings": listings
    })))
}
