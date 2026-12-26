//! Interests: handshake between a farmer listing and a buyer demand.
//! Contact (phone) is revealed only after both sides accept.

use axum::{
    Json,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::AppState;
use crate::auth::{ApiError, AuthUser, api_error, current_user};

#[derive(Debug, Deserialize)]
pub struct CreateInterest {
    pub listing_id: String,
    pub demand_id: String,
}

#[derive(Debug, Deserialize)]
pub struct InterestParam {
    pub interest_id: String,
}

fn db_error(error: sqlx::Error) -> ApiError {
    eprintln!("Interest query failed: {error}");
    let bad_input = matches!(
        &error,
        sqlx::Error::Database(db) if db.code().is_some_and(|c| c.starts_with("22"))

    );
    if bad_input {
        api_error(StatusCode::BAD_REQUEST, "Invalid id")
    } else {
        api_error(StatusCode::INTERNAL_SERVER_ERROR, "Interest request failed")
    }
}

pub async fn create_interest(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateInterest>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let user = current_user(&state.pool, &headers).await?;
    if user.role != "farmer" && user.role != "buyer" {
        return Err(api_error(
            StatusCode::FORBIDDEN,
            "Only a farmer or buyer can do this",
        ));
    }

    let pair = sqlx::query_as::<_, (String, String, bool, bool)>(
        "SELECT
            l.farmer_id::text,
            d.buyer_id::text,
            (l.quantity_kg >= d.qty_min_kg),
            (d.needed_by >= l.harvest_date
           AND (d.needed_from IS NULL OR l.harvest_date >= d.needed_from)
           AND (d.radius_km IS NULL OR l.lat IS NULL OR 6371 * acos(least(1,
                sin(radians(d.lat)) * sin(radians(l.lat))
                + cos(radians(d.lat)) * cos(radians(l.lat)) * cos(radians(l.lon - d.lon)))) <= d.radius_km))
         FROM listings l
         JOIN demands d ON d.commodity_id = l.commodity_id
         WHERE l.id = $1::uuid AND d.id = $2::uuid
           AND l.status = 'open' AND d.status = 'open'",
    )
    .bind(body.listing_id.trim())
    .bind(body.demand_id.trim())
    .fetch_optional(&state.pool)
    .await
    .map_err(db_error)?;

    let Some((farmer_id, buyer_id, quantity_ok, date_ok)) = pair else {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Listing and demand must be open and for the same crop",
        ));
    };

    if !quantity_ok {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Farmer quantity is below the buyer's minimum requirement",
        ));
    }

    if !date_ok {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Harvest date or distance does not fit the buyer's requirement",
        ));
    }

    let owner = if user.role == "farmer" {
        &farmer_id
    } else {
        &buyer_id
    };
    if owner != &user.id {
        return Err(api_error(
            StatusCode::FORBIDDEN,
            "You can only act on your own listing or demand",
        ));
    }

    let created = sqlx::query_scalar::<_, String>(
        "INSERT INTO interests
            (listing_id, demand_id, initiated_by, farmer_accepted_at, buyer_accepted_at)
         VALUES
            ($1::uuid, $2::uuid, $3::text,
             CASE WHEN $3::text = 'farmer' THEN now() END,
             CASE WHEN $3::text = 'buyer' THEN now() END)
         ON CONFLICT (listing_id, demand_id) DO NOTHING

         RETURNING id::text",
    )
    .bind(body.listing_id.trim())
    .bind(body.demand_id.trim())
    .bind(&user.role)
    .fetch_optional(&state.pool)
    .await
    .map_err(db_error)?;

    match created {
        Some(id) => Ok((
            StatusCode::CREATED,
            Json(json!({
                "success": true,
                "id": id,
                "status": "pending",

                "message": "Interest sent. The other side must accept."
            })),
        )),
        None => Err(api_error(StatusCode::CONFLICT, "Interest already exists")),
    }
}

struct Ctx {
    farmer_id: String,
    buyer_id: String,
    status: String,
}

async fn load(pool: &sqlx::PgPool, id: &str) -> Result<Ctx, ApiError> {
    let row = sqlx::query_as::<_, (String, String, String)>(
        "SELECT l.farmer_id::text, d.buyer_id::text, i.status
         FROM interests i
         JOIN listings l ON l.id = i.listing_id
         JOIN demands d ON d.id = i.demand_id
         WHERE i.id = $1::uuid",
    )
    .bind(id.trim())
    .fetch_optional(pool)
    .await
    .map_err(db_error)?;

    match row {
        Some((farmer_id, buyer_id, status)) => Ok(Ctx {
            farmer_id,
            buyer_id,
            status,
        }),
        None => Err(api_error(StatusCode::NOT_FOUND, "Interest not found")),
    }
}

/// Which side of the interest is this user? None means not a party.

fn party(ctx: &Ctx, user: &AuthUser) -> Option<&'static str> {
    if user.role == "farmer" && user.id == ctx.farmer_id {
        Some("farmer")
    } else if user.role == "buyer" && user.id == ctx.buyer_id {
        Some("buyer")
    } else {
        None
    }
}

pub async fn accept_interest(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(param): Query<InterestParam>,
) -> Result<Json<Value>, ApiError> {
    let user = current_user(&state.pool, &headers).await?;

    let ctx = load(&state.pool, &param.interest_id).await?;

    let Some(side) = party(&ctx, &user) else {
        return Err(api_error(
            StatusCode::FORBIDDEN,
            "This is not your interest",
        ));
    };
    if ctx.status != "pending" {
        return Err(api_error(
            StatusCode::CONFLICT,
            "Interest is not pending any more",
        ));
    }

    let sql = if side == "farmer" {
        "UPDATE interests
         SET farmer_accepted_at = COALESCE(farmer_accepted_at, now()),
             status = CASE WHEN buyer_accepted_at IS NOT NULL THEN 'accepted' ELSE status END

         WHERE id = $1::uuid AND status = 'pending'
         RETURNING status"
    } else {
        "UPDATE interests
         SET buyer_accepted_at = COALESCE(buyer_accepted_at, now()),
             status = CASE WHEN farmer_accepted_at IS NOT NULL THEN 'accepted' ELSE status END
         WHERE id = $1::uuid AND status = 'pending'
         RETURNING status"
    };

    let status = sqlx::query_scalar::<_, String>(sql)
        .bind(param.interest_id.trim())
        .fetch_optional(&state.pool)
        .await
        .map_err(db_error)?;

    match status {
        Some(status) => Ok(Json(json!({
            "success": true,
            "status": status,
            "contact_available": status == "accepted"
        }))),
        None => Err(api_error(
            StatusCode::CONFLICT,
            "Interest is not pending any more",
        )),
    }
}

pub async fn decline_interest(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(param): Query<InterestParam>,
) -> Result<Json<Value>, ApiError> {
    let user = current_user(&state.pool, &headers).await?;
    let ctx = load(&state.pool, &param.interest_id).await?;

    if party(&ctx, &user).is_none() {
        return Err(api_error(
            StatusCode::FORBIDDEN,
            "This is not your interest",
        ));
    }
    if ctx.status != "pending" {
        return Err(api_error(
            StatusCode::CONFLICT,
            "Interest is not pending any more",
        ));
    }

    sqlx::query(
        "UPDATE interests SET status = 'declined' WHERE id = $1::uuid AND status = 'pending'",
    )
    .bind(param.interest_id.trim())
    .execute(&state.pool)
    .await
    .map_err(db_error)?;

    Ok(Json(json!({"success": true, "status": "declined"})))
}

type InterestRow = (
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    bool,
    bool,
);

pub async fn list_interests(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let user = current_user(&state.pool, &headers).await?;

    let rows = sqlx::query_as::<_, InterestRow>(
        "SELECT
            i.id::text,
            i.listing_id::text,
            i.demand_id::text,
            c.name_en,
            c.name_ta,
            i.status,
            i.initiated_by,
            (i.farmer_accepted_at IS NOT NULL),
            (i.buyer_accepted_at IS NOT NULL)
         FROM interests i
         JOIN listings l ON l.id = i.listing_id
         JOIN demands d ON d.id = i.demand_id
         JOIN commodities c ON c.id = l.commodity_id
         WHERE l.farmer_id = $1::uuid OR d.buyer_id = $1::uuid
         ORDER BY i.created_at DESC",
    )
    .bind(&user.id)
    .fetch_all(&state.pool)
    .await
    .map_err(db_error)?;

    let interests: Vec<Value> = rows
        .into_iter()
        .map(
            |(id, listing_id, demand_id, name_en, name_ta, status, by, f_ok, b_ok)| {
                json!({
                    "id": id,
                    "listing_id": listing_id,
                    "demand_id": demand_id,
                    "commodity_name_en": name_en,
                    "commodity_name_ta": name_ta,
                    "status": status,
                    "initiated_by": by,
                    "farmer_accepted": f_ok,
                    "buyer_accepted": b_ok
                })
            },
        )
        .collect();

    let count = interests.len();

    Ok(Json(json!({
        "success": true,
        "count": count,
        "interests": interests
    })))
}

pub async fn contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(param): Query<InterestParam>,
) -> Result<Json<Value>, ApiError> {
    let user = current_user(&state.pool, &headers).await?;
    let ctx = load(&state.pool, &param.interest_id).await?;

    let Some(side) = party(&ctx, &user) else {
        return Err(api_error(
            StatusCode::FORBIDDEN,
            "This is not your interest",
        ));
    };
    if ctx.status != "accepted" {
        return Err(api_error(
            StatusCode::FORBIDDEN,
            "Contact is hidden until both sides accept",
        ));
    }

    let other_id = if side == "farmer" {
        &ctx.buyer_id
    } else {
        &ctx.farmer_id
    };

    let (name, phone) =
        sqlx::query_as::<_, (String, String)>("SELECT name, phone FROM users WHERE id = $1::uuid")
            .bind(other_id)
            .fetch_one(&state.pool)
            .await
            .map_err(db_error)?;

    Ok(Json(json!({
        "success": true,
        "name": name,
        "phone": phone
    })))
}
