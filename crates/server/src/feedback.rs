//! User feedback: one rating per user.

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::AppState;
use crate::auth::{ApiError, api_error, current_user, require_role};

#[derive(Deserialize)]
pub struct Feedback {
    pub rating: i16,
    pub comment: Option<String>,
}

fn db_error(error: sqlx::Error) -> ApiError {
    eprintln!("Feedback query failed: {error}");
    api_error(StatusCode::INTERNAL_SERVER_ERROR, "Feedback failed")
}

pub async fn create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Feedback>,
) -> Result<Json<Value>, ApiError> {
    let user = current_user(&state.pool, &headers).await?;
    let comment = body.comment.unwrap_or_default();
    if !(1..=5).contains(&body.rating) || comment.chars().count() > 500 {
        return Err(api_error(StatusCode::BAD_REQUEST, "Invalid feedback"));
    }
    sqlx::query(
        "INSERT INTO feedback (user_id, rating, comment) VALUES ($1::uuid, $2, $3)
         ON CONFLICT (user_id) DO UPDATE SET rating = $2, comment = $3",
    )
    .bind(&user.id)
    .bind(body.rating)
    .bind(comment.trim())
    .execute(&state.pool)
    .await
    .map_err(db_error)?;
    Ok(Json(json!({ "success": true })))
}

pub async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let user = current_user(&state.pool, &headers).await?;
    require_role(&user, "admin")?;
    let rows = sqlx::query_as::<_, (i16, String)>(
        "SELECT rating, comment FROM feedback ORDER BY created_at DESC LIMIT 100",
    )
    .fetch_all(&state.pool)
    .await
    .map_err(db_error)?;
    let items: Vec<Value> = rows
        .into_iter()
        .map(|(rating, comment)| json!({ "rating": rating, "comment": comment }))
        .collect();
    Ok(Json(json!({ "success": true, "feedback": items })))
}
