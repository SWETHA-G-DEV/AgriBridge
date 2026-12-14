//! Demo login: the caller sends an X-User-Id header with a user id.
//! This is NOT real authentication. It is only for the demo.

use axum::{
    Json,
    http::{HeaderMap, StatusCode},
};
use serde_json::{Value, json};
use sqlx::PgPool;

pub type ApiError = (StatusCode, Json<Value>);

pub struct AuthUser {
    pub id: String,
    pub role: String,
}

pub fn api_error(status: StatusCode, message: &str) -> ApiError {
    (status, Json(json!({"success": false, "message": message})))
}

/// Find the user named in the X-User-Id header.
pub async fn current_user(pool: &PgPool, headers: &HeaderMap) -> Result<AuthUser, ApiError> {
    let raw = headers
        .get("x-user-id")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|v| !v.is_empty());

    let Some(raw) = raw else {
        return Err(api_error(
            StatusCode::UNAUTHORIZED,
            "X-User-Id header is required",
        ));
    };

    let row = sqlx::query_as::<_, (String, String)>(
        "SELECT id::text, role FROM users WHERE id = $1::uuid",
    )
    .bind(raw)
    .fetch_optional(pool)
    .await;

    match row {
        Ok(Some((id, role))) => Ok(AuthUser { id, role }),
        Ok(None) => Err(api_error(StatusCode::UNAUTHORIZED, "Unknown user")),
        Err(error) => {
            eprintln!("User lookup failed: {error}");
            Err(api_error(StatusCode::UNAUTHORIZED, "Invalid X-User-Id"))
        }
    }
}

/// Allow only one role (for example "farmer").
pub fn require_role(user: &AuthUser, role: &str) -> Result<(), ApiError> {
    if user.role == role {
        Ok(())
    } else {
        Err(api_error(
            StatusCode::FORBIDDEN,
            &format!("Only a {role} can do this"),
        ))
    }
}
