pub mod admin;
pub mod api;
pub mod roles;
pub mod user;

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::{json, Value};

use crate::state::AppState;

pub type AppResult = Result<Json<Value>, AppError>;

pub struct AppError {
    pub status: StatusCode,
    pub message: String,
}

impl AppError {
    pub fn bad(msg: impl Into<String>) -> Self {
        Self { status: StatusCode::BAD_REQUEST, message: msg.into() }
    }
    pub fn forbidden(msg: impl Into<String>) -> Self {
        Self { status: StatusCode::FORBIDDEN, message: msg.into() }
    }
    pub fn unauthorized(msg: impl Into<String>) -> Self {
        Self { status: StatusCode::UNAUTHORIZED, message: msg.into() }
    }
    pub fn not_found(msg: impl Into<String>) -> Self {
        Self { status: StatusCode::NOT_FOUND, message: msg.into() }
    }
    pub fn internal(msg: impl Into<String>) -> Self {
        Self { status: StatusCode::INTERNAL_SERVER_ERROR, message: msg.into() }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({"code": -1, "message": self.message, "data": null}))).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        AppError::internal(format!("db error: {e}"))
    }
}

pub fn ok<T: serde::Serialize>(v: T) -> Json<Value> {
    Json(json!({"code": 0, "message": "success", "data": v}))
}

pub fn fail(code: i32, msg: &str) -> Json<Value> {
    Json(json!({"code": code, "message": msg, "data": null}))
}

pub fn page<T: serde::Serialize>(list: Vec<T>, total: i64, page: i64, page_size: i64) -> Value {
    json!({"list": list, "total": total, "page": page, "page_size": page_size})
}

pub enum Page<T> {
    Data(Vec<T>, i64),
}

/// 解析分页参数
pub fn pagination(query: &std::collections::HashMap<String, String>) -> (i64, i64) {
    let page = query.get("page").and_then(|v| v.parse::<i64>().ok()).unwrap_or(1).clamp(1, 100_000);
    let page_size = query.get("page_size").and_then(|v| v.parse::<i64>().ok()).unwrap_or(10).clamp(1, 500);
    (page, page_size)
}

/// 校验JWT（Return user_id）
pub fn verify_jwt(state: &AppState, token: &str) -> Result<i64, AppError> {
    use jsonwebtoken::{decode, DecodingKey, Validation};
    if state.cfg.jwt_key.is_empty() {
        // 无JWT密钥：退回查 user_tokens 表（token 即 access_token）
        return Ok(0);
    }
    let key = DecodingKey::from_secret(state.cfg.jwt_key.as_bytes())
        .map_err(|_| AppError::unauthorized("invalid token"))?;
    let data = decode::<Claims>(token, &key, &Validation::default())
        .map_err(|_| AppError::unauthorized("invalid token"))?;
    Ok(data.claims.user_id as i64)
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Claims {
    pub user_id: u32,
    pub exp: usize,
}

pub fn sign_jwt(secret: &str, user_id: i64, exp_secs: i64) -> String {
    use jsonwebtoken::{encode, EncodingKey, Header};
    let exp = (chrono::Utc::now() + chrono::Duration::seconds(exp_secs)).timestamp() as usize;
    let claims = Claims { user_id: user_id as u32, exp };
    let key = match EncodingKey::from_secret(secret.as_bytes()) {
        Ok(k) => k,
        Err(_) => return String::new(),
    };
    encode(&Header::default(), &claims, &key).unwrap_or_default()
}

/// 提取 Authorization Bearer token
pub fn bearer(headers: &axum::http::HeaderMap) -> Option<String> {
    headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer ").or(v.strip_prefix("bearer ")))
        .map(|s| s.to_string())
}
