#![forbid(unsafe_code)]

use agribridge_services::price_service;
use axum::{
    Json, Router,
    extract::State,
    http::{Method, StatusCode},
    routing::get,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};

#[derive(Clone)]
struct AppState {
    pool: PgPool,
}

/// Convert paise (integer) to rupees. 100 paise = 1 rupee.
fn paise_to_rupees(paise: i64) -> f64 {
    paise as f64 / 100.0
}

async fn home() -> Json<Value> {
    Json(json!({
        "success": true,
        "application": "AgriBridge",
        "message": "Smart Agriculture Market Linkage Platform",
        "endpoints": {
            "health": "/health",
            "commodities": "/api/commodities",
            "markets": "/api/markets",
            "prices": "/api/prices"
        }
    }))
}

async fn health(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    match sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.pool)
        .await
    {
        Ok(_) => (
            StatusCode::OK,
            Json(json!({
                "success": true,
                "status": "healthy",
                "database": "connected"
            })),
        ),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({
                "success": false,
                "status": "unhealthy",
                "database": "disconnected"
            })),
        ),
    }
}

async fn list_commodities(
    State(state): State<AppState>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let rows = sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>)>(
        "SELECT id::text, name_en, name_ta, agmarknet_code, icon
         FROM commodities ORDER BY name_en",
    )
    .fetch_all(&state.pool)
    .await
    .map_err(|error| {
        eprintln!("Commodity query failed: {error}");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"success": false, "message": "Could not fetch commodities"})),
        )
    })?;

    let commodities: Vec<Value> = rows
        .into_iter()
        .map(|(id, name_en, name_ta, agmarknet_code, icon)| {
            json!({
                "id": id,
                "name_en": name_en,
                "name_ta": name_ta,
                "agmarknet_code": agmarknet_code,
                "icon": icon
            })
        })
        .collect();

    let count = commodities.len();

    Ok(Json(json!({
        "success": true,
        "count": count,
        "commodities": commodities
    })))
}

async fn list_markets(
    State(state): State<AppState>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let rows = sqlx::query_as::<_, (String, String, String, String, String, i32, Option<String>)>(
        "SELECT id::text, name_en, name_ta, state, district, fee_bps, agmarknet_code
         FROM markets ORDER BY name_en",
    )
    .fetch_all(&state.pool)
    .await
    .map_err(|error| {
        eprintln!("Market query failed: {error}");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"success": false, "message": "Could not fetch markets"})),
        )
    })?;

    let markets: Vec<Value> = rows
        .into_iter()
        .map(
            |(id, name_en, name_ta, state, district, fee_bps, agmarknet_code)| {
                json!({
                    "id": id,
                    "name_en": name_en,
                    "name_ta": name_ta,
                    "state": state,
                    "district": district,
                    "fee_bps": fee_bps,
                    "agmarknet_code": agmarknet_code
                })
            },
        )
        .collect();

    let count = markets.len();

    Ok(Json(json!({
        "success": true,
        "count": count,
        "markets": markets
    })))
}

async fn list_prices(
    State(state): State<AppState>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let observations = price_service::get_all_prices(&state.pool)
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
        "prices": prices
    })))
}

fn create_app(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers(Any);

    Router::new()
        .route("/", get(home))
        .route("/health", get(health))
        .route("/api/commodities", get(list_commodities))
        .route("/api/markets", get(list_markets))
        .route("/api/prices", get(list_prices))
        .with_state(state)
        .layer(cors)
}

#[tokio::main]
async fn main() {
    let pool = match agribridge_storage::connect_from_env().await {
        Ok(pool) => {
            println!("PostgreSQL connected successfully!");
            pool
        }
        Err(error) => {
            eprintln!("Database connection failed: {error}");
            return;
        }
    };

    let state = AppState { pool };
    let app = create_app(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind server to port 3000");

    println!("AgriBridge Backend API running!");
    println!("Health: http://127.0.0.1:3000/health");
    println!("Commodities: http://127.0.0.1:3000/api/commodities");
    println!("Markets: http://127.0.0.1:3000/api/markets");
    println!("Prices: http://127.0.0.1:3000/api/prices");

    if let Err(error) = axum::serve(listener, app).await {
        eprintln!("Server error: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paise_convert_to_rupees() {
        assert_eq!(paise_to_rupees(2550), 25.5);
        assert_eq!(paise_to_rupees(100), 1.0);
        assert_eq!(paise_to_rupees(5), 0.05);
    }
}
