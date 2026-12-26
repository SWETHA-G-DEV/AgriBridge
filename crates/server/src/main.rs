#![forbid(unsafe_code)]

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
use tower_http::services::ServeDir;

mod admin;
mod auth;
mod auth_routes;
mod demands;
mod feedback;
mod interests;
mod listings;
mod matching;
mod net;
mod prices;
mod score;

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
        .route(
            "/api/auth/register",
            axum::routing::post(auth_routes::register),
        )
        .route("/api/auth/login", axum::routing::post(auth_routes::login))
        .route("/api/auth/logout", axum::routing::post(auth_routes::logout))
        .route("/api", get(home))
        .route("/health", get(health))
        .route("/api/commodities", get(list_commodities))
        .route("/api/markets", get(list_markets))
        .route("/api/prices", get(prices::list_prices))
        .route("/api/prices/net", get(net::net_prices))
        .route("/api/matches/listing", get(matching::matches_for_listing))
        .route("/api/matches/demand", get(matching::matches_for_demand))
        .route(
            "/api/interests",
            get(interests::list_interests).post(interests::create_interest),
        )
        .route(
            "/api/interests/accept",
            axum::routing::post(interests::accept_interest),
        )
        .route(
            "/api/interests/decline",
            axum::routing::post(interests::decline_interest),
        )
        .route("/api/interests/contact", get(interests::contact))
        .route("/api/feedback", get(feedback::list).post(feedback::create))
        .route("/api/admin/prices/pending", get(admin::pending_prices))
        .route(
            "/api/admin/prices",
            axum::routing::post(admin::create_price),
        )
        .route(
            "/api/admin/prices/status",
            axum::routing::post(admin::set_price_status),
        )
        .route(
            "/api/listings",
            get(listings::list_listings).post(listings::create_listing),
        )
        .route(
            "/api/demands",
            get(demands::list_demands).post(demands::create_demand),
        )
        .with_state(state)
        .fallback_service(ServeDir::new(
            std::env::var("FRONTEND_DIR").unwrap_or_else(|_| "web".to_string()),
        ))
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
    // Run database migrations before starting the server
    if let Err(error) = agribridge_storage::run_migrations(&pool).await {
        eprintln!("Database migrations failed: {error}");
        return;
    }

    println!("Database migrations completed successfully!");
    // Admin audit log table: illa-na pudhusaa undaakkum
    if let Err(error) = sqlx::query(
        "CREATE TABLE IF NOT EXISTS audit_log (
            id BIGSERIAL PRIMARY KEY,
            admin_id UUID NOT NULL,
            action TEXT NOT NULL,
            price_id UUID NOT NULL,
            old_paise BIGINT,
            new_paise BIGINT NOT NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )",
    )
    .execute(&pool)
    .await
    {
        eprintln!("Audit log setup failed: {error}");
        return;
    }

    // FR-02: listing variety, grade
    if let Err(error) = sqlx::query(
        "ALTER TABLE listings ADD COLUMN IF NOT EXISTS variety text, ADD COLUMN IF NOT EXISTS grade text",
    )
    .execute(&pool)
    .await
    {
        eprintln!("Listing columns setup failed: {error}");
        return;
    }

    // FR-06: date window, pickup radius
    for sql in [
        "ALTER TABLE listings ADD COLUMN IF NOT EXISTS lat float8, ADD COLUMN IF NOT EXISTS lon float8",
        "ALTER TABLE demands ADD COLUMN IF NOT EXISTS lat float8, ADD COLUMN IF NOT EXISTS lon float8,
         ADD COLUMN IF NOT EXISTS needed_from date, ADD COLUMN IF NOT EXISTS radius_km int",
    ] {
        if let Err(error) = sqlx::query(sql).execute(&pool).await {
            eprintln!("Location columns setup failed: {error}");
            return;
        }
    }

    let state = AppState { pool };
    let app = create_app(state);

    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());

    let addr: SocketAddr = std::env::var("BIND_ADDR")
        .unwrap_or_else(|_| format!("0.0.0.0:{port}"))
        .parse()
        .expect("Invalid BIND_ADDR or PORT");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind server");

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
