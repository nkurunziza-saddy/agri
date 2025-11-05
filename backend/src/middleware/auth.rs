use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};
use serde::{Deserialize, Serialize};
use std::env;
use uuid::Uuid;
use crate::models::UserRole;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub user_id: Uuid,
    pub email: String,
    pub role: UserRole,
    pub coop_id: Option<Uuid>,
    pub exp: usize,
}

pub struct AuthenticatedUser {
    pub user_id: Uuid,
    pub email: String,
    pub role: UserRole,
    pub coop_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequiredRole {
    Admin,
    CoopAdmin,
    Farmer,
    Buyer,
    Any,
}

pub fn create_jwt(user_id: Uuid, email: String, role: UserRole, coop_id: Option<Uuid>) -> anyhow::Result<String> {
    let secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let expiration_hours: usize = env::var("JWT_EXPIRATION_HOURS")
        .unwrap_or_else(|_| "24".to_string())
        .parse()
        .unwrap_or(24);
    
    let exp = (chrono::Utc::now() + chrono::Duration::hours(expiration_hours as i64)).timestamp() as usize;
    
    let claims = Claims {
        user_id,
        email,
        role,
        coop_id,
        exp,
    };
    
    let token = jsonwebtoken::encode(
        &jsonwebtoken::Header::new(Algorithm::HS256),
        &claims,
        &jsonwebtoken::EncodingKey::from_secret(secret.as_ref()),
    )?;
    
    Ok(token)
}

pub fn verify_jwt(token: &str) -> anyhow::Result<Claims> {
    let secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let decoding_key = DecodingKey::from_secret(secret.as_ref());
    let validation = Validation::new(Algorithm::HS256);
    
    let token_data = decode::<Claims>(token, &decoding_key, &validation)?;
    Ok(token_data.claims)
}

#[axum::async_trait]
impl<S> FromRequestParts<S> for AuthenticatedUser
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get("Authorization")
            .and_then(|h| h.to_str().ok())
            .ok_or((StatusCode::UNAUTHORIZED, "Missing Authorization header"))?;

        if !auth_header.starts_with("Bearer ") {
            return Err((StatusCode::UNAUTHORIZED, "Invalid Authorization header format"));
        }

        let token = auth_header.strip_prefix("Bearer ").unwrap();
        let claims = verify_jwt(token)
            .map_err(|_| (StatusCode::UNAUTHORIZED, "Invalid token"))?;

        Ok(AuthenticatedUser {
            user_id: claims.user_id,
            email: claims.email,
            role: claims.role,
            coop_id: claims.coop_id,
        })
    }
}

pub async fn require_role(
    user: AuthenticatedUser,
    required_role: RequiredRole,
) -> Result<AuthenticatedUser, (StatusCode, &'static str)> {
    match (user.role, required_role) {
        (UserRole::Admin, _) => Ok(user), // Admin has access to everything
        (UserRole::CoopAdmin, RequiredRole::CoopAdmin) => Ok(user),
        (UserRole::CoopAdmin, RequiredRole::Any) => Ok(user),
        (UserRole::Farmer, RequiredRole::Farmer) => Ok(user),
        (UserRole::Farmer, RequiredRole::Any) => Ok(user),
        (UserRole::Buyer, RequiredRole::Buyer) => Ok(user),
        (UserRole::Buyer, RequiredRole::Any) => Ok(user),
        _ => Err((StatusCode::FORBIDDEN, "Insufficient permissions")),
    }
}

pub async fn auth_middleware(
    mut req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let auth_header = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok());

    if let Some(header) = auth_header {
        if header.starts_with("Bearer ") {
            let token = header.strip_prefix("Bearer ").unwrap();
            if verify_jwt(token).is_ok() {
                // Token is valid, continue
                return Ok(next.run(req).await);
            }
        }
    }

    Err(StatusCode::UNAUTHORIZED)
}

