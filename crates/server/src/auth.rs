use axum::{
    Json,
    http::{HeaderMap, StatusCode},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgPool;

pub type ApiError = (StatusCode, Json<Value>);

pub struct AuthUser {
    pub id: String,
    pub role: String,
}

pub fn api_error(status: StatusCode, message: &str) -> ApiError {
    (status, Json(json!({"success": false, "message": message})))
}

fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    hex::encode(digest)
}

pub async fn current_user(pool: &PgPool, headers: &HeaderMap) -> Result<AuthUser, ApiError> {
    // Preferred authentication: Bearer token
    if let Some(header) = headers.get("authorization") {
        let token = header
            .to_str()
            .ok()
            .and_then(|value| value.strip_prefix("Bearer "))
            .map(str::trim)
            .filter(|value| !value.is_empty());

        let Some(token) = token else {
            return Err(api_error(
                StatusCode::UNAUTHORIZED,
                "Invalid Authorization header",
            ));
        };

        let token_hash = hash_token(token);

        let row = sqlx::query_as::<_, (String, String)>(
            "SELECT users.id::text, users.role
             FROM user_sessions
             JOIN users ON users.id = user_sessions.user_id
             WHERE user_sessions.token_hash = $1
               AND user_sessions.expires_at > NOW()",
        )
        .bind(token_hash)
        .fetch_optional(pool)
        .await;

        return match row {
            Ok(Some((id, role))) => Ok(AuthUser { id, role }),
            Ok(None) => Err(api_error(
                StatusCode::UNAUTHORIZED,
                "Invalid or expired session",
            )),
            Err(error) => {
                eprintln!("Session lookup failed: {error}");
                Err(api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Authentication failed",
                ))
            }
        };
    }

    // Temporary compatibility for the existing hackathon frontend.
    // Disable ALLOW_DEMO_AUTH after frontend migration.
    let demo_enabled = std::env::var("ALLOW_DEMO_AUTH").as_deref() == Ok("true");

    if demo_enabled {
        let raw = headers
            .get("x-user-id")
            .and_then(|value| value.to_str().ok())
            .map(str::trim)
            .filter(|value| !value.is_empty());

        if let Some(raw) = raw {
            let row = sqlx::query_as::<_, (String, String)>(
                "SELECT id::text, role FROM users WHERE id = $1::uuid",
            )
            .bind(raw)
            .fetch_optional(pool)
            .await;

            return match row {
                Ok(Some((id, role))) => Ok(AuthUser { id, role }),
                Ok(None) => Err(api_error(StatusCode::UNAUTHORIZED, "Unknown demo user")),
                Err(error) => {
                    eprintln!("Demo user lookup failed: {error}");
                    Err(api_error(StatusCode::UNAUTHORIZED, "Invalid demo user"))
                }
            };
        }
    }

    Err(api_error(
        StatusCode::UNAUTHORIZED,
        "Bearer token is required",
    ))
}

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
