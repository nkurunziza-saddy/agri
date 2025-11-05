use axum::{extract::Extension, http::StatusCode, response::Json};
use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;
use crate::models::{CreateUser, LoginRequest, AuthResponse, User, UserDto, UserRole};
use crate::middleware::auth::{create_jwt, verify_jwt, AuthenticatedUser};

pub async fn register(
    Extension(pool): Extension<PgPool>,
    Json(payload): Json<CreateUser>,
) -> Result<Json<AuthResponse>, (StatusCode, String)> {
    // Check if user already exists
    let existing_user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE email = $1"
    )
    .bind(&payload.email)
    .fetch_optional(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if existing_user.is_some() {
        return Err((StatusCode::CONFLICT, "User already exists".to_string()));
    }

    // Validate coop_id if provided and role is not admin
    if let Some(coop_id) = payload.coop_id {
        if payload.role != UserRole::Admin {
            let coop_exists = sqlx::query_scalar::<_, bool>(
                "SELECT EXISTS(SELECT 1 FROM cooperatives WHERE id = $1)"
            )
            .bind(coop_id)
            .fetch_one(&pool)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

            if !coop_exists {
                return Err((StatusCode::BAD_REQUEST, "Cooperative not found".to_string()));
            }
        }
    }

    // Hash password
    let password_hash = hash(&payload.password, DEFAULT_COST)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Insert user
    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (email, password_hash, role, coop_id)
        VALUES ($1, $2, $3, $4)
        RETURNING *
        "#
    )
    .bind(&payload.email)
    .bind(&password_hash)
    .bind(&payload.role)
    .bind(&payload.coop_id)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Generate JWT
    let token = create_jwt(user.id, user.email.clone(), user.role, user.coop_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(AuthResponse {
        token,
        user: UserDto::from(user),
    }))
}

pub async fn login(
    Extension(pool): Extension<PgPool>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, String)> {
    // Find user by email
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE email = $1"
    )
    .bind(&payload.email)
    .fetch_optional(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .ok_or((StatusCode::UNAUTHORIZED, "Invalid credentials".to_string()))?;

    // Verify password
    verify(&payload.password, &user.password_hash)
        .map_err(|_| (StatusCode::UNAUTHORIZED, "Invalid credentials".to_string()))?;

    // Generate JWT
    let token = create_jwt(user.id, user.email.clone(), user.role, user.coop_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(AuthResponse {
        token,
        user: UserDto::from(user),
    }))
}

pub async fn me(
    user: AuthenticatedUser,
) -> Result<Json<UserDto>, StatusCode> {
    Ok(Json(UserDto {
        id: user.user_id,
        email: user.email,
        role: user.role,
        coop_id: user.coop_id,
    }))
}

pub async fn refresh(
    user: AuthenticatedUser,
) -> Result<Json<AuthResponse>, (StatusCode, String)> {
    // Generate new JWT
    let token = create_jwt(user.user_id, user.email.clone(), user.role, user.coop_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(AuthResponse {
        token,
        user: UserDto {
            id: user.user_id,
            email: user.email,
            role: user.role,
            coop_id: user.coop_id,
        },
    }))
}

