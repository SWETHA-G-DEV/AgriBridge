use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};

use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};

use rand::{RngCore, rngs::OsRng};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{
    AppState,
    auth::{ApiError, api_error},
};

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub name: String,
    pub phone: String,
    pub password: String,
    pub role: String,
    pub language: Option<String>,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub phone: String,
    pub password: String,
}

fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    hex::encode(digest)
}

fn create_token() -> String {
    let mut bytes = [0u8; 32];
    let mut rng = OsRng;
    rng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

async fn create_session(
    state: &AppState,
    user_id: &str,
    role: &str,
    name: &str,
) -> Result<Json<Value>, ApiError> {
    let token = create_token();
    let token_hash = hash_token(&token);

    sqlx::query(
        "INSERT INTO user_sessions (user_id, token_hash, expires_at)
         VALUES ($1::uuid, $2, NOW() + INTERVAL '7 days')",
    )
    .bind(user_id)
    .bind(&token_hash)
    .execute(&state.pool)
    .await
    .map_err(|error| {
        eprintln!("Session creation failed: {error}");
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not create session",
        )
    })?;

    Ok(Json(json!({
        "success": true,
        "message": "Authentication successful",
        "token": token,
        "user": {
            "id": user_id,
            "name": name,
            "role": role
        },
        "expires_in_days": 7
    })))
}

pub async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let name = body.name.trim();
    let phone = body.phone.trim();
    let role = body.role.trim().to_lowercase();
    let language = body.language.as_deref().unwrap_or("ta").trim();

    if name.is_empty() || phone.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Name and phone are required",
        ));
    }

    if !["farmer", "buyer"].contains(&role.as_str()) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Role must be farmer or buyer",
        ));
    }

    if body.password.len() < 8 {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Password must contain at least 8 characters",
        ));
    }

    if !["ta", "en"].contains(&language) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Language must be ta or en",
        ));
    }

    let mut rng = OsRng;
    let salt = SaltString::generate(&mut rng);

    let password_hash = Argon2::default()
        .hash_password(body.password.as_bytes(), &salt)
        .map_err(|error| {
            eprintln!("Password hashing failed: {error}");
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not secure password",
            )
        })?
        .to_string();

    let row = sqlx::query_as::<_, (String, String, String)>(
        "INSERT INTO users (name, phone, role, language, password_hash)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id::text, role, name",
    )
    .bind(name)
    .bind(phone)
    .bind(&role)
    .bind(language)
    .bind(password_hash)
    .fetch_one(&state.pool)
    .await;

    let (user_id, saved_role, saved_name) = match row {
        Ok(row) => row,

        Err(sqlx::Error::Database(error)) if error.code().as_deref() == Some("23505") => {
            return Err(api_error(
                StatusCode::CONFLICT,
                "This phone number is already registered",
            ));
        }

        Err(error) => {
            eprintln!("Registration failed: {error}");
            return Err(api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Registration failed",
            ));
        }
    };

    let result = create_session(&state, &user_id, &saved_role, &saved_name).await?;

    Ok((StatusCode::CREATED, result))
}

pub async fn login(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> Result<Json<Value>, ApiError> {
    let phone = body.phone.trim();

    let row = sqlx::query_as::<_, (String, String, String, Option<String>)>(
        "SELECT id::text, name, role, password_hash
         FROM users
         WHERE phone = $1",
    )
    .bind(phone)
    .fetch_optional(&state.pool)
    .await
    .map_err(|error| {
        eprintln!("Login lookup failed: {error}");
        api_error(StatusCode::INTERNAL_SERVER_ERROR, "Login failed")
    })?;

    let Some((user_id, name, role, stored_hash)) = row else {
        return Err(api_error(
            StatusCode::UNAUTHORIZED,
            "Invalid phone number or password",
        ));
    };

    let Some(stored_hash) = stored_hash else {
        return Err(api_error(
            StatusCode::UNAUTHORIZED,
            "Please register with a password first",
        ));
    };

    let parsed_hash = PasswordHash::new(&stored_hash).map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Stored password data is invalid",
        )
    })?;

    if Argon2::default()
        .verify_password(body.password.as_bytes(), &parsed_hash)
        .is_err()
    {
        return Err(api_error(
            StatusCode::UNAUTHORIZED,
            "Invalid phone number or password",
        ));
    }

    create_session(&state, &user_id, &role, &name).await
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let token = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| api_error(StatusCode::UNAUTHORIZED, "Bearer token is required"))?;

    let token_hash = hash_token(token);

    let result = sqlx::query("DELETE FROM user_sessions WHERE token_hash = $1")
        .bind(token_hash)
        .execute(&state.pool)
        .await
        .map_err(|error| {
            eprintln!("Logout failed: {error}");
            api_error(StatusCode::INTERNAL_SERVER_ERROR, "Logout failed")
        })?;

    if result.rows_affected() == 0 {
        return Err(api_error(
            StatusCode::UNAUTHORIZED,
            "Invalid or expired session",
        ));
    }

    Ok(Json(json!({
        "success": true,
        "message": "Logged out"
    })))
}
