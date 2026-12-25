//! 角色/组织管理接口（Snipe-IT 风格）
//! /api/admin/role/*  /api/admin/company/*  /api/admin/department/*  /api/admin/location/*

use std::collections::HashMap;
use axum::{
    extract::{Path, Query, State},
    routing::{delete, get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::models::*;
use crate::routes::{ok, page, pagination, AppError};
use crate::state::AppState;

type AResult = Result<Json<Value>, AppError>;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/role/list", get(role_list))
        .route("/role/detail/{id}", get(role_detail))
        .route("/role/create", post(role_create))
        .route("/role/update", post(role_update))
        .route("/role/delete", post(role_delete))
        .route("/company/list", get(company_list))
        .route("/company/create", post(company_create))
        .route("/company/update", post(company_update))
        .route("/company/delete", post(company_delete))
        .route("/department/list", get(dept_list))
        .route("/department/create", post(dept_create))
        .route("/department/update", post(dept_update))
        .route("/department/delete", post(dept_delete))
        .route("/location/list", get(loc_list))
        .route("/location/create", post(loc_create))
        .route("/location/update", post(loc_update))
        .route("/location/delete", post(loc_delete))
}

// ---------- 角色 ----------

async fn role_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM roles").fetch_one(&st.pool).await?;
    let rows = sqlx::query_as::<_, Role>("SELECT * FROM roles ORDER BY id LIMIT $1 OFFSET $2")
        .bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?;
    let list: Vec<Value> = rows.iter().map(|r| json!({
        "id": r.id, "name": r.name, "permissions": r.permissions, "is_system": r.is_system,
        "created_at": r.created_at, "updated_at": r.updated_at
    })).collect();
    Ok(ok(page(list, total, p, s)))
}

async fn role_detail(State(st): State<AppState>, Path(id): Path<i64>) -> AResult {
    let r = sqlx::query_as::<_, Role>("SELECT * FROM roles WHERE id = $1").bind(id)
        .fetch_optional(&st.pool).await?.ok_or_else(|| AppError::not_found("role not found"))?;
    Ok(ok(json!({"id": r.id, "name": r.name, "permissions": r.permissions, "is_system": r.is_system})))
}

#[derive(Debug, Deserialize)]
pub struct RoleInput {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub permissions: Value,
}

async fn role_create(State(st): State<AppState>, Json(f): Json<RoleInput>) -> AResult {
    if f.name.trim().is_empty() {
        return Err(AppError::bad("name is required"));
    }
    let perms = if f.permissions.is_object() { f.permissions } else { json!({}) };
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO roles (name, permissions) VALUES ($1, $2) RETURNING id",
    ).bind(&f.name).bind(&perms).fetch_one(&st.pool).await?;
    Ok(ok(json!({"id": id})))
}

async fn role_update(State(st): State<AppState>, Json(f): Json<RoleInput>) -> AResult {
    if f.id <= 0 {
        return Err(AppError::bad("id is required"));
    }
    let row = sqlx::query_as::<_, Role>("SELECT * FROM roles WHERE id = $1").bind(f.id)
        .fetch_optional(&st.pool).await?.ok_or_else(|| AppError::not_found("role not found"))?;
    if row.is_system && f.name != row.name {
        return Err(AppError::bad("系统角色不可改名"));
    }
    let perms = if f.permissions.is_object() { f.permissions } else { row.permissions.clone() };
    // 系统角色（超级管理员）不允许去掉 super_admin
    if row.name == "超级管理员" && !perms.get("super_admin").and_then(|v| v.as_bool()).unwrap_or(false) {
        return Err(AppError::bad("超级管理员必须保留 super_admin 权限"));
    }
    sqlx::query("UPDATE roles SET name=$1, permissions=$2, updated_at=now() WHERE id=$3")
        .bind(&f.name).bind(&perms).bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

#[derive(Debug, Deserialize)]
pub struct IdForm { #[serde(default)] pub id: i64 }

async fn role_delete(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    if f.id <= 0 { return Err(AppError::bad("id is required")); }
    let row = sqlx::query_as::<_, Role>("SELECT * FROM roles WHERE id = $1").bind(f.id)
        .fetch_optional(&st.pool).await?.ok_or_else(|| AppError::not_found("role not found"))?;
    if row.is_system {
        return Err(AppError::bad("系统角色不可删除"));
    }
    // 还有用户在用 → 不允许删
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE role_id = $1").bind(f.id)
        .fetch_one(&st.pool).await?;
    if n > 0 {
        return Err(AppError::bad("有用户正在使用该角色，不能删除"));
    }
    sqlx::query("DELETE FROM roles WHERE id = $1").bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

// ---------- 公司 ----------

async fn company_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM companies").fetch_one(&st.pool).await?;
    let rows = sqlx::query_as::<_, Company>("SELECT * FROM companies ORDER BY id LIMIT $1 OFFSET $2")
        .bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?;
    let list: Vec<Value> = rows.iter().map(|c| json!({
        "id": c.id, "name": c.name, "parent_id": c.parent_id,
        "created_at": c.created_at, "updated_at": c.updated_at
    })).collect();
    Ok(ok(page(list, total, p, s)))
}

#[derive(Debug, Deserialize)]
pub struct CompanyInput {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub parent_id: i64,
}

async fn company_create(State(st): State<AppState>, Json(f): Json<CompanyInput>) -> AResult {
    if f.name.trim().is_empty() { return Err(AppError::bad("name is required")); }
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, parent_id) VALUES ($1, $2) RETURNING id",
    ).bind(&f.name).bind(f.parent_id).fetch_one(&st.pool).await?;
    Ok(ok(json!({"id": id})))
}

async fn company_update(State(st): State<AppState>, Json(f): Json<CompanyInput>) -> AResult {
    if f.id <= 0 { return Err(AppError::bad("id is required")); }
    sqlx::query("UPDATE companies SET name=$1, parent_id=$2, updated_at=now() WHERE id=$3")
        .bind(&f.name).bind(f.parent_id).bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

async fn company_delete(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    sqlx::query("DELETE FROM companies WHERE id = $1").bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

// ---------- 部门 ----------

async fn dept_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM departments").fetch_one(&st.pool).await?;
    let rows = sqlx::query_as::<_, Department>(
        "SELECT * FROM departments ORDER BY id LIMIT $1 OFFSET $2",
    ).bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?;
    let list: Vec<Value> = rows.iter().map(|d| json!({
        "id": d.id, "name": d.name, "company_id": d.company_id, "parent_id": d.parent_id,
        "created_at": d.created_at, "updated_at": d.updated_at
    })).collect();
    Ok(ok(page(list, total, p, s)))
}

#[derive(Debug, Deserialize)]
pub struct DeptInput {
    #[serde(default)] pub id: i64,
    #[serde(default)] pub name: String,
    #[serde(default)] pub company_id: i64,
    #[serde(default)] pub parent_id: i64,
}

async fn dept_create(State(st): State<AppState>, Json(f): Json<DeptInput>) -> AResult {
    if f.name.trim().is_empty() { return Err(AppError::bad("name is required")); }
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO departments (name, company_id, parent_id) VALUES ($1,$2,$3) RETURNING id",
    ).bind(&f.name).bind(f.company_id).bind(f.parent_id).fetch_one(&st.pool).await?;
    Ok(ok(json!({"id": id})))
}

async fn dept_update(State(st): State<AppState>, Json(f): Json<DeptInput>) -> AResult {
    if f.id <= 0 { return Err(AppError::bad("id is required")); }
    sqlx::query("UPDATE departments SET name=$1, company_id=$2, parent_id=$3, updated_at=now() WHERE id=$4")
        .bind(&f.name).bind(f.company_id).bind(f.parent_id).bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

async fn dept_delete(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    sqlx::query("DELETE FROM departments WHERE id = $1").bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

// ---------- 位置 ----------

async fn loc_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM locations").fetch_one(&st.pool).await?;
    let rows = sqlx::query_as::<_, Location>("SELECT * FROM locations ORDER BY id LIMIT $1 OFFSET $2")
        .bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?;
    let list: Vec<Value> = rows.iter().map(|l| json!({
        "id": l.id, "name": l.name, "company_id": l.company_id,
        "created_at": l.created_at, "updated_at": l.updated_at
    })).collect();
    Ok(ok(page(list, total, p, s)))
}

#[derive(Debug, Deserialize)]
pub struct LocInput {
    #[serde(default)] pub id: i64,
    #[serde(default)] pub name: String,
    #[serde(default)] pub company_id: i64,
}

async fn loc_create(State(st): State<AppState>, Json(f): Json<LocInput>) -> AResult {
    if f.name.trim().is_empty() { return Err(AppError::bad("name is required")); }
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO locations (name, company_id) VALUES ($1,$2) RETURNING id",
    ).bind(&f.name).bind(f.company_id).fetch_one(&st.pool).await?;
    Ok(ok(json!({"id": id})))
}

async fn loc_update(State(st): State<AppState>, Json(f): Json<LocInput>) -> AResult {
    if f.id <= 0 { return Err(AppError::bad("id is required")); }
    sqlx::query("UPDATE locations SET name=$1, company_id=$2, updated_at=now() WHERE id=$3")
        .bind(&f.name).bind(f.company_id).bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

async fn loc_delete(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    sqlx::query("DELETE FROM locations WHERE id = $1").bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}
