//! 普通用户面板接口：/api/user/*
//! 只要登录即可（不要求管理员），按「本人」数据范围过滤。

use std::collections::HashMap;

use axum::{
    extract::{Query, State},
    http::HeaderMap,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::models::*;
use crate::routes::{bearer, ok, page, pagination, AppError};
use crate::state::AppState;

type AResult = Result<Json<Value>, AppError>;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/current", get(user_current))
        .route("/devices", get(my_devices))
        .route("/address_books", get(my_ab))
        .route("/change_cur_pwd", post(change_cur_pwd))
        .route("/permissions", get(my_perms))
}

/// 从 header 里取当前用户（登录即可，不要求 admin）
async fn current_user(st: &AppState, headers: &HeaderMap) -> Result<User, AppError> {
    let token = bearer(headers).ok_or_else(|| AppError::unauthorized("Please login first"))?;
    // JWT 校验 + 必须在 user_tokens 表里（登出即失效）
    let uid = crate::routes::verify_jwt(st, &token).ok()
        .filter(|x| *x > 0)
        .ok_or_else(|| AppError::unauthorized("Please login first"))?;
    let ut: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM user_tokens WHERE token = $1")
        .bind(&token)
        .fetch_one(&st.pool)
        .await
        .unwrap_or(0);
    if ut == 0 {
        return Err(AppError::unauthorized("Please login first"));
    }
    let u = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(uid)
        .fetch_optional(&st.pool)
        .await?
        .ok_or_else(|| AppError::unauthorized("Please login first"))?;
    if u.status != 1 {
        return Err(AppError::forbidden("UserDisabled"));
    }
    Ok(u)
}

async fn user_current(State(st): State<AppState>, headers: HeaderMap) -> AResult {
    let u = current_user(&st, &headers).await?;
    Ok(ok(json!({
        "id": u.id, "username": u.username, "email": u.email, "nickname": u.nickname,
        "avatar": u.avatar, "group_id": u.group_id, "is_admin": u.is_admin, "status": u.status,
        "role_id": u.role_id, "company_id": u.company_id,
        "department_id": u.department_id,
    })))
}

/// 我的权限位（供前端决定显示哪些菜单）
async fn my_perms(State(st): State<AppState>, headers: HeaderMap) -> AResult {
    let u = current_user(&st, &headers).await?;
    let p = crate::perm::perms_of(&st, &u).await;
    Ok(ok(json!({"permissions": p, "is_super": crate::perm::is_super(&st, &u).await})))
}

/// 我的设备（peers.user_id == 自己；有 devices.view 看全部）
async fn my_devices(State(st): State<AppState>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> AResult {
    let u = current_user(&st, &headers).await?;
    let (p, s) = pagination(&q);
    let see_all = crate::perm::has_perm(&st, &u, crate::perm::DEVICES_VIEW).await;
    let total: i64;
    let rows: Vec<Peer>;
    if see_all {
        total = sqlx::query_scalar("SELECT count(*) FROM peers").fetch_one(&st.pool).await?;
        rows = sqlx::query_as::<_, Peer>("SELECT * FROM peers ORDER BY row_id LIMIT $1 OFFSET $2")
            .bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?;
    } else {
        total = sqlx::query_scalar("SELECT count(*) FROM peers WHERE user_id = $1")
            .bind(u.id).fetch_one(&st.pool).await?;
        rows = sqlx::query_as::<_, Peer>(
            "SELECT * FROM peers WHERE user_id = $1 ORDER BY row_id LIMIT $2 OFFSET $3",
        ).bind(u.id).bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?;
    }
    Ok(ok(page(rows, total, p, s)))
}

/// 我的地址簿
async fn my_ab(State(st): State<AppState>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> AResult {
    let u = current_user(&st, &headers).await?;
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM address_books WHERE user_id = $1")
        .bind(u.id).fetch_one(&st.pool).await?;
    let rows = sqlx::query_as::<_, AddressBook>(
        "SELECT * FROM address_books WHERE user_id = $1 ORDER BY row_id LIMIT $2 OFFSET $3",
    ).bind(u.id).bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?;
    Ok(ok(page(rows, total, p, s)))
}

#[derive(Debug, Deserialize)]
pub struct PwdForm {
    #[serde(default)] pub old_password: String,
    #[serde(default)] pub new_password: String,
}

async fn change_cur_pwd(State(st): State<AppState>, headers: HeaderMap, Json(f): Json<PwdForm>) -> AResult {
    let u = current_user(&st, &headers).await?;
    let (old_ok, _) = crate::pwd::verify(&u.password, &f.old_password);
    if !old_ok {
        return Err(AppError::bad("OldPasswordError"));
    }
    if f.new_password.is_empty() {
        return Err(AppError::bad("new_password is required"));
    }
    sqlx::query("UPDATE users SET password = $1, must_change_pwd = FALSE, updated_at = now() WHERE id = $2")
        .bind(crate::pwd::hash(&f.new_password)).bind(u.id).execute(&st.pool).await?;
    Ok(ok("success"))
}
