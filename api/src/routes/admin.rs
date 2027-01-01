use sqlx::Row;
use std::collections::HashMap;
use base64::Engine as _;
use sha2::{Digest as _, Sha256};

use axum::http::StatusCode;
use axum::{
    extract::ConnectInfo,
    extract::{Path, Query, State},
    http::HeaderMap,
    routing::{delete, get, post, put},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::models::*;
use crate::routes::{bearer, ok, page, pagination, AppError};
use crate::state::AppState;

type AResult = Result<Json<Value>, AppError>;

pub fn router(state: AppState) -> Router<AppState> {
    let public = Router::new()
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/login-options", get(login_options));

    let protected = Router::new()
        .route("/user/current", get(user_current))
        .route("/user/changeCurPwd", post(change_cur_pwd))
        .route("/user/list", get(user_list))
        .route("/user/detail/{id}", get(user_detail))
        .route("/user/create", post(user_create))
        .route("/user/update", post(user_update))
        .route("/user/delete", post(user_delete))
        .route("/user/changePwd", post(user_change_pwd))
        .route("/group/list", get(group_list))
        .route("/group/detail/{id}", get(group_detail))
        .route("/group/create", post(group_create))
        .route("/group/update", post(group_update))
        .route("/group/delete", post(group_delete))
        .route("/device_group/list", get(dg_list))
        .route("/device_group/detail/{id}", get(dg_detail))
        .route("/device_group/create", post(dg_create))
        .route("/device_group/update", post(dg_update))
        .route("/device_group/delete", post(dg_delete))
        .route("/peer/list", get(peer_list))
        .route("/peer/detail/{id}", get(peer_detail))
        .route("/peer/create", post(peer_create))
        .route("/peer/update", post(peer_update))
        .route("/peer/delete", post(peer_delete))
        .route("/peer/batchDelete", post(peer_batch_delete))
        .route("/peer/simpleData", post(peer_simple_data))
        .route("/tag/list", get(tag_list))
        .route("/tag/detail/{id}", get(tag_detail))
        .route("/tag/create", post(tag_create))
        .route("/tag/update", post(tag_update))
        .route("/tag/delete", post(tag_delete))
        .route("/address_book/list", get(ab_list))
        .route("/address_book/create", post(ab_create))
        .route("/address_book/update", post(ab_update))
        .route("/address_book/delete", post(ab_delete))
        .route("/ab_collection/list", get(ab_collection_list))
        .route("/ab_collection/create", post(ab_collection_create))
        .route("/ab_collection/update", post(ab_collection_update))
        .route("/ab_collection/delete", post(ab_collection_delete))
        .route("/ab_collection/share", post(ab_collection_share))
        .route("/ab_collection/unshare", post(ab_collection_unshare))
        .route("/ab_collection/rules", get(ab_collection_rules))
        .route("/ab_peers/trash", get(ab_trash_list))
        .route("/ab_peers/restore", post(ab_restore))
        .route("/audit_conn/list", get(audit_conn_list))
        // D 包审计防篡改：删除端点下线（触发器兜底）
        .route("/audit_alert/ack", post(audit_alert_ack))
        .route("/audit_alert/actions", get(audit_alert_actions))
        .route("/audit_file/list", get(audit_file_list))
        .route("/login_log/list", get(login_log_list))
        .route("/user_token/list", get(user_token_list))
        .route("/user_token/delete", post(user_token_delete))
        .route("/share_record/list", get(share_list))
        .route("/share_record/delete", post(share_delete))
        .route("/config/admin", get(config_admin))
        .route("/config/server", get(config_server))
        .route("/config/app", get(config_app))
        .route("/rustdesk/cmdList", get(cmd_list))
        .route("/rustdesk/sendCmd", post(send_cmd))
        .route("/api_token/list", get(api_token_list))
        .route("/api_token/create", post(api_token_create))
        .route("/api_token/delete", post(api_token_delete))
        .route("/api_token/toggle", post(api_token_toggle))
        .route("/audit_conn/remark", post(audit_conn_remark))
        .route("/audit_conn/close", post(audit_conn_close))
        .route("/welcome/stats", get(welcome_stats))
        .route("/audit_console/list", get(audit_console_list))
        .route("/audit_console/activity", get(console_activity_list))
        .route("/audit_console/delete", post(audit_console_delete))
        .route("/audit_console/add", post(audit_console_add))
        .route("/risk_rule/list", get(risk_rule_list))
        .route("/risk_rule/update", post(risk_rule_update))
        .route("/risk_rule/delete", post(risk_rule_delete))
        .route("/peer/permission/list", get(peer_permission_list))
        .route("/peer/permission/assign", post(peer_permission_assign))
        .route("/peer/permission/revoke", post(peer_permission_revoke))
        .route("/access_control/rules", get(access_control_rules_get).post(access_control_rules_set))
        .route("/access_control/check", post(access_control_check))
        .route("/strategy/list", get(strategy_list))
        .route("/strategy/create", post(strategy_create))
        .route("/strategy/update", post(strategy_update))
        .route("/strategy/delete", post(strategy_delete))
        .route("/strategy/bind", post(strategy_bind))
        .route("/strategy/unbind", post(strategy_unbind))
        .route("/strategy/bindings", get(strategy_bindings))
        .route("/security/current", get(security_current))
        .route("/security/save", post(security_save))
        .route("/2fa/status", get(twofa_status))
        .route("/2fa/setup", post(twofa_setup))
        .route("/2fa/enable", post(twofa_enable))
        .route("/2fa/disable", post(twofa_disable))
        .route("/branding/current", get(branding_current))
        .route("/branding/save", post(branding_save))
        // P5-1 自定义客户端生成器
        .route("/source_pkg/list", get(source_pkg_list))
        .route("/source_pkg/upload", post(source_pkg_upload).layer(axum::extract::DefaultBodyLimit::max(300 * 1024 * 1024)))
        .route("/source_pkg/activate", post(source_pkg_activate))
        .route("/source_pkg/delete", post(source_pkg_delete))
        .route("/source_pkg/download/{id}", get(source_pkg_download))
        .route("/custom_client/template", get(custom_client_template))
        .route("/custom_client/generate", post(custom_client_generate))
        .route("/build_job/list", get(build_job_list))
        .route("/build_job/create", post(build_job_create))
        .route("/build_job/detail/{id}", get(build_job_detail))
        .route("/build_job/delete", post(build_job_delete))
        .route("/build_job/download/{id}", get(build_job_download))
        .route("/server_upgrade/list", get(server_upgrade_list))
        .route("/server_upgrade/create", post(server_upgrade_create))
        .route("/server_upgrade/detail/{id}", get(server_upgrade_detail))
        .route("/server_upgrade/delete", post(server_upgrade_delete))
        .route("/server_upgrade/next", get(server_upgrade_next))
        .route("/server_upgrade/report", post(server_upgrade_report))
        .route("/smtp/current", get(smtp_current))
        .route("/smtp/save", post(smtp_save))
        .route("/smtp/test", post(smtp_test))
        .route("/oidc/current", get(oidc_current))
        .route("/oidc/save", post(oidc_save))
        .route("/ldap/current", get(ldap_current))
        .route("/ldap/save", post(ldap_save))
        .route("/github/current", get(github_current))
        .route("/github/save", post(github_save))
        .route("/github/gen_ssh_key", post(github_gen_ssh_key))
        .layer(axum::middleware::from_fn_with_state(state.clone(), audit_action_middleware))
        .layer(axum::middleware::from_fn_with_state(state.clone(), auth_middleware));

    let roles = crate::routes::roles::router()
        .layer(axum::middleware::from_fn_with_state(state.clone(), audit_action_middleware))
        .layer(axum::middleware::from_fn_with_state(state.clone(), auth_middleware));

    public.merge(protected.merge(roles))
}

async fn login(
    State(st): State<AppState>,
    headers: HeaderMap,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    Json(f): Json<LoginForm>,
) -> Result<Json<Value>, AppError> {
    // 登录失败限速：5 分钟内失败 >= 10 次 → 暂时拒绝（429 Too Many Requests）
    if st.login_fail_count(&f.username).await >= 10 {
        return Err(AppError { status: axum::http::StatusCode::TOO_MANY_REQUESTS, message: "TooManyAttempts".into() });
    }
    let ua = headers.get("user-agent").and_then(|v| v.to_str().ok()).unwrap_or("").to_lowercase();
    let platform = if ua.contains("windows") { "windows".to_string() }
        else if ua.contains("mac os") || ua.contains("macintosh") { "macos".to_string() }
        else if ua.contains("android") { "android".to_string() }
        else if ua.contains("iphone") || ua.contains("ipad") { "ios".to_string() }
        else if ua.contains("linux") { "linux".to_string() }
        else { "unknown".to_string() };
    let ip = headers.get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .or_else(|| headers.get("x-real-ip").and_then(|v| v.to_str().ok()).map(|v| v.to_string()))
        .unwrap_or_else(|| peer.ip().to_string());
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE username = $1 LIMIT 1")
        .bind(&f.username)
        .fetch_optional(&st.pool)
        .await?;
    let user = match user {
        Some(u) if !u.password.is_empty() && { let (ok, up) = crate::pwd::verify(&u.password, &f.password); if ok && up { crate::pwd::upgrade(&st.pool, u.id, &f.password).await; } ok } => u,
        _ => {
            // 本地用户不存在或密码不符 → 尝试 LDAP 兜底
            if let Some(u) = ldap_login_fallback(&st, &f.username, &f.password).await {
                u
            } else {
                let n = st.note_login_fail(&f.username).await;
                tracing::warn!("login failed for {} (attempt {})", f.username, n);
                crate::routes::api::record_login_fail(&st.pool, "web-console", &platform, &ip, &f.username).await;
                return Err(AppError::bad("UsernameOrPasswordError"));
            }
        }
    };
    let _ = st.clear_login_fail(&f.username).await;
    if user.status != 1 {
        crate::routes::api::record_login_fail(&st.pool, "web-console", &platform, &ip, &f.username).await;
        return Err(AppError::bad("UserDisabled"));
    }

    // 2FA：若已启用，必须校验 TOTP 或备用码
    let twofa = sqlx::query_as::<_, (String, bool)>(
        "SELECT secret, enabled FROM user_2fa WHERE user_id = $1",
    )
    .bind(user.id)
    .fetch_optional(&st.pool)
    .await
    .ok()
    .flatten();
    // D7：2FA 强制——开关开启时，未启用 2FA 的用户拒绝 console 登录（逃生门：关闭 REQUIRE_2FA 环境变量重启）
    if st.cfg.require_2fa && !matches!(&twofa, Some((_, true))) {
        return Err(AppError { status: axum::http::StatusCode::UNAUTHORIZED, message: "Need2FASetup".into() });
    }
    if let Some((secret, true)) = twofa {
        let otp = f.otp.trim();
        if otp.is_empty() {
            // 让前端知道要补二次验证码
            return Err(AppError { status: axum::http::StatusCode::UNAUTHORIZED, message: "Need2FA".into() });
        }
        // 先按 TOTP 校验
        let mut ok = crate::totp::verify(&secret, otp);
        // 再按备用码校验（一次性）
        if !ok {
            let hash = crate::token::hash_token(otp);
            let used: Option<i64> = sqlx::query_scalar(
                "UPDATE user_backup_codes SET used = true
                 WHERE user_id = $1 AND code_hash = $2 AND used = false RETURNING id",
            )
            .bind(user.id)
            .bind(&hash)
            .fetch_optional(&st.pool)
            .await
            .ok()
            .flatten();
            ok = used.is_some();
        }
        if !ok {
            // 2FA 失败也计入限速（防暴力尝试 TOTP/备用码）
            let n = st.note_login_fail(&f.username).await;
            tracing::warn!("2FA failed for {} (attempt {})", f.username, n);
            crate::routes::api::record_login_fail(&st.pool, "web-console", &platform, &ip, &f.username).await;
            return Err(AppError::bad("InvalidOtp"));
        }
    }
    let token = crate::routes::sign_jwt(&st.cfg.jwt_key, user.id, 7 * 24 * 3600);
    let exp = chrono::Utc::now().timestamp() + 7 * 24 * 3600;
    let _ = sqlx::query(
        "INSERT INTO user_tokens (user_id, token, expired_at) VALUES ($1,$2,$3)",
    )
    .bind(user.id)
    .bind(&token)
    .bind(exp)
    .execute(&st.pool)
    .await;
    // 管理后台登录也记入登录日志
    {
        let _ = sqlx::query(
            "INSERT INTO login_logs (user_id, client, device_id, uuid, ip, type, platform) VALUES ($1,$2,$3,$4,$5,$6,$7)",
        )
        .bind(user.id)
        .bind("web-console")
        .bind("")
        .bind("")
        .bind(&ip)
        .bind("account")
        .bind(&platform)
        .execute(&st.pool)
        .await;
    }
    Ok(ok(json!({
        "access_token": token,
        "type": "access_token",
        "user": {"id": user.id, "username": user.username, "is_admin": user.is_admin, "must_change_pwd": user.must_change_pwd},
    })))
}

#[derive(Debug, Deserialize)]
pub struct LoginForm {
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    /// 2FA：TOTP 6 位码 或 备用码
    #[serde(default)]
    pub otp: String,
}

async fn logout(State(st): State<AppState>, headers: HeaderMap) -> Json<Value> {
    if let Some(t) = bearer(&headers) {
        let _ = sqlx::query("DELETE FROM user_tokens WHERE token = $1")
            .bind(t)
            .execute(&st.pool)
            .await;
    }
    Json(json!(null))
}

async fn login_options(State(st): State<AppState>) -> Json<Value> {
    // 真实返回：若 OIDC 启用则给出登录入口，否则空数组
    let enabled: Option<bool> = sqlx::query_scalar::<_, bool>(
        "SELECT enabled FROM oidc_config ORDER BY id LIMIT 1",
    )
    .fetch_optional(&st.pool)
    .await
    .ok()
    .flatten();
    if enabled.unwrap_or(false) {
        let issuer: String = sqlx::query_scalar(
            "SELECT issuer FROM oidc_config ORDER BY id LIMIT 1",
        )
        .fetch_one(&st.pool)
        .await
        .unwrap_or_default();
        Json(json!([{"type": "oidc", "name": "OIDC", "issuer": issuer, "login_url": "/api/auth/oidc/login"}]))
    } else {
        Json(json!([]))
    }
}

async fn user_current(State(st): State<AppState>, headers: HeaderMap) -> AResult {
    let u = require(&st, &headers).await?;
    Ok(ok(json!({
        "id": u.id, "username": u.username, "email": u.email, "nickname": u.nickname,
        "avatar": u.avatar, "group_id": u.group_id, "is_admin": u.is_admin, "status": u.status, "role_id": u.role_id, "company_id": u.company_id, "department_id": u.department_id,
    })))
}

async fn change_cur_pwd(State(st): State<AppState>, headers: HeaderMap, Json(f): Json<PwdForm>) -> AResult {
    let u = require(&st, &headers).await?;
    if u.password != f.old_password {
        return Err(AppError::bad("OldPasswordError"));
    }
    sqlx::query("UPDATE users SET password = $1, must_change_pwd = FALSE, updated_at = now() WHERE id = $2")
        .bind(&f.new_password)
        .bind(u.id)
        .execute(&st.pool)
        .await?;
    Ok(ok("success"))
}

#[derive(Debug, Deserialize)]
pub struct PwdForm {
    #[serde(default)]
    pub old_password: String,
    #[serde(default)]
    pub new_password: String,
}

async fn user_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&st.pool)
        .await?;
    let rows = sqlx::query_as::<_, User>("SELECT * FROM users ORDER BY id LIMIT $1 OFFSET $2")
        .bind(s)
        .bind((p - 1) * s)
        .fetch_all(&st.pool)
        .await?;
    let dev_counts: std::collections::HashMap<i64, i64> = sqlx::query(
        "SELECT user_id, count(*) FROM peers GROUP BY user_id",
    )
    .fetch_all(&st.pool)
    .await?
    .into_iter()
    .filter_map(|r| {
        let uid: i64 = r.get("user_id");
        let c: i64 = r.get("count");
        Some((uid, c))
    })
    .collect();
    let list: Vec<Value> = rows
        .iter()
        .map(|u| json!({"id": u.id, "username": u.username, "email": u.email, "nickname": u.nickname,
            "avatar": u.avatar, "group_id": u.group_id, "is_admin": u.is_admin, "status": u.status, "role_id": u.role_id, "company_id": u.company_id, "department_id": u.department_id,
            "remark": u.remark, "created_at": u.created_at, "updated_at": u.updated_at, "devices_count": dev_counts.get(&u.id).copied().unwrap_or(0)}))
        .collect();
    Ok(ok(page(list, total, p, s)))
}

async fn user_detail(State(st): State<AppState>, Path(id): Path<i64>) -> AResult {
    let u = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(&st.pool)
        .await?
        .ok_or_else(|| AppError::not_found("user not found"))?;
    Ok(ok(json!({"id": u.id, "username": u.username, "email": u.email, "nickname": u.nickname,
        "avatar": u.avatar, "group_id": u.group_id, "is_admin": u.is_admin, "status": u.status, "role_id": u.role_id, "company_id": u.company_id, "department_id": u.department_id,
        "remark": u.remark})))
}

#[derive(Debug, Deserialize)]
pub struct UserInput {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub nickname: String,
    #[serde(default)]
    pub group_id: i64,
    #[serde(default)]
    pub is_admin: bool,
    #[serde(default)]
    pub status: i32,
    #[serde(default)]
    pub remark: String,
    #[serde(default)]
    pub role_id: i64,
    #[serde(default)]
    pub company_id: i64,
    #[serde(default)]
    pub department_id: i64,
}

async fn user_create(State(st): State<AppState>, Json(f): Json<UserInput>) -> AResult {
    let status = if f.status == 0 { 1 } else { f.status };
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO users (username, password, email, nickname, group_id, is_admin, status, remark, role_id, company_id, department_id) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11) RETURNING id",
    )
    .bind(&f.username)
    .bind(crate::pwd::hash(&f.password))
    .bind(&f.email)
    .bind(&f.nickname)
    .bind(f.group_id)
    .bind(f.is_admin)
    .bind(status)
    .bind(&f.remark)
    .bind(f.role_id)
    .bind(f.company_id)
    .bind(f.department_id)
    .fetch_one(&st.pool)
    .await?;
    Ok(ok(json!({"id": id})))
}

async fn user_update(State(st): State<AppState>, Json(f): Json<UserInput>) -> AResult {
    // 用户名唯一冲突：先查是否存在同名的其他用户
    if !f.username.trim().is_empty() {
        let dup: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM users WHERE username = $1 AND id <> $2 LIMIT 1",
        )
        .bind(&f.username)
        .bind(f.id)
        .fetch_optional(&st.pool)
        .await?;
        if dup.is_some() {
            return Err(AppError::bad("UsernameExists"));
        }
    }
    let res = sqlx::query(
        "UPDATE users SET username=$1, email=$2, nickname=$3, group_id=$4, is_admin=$5, status=$6, remark=$7, role_id=$8, company_id=$9, department_id=$10, updated_at=now() WHERE id=$11",
    )
    .bind(&f.username)
    .bind(&f.email)
    .bind(&f.nickname)
    .bind(f.group_id)
    .bind(f.is_admin)
    .bind(f.status)
    .bind(&f.remark)
    .bind(f.role_id)
    .bind(f.company_id)
    .bind(f.department_id)
    .bind(f.id)
    .execute(&st.pool)
    .await;
    if let Err(e) = res {
        // DB 唯一约束（并发兜底）
        let msg = e.to_string();
        if msg.contains("duplicate") || msg.contains("unique") {
            return Err(AppError::bad("UsernameExists"));
        }
        return Err(e.into());
    }
    Ok(ok("success"))
}

async fn user_delete(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    sqlx::query("DELETE FROM users WHERE id = $1").bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

#[derive(Debug, Deserialize)]
pub struct IdForm {
    #[serde(default)]
    pub id: i64,
}

async fn user_change_pwd(State(st): State<AppState>, Json(f): Json<ChangePwdForm>) -> AResult {
    sqlx::query("UPDATE users SET password = $1, updated_at = now() WHERE id = $2")
        .bind(crate::pwd::hash(&f.password))
        .bind(f.id)
        .execute(&st.pool)
        .await?;
    Ok(ok("success"))
}

#[derive(Debug, Deserialize)]
pub struct ChangePwdForm {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub password: String,
}

// group
async fn group_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM groups").fetch_one(&st.pool).await?;
    let rows = sqlx::query_as::<_, Group>("SELECT * FROM groups ORDER BY id LIMIT $1 OFFSET $2")
        .bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?;
    Ok(ok(page(rows, total, p, s)))
}

async fn group_detail(State(st): State<AppState>, Path(id): Path<i64>) -> AResult {
    let g = sqlx::query_as::<_, Group>("SELECT * FROM groups WHERE id = $1")
        .bind(id).fetch_optional(&st.pool).await?
        .ok_or_else(|| AppError::not_found("group not found"))?;
    Ok(ok(g))
}

#[derive(Debug, Deserialize)]
pub struct GroupInput {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default, rename = "type")]
    pub group_type: i32,
}

async fn group_create(State(st): State<AppState>, Json(f): Json<GroupInput>) -> AResult {
    let t = if f.group_type == 0 { 1 } else { f.group_type };
    let id: i64 = sqlx::query_scalar("INSERT INTO groups (name, type) VALUES ($1,$2) RETURNING id")
        .bind(&f.name).bind(t).fetch_one(&st.pool).await?;
    Ok(ok(json!({"id": id})))
}

async fn group_update(State(st): State<AppState>, Json(f): Json<GroupInput>) -> AResult {
    sqlx::query("UPDATE groups SET name=$1, type=$2, updated_at=now() WHERE id=$3")
        .bind(&f.name).bind(f.group_type).bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

async fn group_delete(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    sqlx::query("DELETE FROM groups WHERE id = $1").bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

// device group
async fn dg_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM device_groups").fetch_one(&st.pool).await?;
    let rows = sqlx::query_as::<_, DeviceGroup>("SELECT * FROM device_groups ORDER BY id LIMIT $1 OFFSET $2")
        .bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?;
    Ok(ok(page(rows, total, p, s)))
}

async fn dg_detail(State(st): State<AppState>, Path(id): Path<i64>) -> AResult {
    let g = sqlx::query_as::<_, DeviceGroup>("SELECT * FROM device_groups WHERE id = $1")
        .bind(id).fetch_optional(&st.pool).await?
        .ok_or_else(|| AppError::not_found("not found"))?;
    Ok(ok(g))
}

async fn dg_create(State(st): State<AppState>, Json(f): Json<GroupInput>) -> AResult {
    let id: i64 = sqlx::query_scalar("INSERT INTO device_groups (name) VALUES ($1) RETURNING id")
        .bind(&f.name).fetch_one(&st.pool).await?;
    Ok(ok(json!({"id": id})))
}

async fn dg_update(State(st): State<AppState>, Json(f): Json<GroupInput>) -> AResult {
    sqlx::query("UPDATE device_groups SET name=$1, updated_at=now() WHERE id=$2")
        .bind(&f.name).bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

async fn dg_delete(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    sqlx::query("DELETE FROM device_groups WHERE id = $1").bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

// peers
async fn peer_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM peers").fetch_one(&st.pool).await?;
    let rows = sqlx::query_as::<_, Peer>("SELECT * FROM peers ORDER BY row_id LIMIT $1 OFFSET $2")
        .bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?;
    Ok(ok(page(rows, total, p, s)))
}

async fn peer_detail(State(st): State<AppState>, Path(id): Path<String>) -> AResult {
    let row = sqlx::query_as::<_, Peer>("SELECT * FROM peers WHERE id = $1 OR row_id = $2 LIMIT 1")
        .bind(&id)
        .bind(id.parse::<i64>().unwrap_or(0))
        .fetch_optional(&st.pool).await?
        .ok_or_else(|| AppError::not_found("peer not found"))?;
    Ok(ok(row))
}

#[derive(Debug, Deserialize)]
pub struct PeerInput {
    #[serde(default)]
    pub row_id: i64,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub alias: String,
    #[serde(default)]
    pub group_id: i64,
    #[serde(default)]
    pub user_id: i64,
}

async fn peer_create(State(st): State<AppState>, Json(f): Json<PeerInput>) -> AResult {
    let id: i64 = sqlx::query_scalar("INSERT INTO peers (id, alias, group_id, user_id) VALUES ($1,$2,$3,$4) RETURNING row_id")
        .bind(&f.id).bind(&f.alias).bind(f.group_id).bind(f.user_id).fetch_one(&st.pool).await?;
    Ok(ok(json!({"row_id": id})))
}

async fn peer_update(State(st): State<AppState>, Json(f): Json<PeerInput>) -> AResult {
    sqlx::query("UPDATE peers SET alias=$1, group_id=$2, user_id=$3, updated_at=now() WHERE id=$4 OR row_id=$5")
        .bind(&f.alias).bind(f.group_id).bind(f.user_id).bind(&f.id).bind(f.row_id).execute(&st.pool).await?;
    Ok(ok("success"))
}

async fn peer_delete(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    sqlx::query("DELETE FROM peers WHERE row_id = $1").bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

async fn peer_batch_delete(State(st): State<AppState>, Json(f): Json<IdsForm>) -> AResult {
    for id in &f.ids {
        sqlx::query("DELETE FROM peers WHERE row_id = $1").bind(id).execute(&st.pool).await?;
    }
    Ok(ok("success"))
}

#[derive(Debug, Deserialize)]
pub struct IdsForm {
    #[serde(default)]
    pub ids: Vec<i64>,
}

async fn peer_simple_data() -> Json<Value> {
    ok(json!([]))
}

// tags
async fn tag_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM tags").fetch_one(&st.pool).await?;
    let rows = sqlx::query_as::<_, Tag>("SELECT * FROM tags ORDER BY id LIMIT $1 OFFSET $2")
        .bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?;
    Ok(ok(page(rows, total, p, s)))
}

async fn tag_detail(State(st): State<AppState>, Path(id): Path<i64>) -> AResult {
    let t = sqlx::query_as::<_, Tag>("SELECT * FROM tags WHERE id = $1")
        .bind(id).fetch_optional(&st.pool).await?
        .ok_or_else(|| AppError::not_found("tag not found"))?;
    Ok(ok(t))
}

#[derive(Debug, Deserialize)]
pub struct TagInput {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: i64,
    #[serde(default)]
    pub user_id: i64,
    #[serde(default)]
    pub collection_id: i64,
}

async fn tag_create(State(st): State<AppState>, Json(f): Json<TagInput>) -> AResult {
    let id: i64 = sqlx::query_scalar("INSERT INTO tags (name, color, user_id, collection_id) VALUES ($1,$2,$3,$4) RETURNING id")
        .bind(&f.name).bind(f.color).bind(f.user_id).bind(f.collection_id).fetch_one(&st.pool).await?;
    Ok(ok(json!({"id": id})))
}

async fn tag_update(State(st): State<AppState>, Json(f): Json<TagInput>) -> AResult {
    sqlx::query("UPDATE tags SET name=$1, color=$2, updated_at=now() WHERE id=$3")
        .bind(&f.name).bind(f.color).bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

async fn tag_delete(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    sqlx::query("DELETE FROM tags WHERE id = $1").bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

// address book
async fn ab_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM address_books").fetch_one(&st.pool).await?;
    let rows = sqlx::query_as::<_, AddressBook>("SELECT * FROM address_books ORDER BY row_id LIMIT $1 OFFSET $2")
        .bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?;
    // 与 /api/ab/peers 一致：peers 表回填 hostname/platform/username + 120s 实时在线
    let filled = crate::routes::api::build_ab_peers(&st, &rows).await;
    Ok(ok(page(filled, total, p, s)))
}

#[derive(Debug, Deserialize)]
pub struct AbAdminInput {
    #[serde(default)]
    pub row_id: i64,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub hostname: String,
    #[serde(default)]
    pub alias: String,
    #[serde(default)]
    pub tags: String,
    #[serde(default)]
    pub user_id: i64,
    #[serde(default)]
    pub collection_id: i64,
}

async fn ab_create(State(st): State<AppState>, Json(f): Json<AbAdminInput>) -> AResult {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO address_books (id, username, hostname, alias, tags, user_id, collection_id) VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING row_id",
    )
    .bind(&f.id).bind(&f.username).bind(&f.hostname).bind(&f.alias).bind(&f.tags).bind(f.user_id).bind(f.collection_id)
    .fetch_one(&st.pool).await?;
    Ok(ok(json!({"row_id": id})))
}

async fn ab_update(State(st): State<AppState>, Json(f): Json<AbAdminInput>) -> AResult {
    sqlx::query("UPDATE address_books SET username=$1, hostname=$2, alias=$3, tags=$4, user_id=$5, updated_at=now() WHERE row_id=$6")
        .bind(&f.username).bind(&f.hostname).bind(&f.alias).bind(&f.tags).bind(f.user_id).bind(f.row_id).execute(&st.pool).await?;
    Ok(ok("success"))
}

async fn ab_delete(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    sqlx::query("DELETE FROM address_books WHERE row_id = $1").bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

// audit
async fn audit_conn_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let risk: i64 = q.get("risk_level").and_then(|v| v.parse().ok()).unwrap_or(-1);
    let kw = q.get("keyword").cloned().unwrap_or_default();
    let has_risk = risk >= 0;
    let has_kw = !kw.is_empty();
    let like = format!("%{}%", kw);

    let total: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit_conns
         WHERE ($1::bool = false OR risk_level = $2)
           AND ($3::bool = false OR peer_id ILIKE $4 OR from_peer ILIKE $4 OR from_name ILIKE $4 OR remark ILIKE $4)",
    )
    .bind(has_risk)
    .bind(risk as i16)
    .bind(has_kw)
    .bind(&like)
    .fetch_one(&st.pool)
    .await?;

    let rows = sqlx::query(
        "SELECT a.*,
                p1.hostname AS peer_hostname, COALESCE(NULLIF(p1.alias, ''), p1.hostname) AS peer_alias,
                COALESCE(pu.username, (SELECT u2.username FROM peer_permissions pp2 JOIN users u2 ON u2.id = pp2.user_id WHERE pp2.peer_id::text = p1.id::text AND pp2.permission > 0 ORDER BY pp2.permission DESC, pp2.user_id LIMIT 1)) AS peer_owner,
                p2.hostname AS from_hostname, COALESCE(NULLIF(p2.alias, ''), p2.hostname) AS from_alias,
                COALESCE(fu.username, (SELECT u3.username FROM peer_permissions pp3 JOIN users u3 ON u3.id = pp3.user_id WHERE pp3.peer_id::text = p2.id::text AND pp3.permission > 0 ORDER BY pp3.permission DESC, pp3.user_id LIMIT 1)) AS from_owner
         FROM audit_conns a
         LEFT JOIN peers p1 ON p1.id = a.peer_id
         LEFT JOIN users pu ON pu.id = p1.user_id
         LEFT JOIN peers p2 ON p2.id = a.from_peer
         LEFT JOIN users fu ON fu.id = p2.user_id
         WHERE ($1::bool = false OR a.risk_level = $2)
           AND ($3::bool = false OR a.peer_id ILIKE $4 OR a.from_peer ILIKE $4 OR a.from_name ILIKE $4 OR a.remark ILIKE $4)
         ORDER BY a.id DESC LIMIT $5 OFFSET $6",
    )
    .bind(has_risk)
    .bind(risk as i16)
    .bind(has_kw)
    .bind(&like)
    .bind(s)
    .bind((p - 1) * s)
    .fetch_all(&st.pool)
    .await?;
    let list: Vec<Value> = rows.iter().map(|r| json!({
        "id": r.get::<i64, _>("id"),
        "action": r.get::<String, _>("action"),
        "conn_id": r.get::<i64, _>("conn_id"),
        "peer_id": r.get::<String, _>("peer_id"),
        "from_peer": r.get::<String, _>("from_peer"),
        "from_name": r.get::<String, _>("from_name"),
        "ip": r.get::<String, _>("ip"),
        "session_id": r.get::<String, _>("session_id"),
        "type": r.get::<i32, _>("type"),
        "uuid": r.get::<String, _>("uuid"),
        "close_time": r.get::<i64, _>("close_time"),
        "risk_level": r.get::<i16, _>("risk_level"),
        "risk_reason": r.get::<String, _>("risk_reason"),
        "remark": r.get::<String, _>("remark"),
        "created_at": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at"),
        "peer_hostname": r.get::<Option<String>, _>("peer_hostname").unwrap_or_default(),
        "peer_alias": r.get::<Option<String>, _>("peer_alias").unwrap_or_default(),
        "peer_owner": r.get::<Option<String>, _>("peer_owner").unwrap_or_default(),
        "from_hostname": r.get::<Option<String>, _>("from_hostname").unwrap_or_default(),
        "from_alias": r.get::<Option<String>, _>("from_alias").unwrap_or_default(),
        "from_owner": r.get::<Option<String>, _>("from_owner").unwrap_or_default(),
        "duration": if r.get::<i64, _>("close_time") > 0 {
            (r.get::<chrono::DateTime<chrono::Utc>, _>("created_at").timestamp() - r.get::<i64, _>("close_time")).abs()
        } else { 0i64 },
    })).collect();
    Ok(ok(page(list, total, p, s)))
}

#[allow(dead_code)]
async fn audit_conn_delete(State(_st): State<AppState>, Json(_f): Json<IdForm>) -> AResult {
    Err(AppError::forbidden("AuditDeleteDisabled"))
}

async fn audit_file_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM audit_files").fetch_one(&st.pool).await?;
    let rows = sqlx::query(
        "SELECT f.*, p.hostname AS from_hostname, COALESCE(NULLIF(p.alias, ''), p.hostname) AS from_alias,
                COALESCE(pu.username, (SELECT u2.username FROM peer_permissions pp JOIN users u2 ON u2.id = pp.user_id WHERE pp.peer_id::text = p.id::text AND pp.permission > 0 ORDER BY pp.permission DESC, pp.user_id LIMIT 1)) AS from_owner
         FROM audit_files f
         LEFT JOIN peers p ON p.id = f.from_peer
         LEFT JOIN users pu ON pu.id = p.user_id
         ORDER BY f.id DESC LIMIT $1 OFFSET $2",
    )
    .bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?;
    let list: Vec<Value> = rows.iter().map(|r| json!({
        "id": r.get::<i64, _>("id"),
        "from_peer": r.get::<String, _>("from_peer"),
        "info": r.get::<String, _>("info"),
        "is_file": r.get::<bool, _>("is_file"),
        "created_at": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at"),
        "from_hostname": r.get::<Option<String>, _>("from_hostname").unwrap_or_default(),
        "from_alias": r.get::<Option<String>, _>("from_alias").unwrap_or_default(),
        "from_owner": r.get::<Option<String>, _>("from_owner").unwrap_or_default(),
    })).collect();
    Ok(ok(page(list, total, p, s)))
}

#[allow(dead_code)]
async fn audit_file_delete(State(_st): State<AppState>, Json(_f): Json<IdForm>) -> AResult {
    Err(AppError::forbidden("AuditDeleteDisabled"))
}

async fn login_log_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let client_f = q.get("client").cloned().unwrap_or_default();
    let exclude_f = q.get("exclude_client").cloned().unwrap_or_default();
    let (filter_sql, filter_val): (&str, String) = if !client_f.is_empty() {
        ("WHERE client = $1", client_f)
    } else if !exclude_f.is_empty() {
        ("WHERE client <> $1", exclude_f)
    } else {
        ("", String::new())
    };
    let total: i64 = if filter_val.is_empty() {
        sqlx::query_scalar("SELECT count(*) FROM login_logs").fetch_one(&st.pool).await?
    } else {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM login_logs {}", filter_sql)))
            .bind(&filter_val).fetch_one(&st.pool).await?
    };
    let rows = if filter_val.is_empty() {
        sqlx::query(
            "SELECT l.*, u.username FROM login_logs l LEFT JOIN users u ON u.id = l.user_id ORDER BY l.id DESC LIMIT $1 OFFSET $2")
            .bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?
    } else {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT l.*, u.username FROM login_logs l LEFT JOIN users u ON u.id = l.user_id {} ORDER BY l.id DESC LIMIT $2 OFFSET $3",
            filter_sql
        )))
        .bind(&filter_val).bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?
    };
    let list: Vec<Value> = rows.iter().map(|r| json!({
        "id": r.get::<i64, _>("id"),
        "user_id": r.get::<i64, _>("user_id"),
        "username": r.get::<Option<String>, _>("username").unwrap_or_default(),
        "client": r.get::<String, _>("client"),
        "device_id": r.get::<String, _>("device_id"),
        "uuid": r.get::<String, _>("uuid"),
        "ip": r.get::<String, _>("ip"),
        "log_type": r.get::<String, _>("type"),
        "platform": r.get::<String, _>("platform"),
        "user_token_id": r.get::<i64, _>("user_token_id"),
        "is_deleted": r.get::<i16, _>("is_deleted"),
        "created_at": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at"),
        "updated_at": r.get::<chrono::DateTime<chrono::Utc>, _>("updated_at"),
    })).collect();
    Ok(ok(page(list, total, p, s)))
}

#[allow(dead_code)]
async fn login_log_delete(State(_st): State<AppState>, Json(_f): Json<IdForm>) -> AResult {
    Err(AppError::forbidden("AuditDeleteDisabled"))
}

async fn user_token_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM user_tokens").fetch_one(&st.pool).await?;
    let rows = sqlx::query_as::<_, UserToken>("SELECT * FROM user_tokens ORDER BY id DESC LIMIT $1 OFFSET $2")
        .bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?;
    Ok(ok(page(rows, total, p, s)))
}

async fn user_token_delete(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    sqlx::query("DELETE FROM user_tokens WHERE id = $1").bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

async fn share_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM share_records").fetch_one(&st.pool).await?;
    let rows = sqlx::query_as::<_, ShareRecord>("SELECT * FROM share_records ORDER BY id DESC LIMIT $1 OFFSET $2")
        .bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?;
    Ok(ok(page(rows, total, p, s)))
}

async fn share_delete(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    sqlx::query("DELETE FROM share_records WHERE id = $1").bind(f.id).execute(&st.pool).await?;
    Ok(ok("success"))
}

async fn config_admin() -> Json<Value> {
    ok(json!({"title": "ZephDesk API Admin"}))
}

async fn config_server(State(st): State<AppState>) -> Json<Value> {
    let key = hbbs_public_key().await;
    ok(json!({"id_server": st.cfg.id_server, "relay_server": st.cfg.relay_server, "api_server": st.cfg.api_server, "key": key}))
}

async fn config_app(State(st): State<AppState>) -> Json<Value> {
    ok(json!({"web_client": st.cfg.web_client, "register": false}))
}

async fn cmd_list(State(st): State<AppState>) -> AResult {
    let rows = sqlx::query_as::<_, DbCmd>("SELECT * FROM server_cmds ORDER BY id")
        .fetch_all(&st.pool).await?;
    Ok(ok(json!({"list": rows, "total": rows.len()})))
}

#[derive(Debug, serde::Serialize, serde::Deserialize, sqlx::FromRow)]
pub struct DbCmd {
    pub id: i64,
    pub cmd: String,
    pub alias: String,
    pub option: String,
    pub explain: String,
    pub target: String,
}

async fn send_cmd(State(st): State<AppState>, Json(f): Json<SendCmdForm>) -> AResult {
    // D8：配置下发默认关闭（CONFIG_PUSH_ENABLED=1 才可用）
    if !st.cfg.config_push_enabled {
        return Err(AppError::forbidden("ConfigPushDisabled"));
    }
    // 通过 hbbs/hbbr 的 stdio 命令接口不易直达；先记录，返回成功
    tracing::info!("send cmd: target={} cmd={} option={}", f.target, f.cmd, f.option);
    // 这里后面可以接 hbbs 的 tcp admin 端口（21115/21117）
    Ok(ok("success"))
}

#[derive(Debug, Deserialize)]
pub struct SendCmdForm {
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub cmd: String,
    #[serde(default)]
    pub option: String,
}

#[derive(Debug, Deserialize)]
pub struct ApiTokenCreateForm {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub expires_days: i64, // 0 = 永不过期
    #[serde(default)]
    pub scopes: Vec<String>,
}

async fn api_token_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, sz) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM api_tokens")
        .fetch_one(&st.pool)
        .await?;
    let rows = sqlx::query_as::<_, ApiToken>(
        "SELECT * FROM api_tokens ORDER BY id DESC LIMIT $1 OFFSET $2",
    )
    .bind(sz)
    .bind((p - 1) * sz)
    .fetch_all(&st.pool)
    .await?;
    let list: Vec<Value> = rows
        .iter()
        .map(|t| {
            json!({
                "id": t.id, "name": t.name, "token_prefix": t.token_prefix,
                "user_id": t.user_id, "scopes": t.scopes, "expires_at": t.expires_at,
                "last_used_at": t.last_used_at, "last_used_ip": t.last_used_ip,
                "enabled": t.enabled, "created_at": t.created_at,
            })
        })
        .collect();
    Ok(ok(page(list, total, p, sz)))
}

async fn api_token_create(State(st): State<AppState>, headers: HeaderMap, Json(f): Json<ApiTokenCreateForm>) -> AResult {
    let uid = current_uid(&st, &headers).await.unwrap_or(0);
    if f.name.trim().is_empty() {
        return Err(AppError::bad("NameRequired"));
    }
    let (plain, prefix, hash) = crate::token::generate_token();
    let expires_at = if f.expires_days > 0 {
        chrono::Utc::now().timestamp() + f.expires_days * 86400
    } else {
        0
    };
    let scopes = if f.scopes.is_empty() {
        json!(["admin"]).to_string()
    } else {
        json!(f.scopes).to_string()
    };
    let row = sqlx::query_as::<_, ApiToken>(
        "INSERT INTO api_tokens (name, token_prefix, token_hash, scopes, expires_at, enabled, user_id)
         VALUES ($1,$2,$3,$4,$5,true,$6) RETURNING *",
    )
    .bind(&f.name)
    .bind(&prefix)
    .bind(&hash)
    .bind(&scopes)
    .bind(expires_at)
    .bind(uid)
    .fetch_one(&st.pool)
    .await?;
    Ok(ok(json!({
        "id": row.id, "name": row.name, "token_prefix": prefix,
        "token": plain,                       // 明文只返回这一次
        "expires_at": row.expires_at,
        "scopes": row.scopes,
    })))
}

#[derive(Debug, Deserialize)]
pub struct ApiTokenIdForm {
    #[serde(default)]
    pub id: i64,
}

async fn api_token_delete(State(st): State<AppState>, Json(f): Json<ApiTokenIdForm>) -> AResult {
    let n = sqlx::query("DELETE FROM api_tokens WHERE id = $1")
        .bind(f.id)
        .execute(&st.pool)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(AppError::not_found("token not found"));
    }
    Ok(ok("success"))
}

async fn api_token_toggle(State(st): State<AppState>, Json(f): Json<ApiTokenIdForm>) -> AResult {
    let row = sqlx::query_as::<_, ApiToken>(
        "UPDATE api_tokens SET enabled = NOT enabled, updated_at = now()
         WHERE id = $1 RETURNING *",
    )
    .bind(f.id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::not_found("token not found"))?;
    Ok(ok(json!({"id": row.id, "enabled": row.enabled})))
}

#[derive(Debug, Deserialize)]
pub struct AuditRemarkForm {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub remark: String,
}

async fn audit_conn_remark(State(st): State<AppState>, Json(f): Json<AuditRemarkForm>) -> AResult {
    let n = sqlx::query(
        "UPDATE audit_conns SET remark = $1, updated_at = now() WHERE id = $2",
    )
    .bind(&f.remark)
    .bind(f.id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::not_found("audit conn not found"));
    }
    Ok(ok("success"))
}

#[derive(Debug, Deserialize)]
pub struct AuditCloseForm {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub conn_id: i64,
    #[serde(default)]
    pub session_id: String,
}

/// 断开正在运行的连接：写 close_time + 记录控制台日志 + 通过 cmd 通道下发（当前记录即可）
async fn audit_conn_close(State(st): State<AppState>, headers: HeaderMap, Json(f): Json<AuditCloseForm>) -> AResult {
    let now = chrono::Utc::now().timestamp();
    let row = sqlx::query_as::<_, AuditConn>(
        "UPDATE audit_conns SET close_time = $1, updated_at = now() WHERE id = $2 RETURNING *",
    )
    .bind(now)
    .bind(f.id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::not_found("audit conn not found"))?;

    // 控制台日志
    let uid = current_uid(&st, &headers).await.unwrap_or(0);
    let _ = sqlx::query(
        "INSERT INTO audit_consoles (user_id, action, detail, ip) VALUES ($1,$2,$3,$4)",
    )
    .bind(uid)
    .bind("disconnect")
    .bind(format!("close conn id={} peer={} session={}", row.id, row.peer_id, row.session_id))
    .bind(&row.ip)
    .execute(&st.pool)
    .await;

    Ok(ok(json!({"id": row.id, "close_time": now})))
}

#[derive(Debug, Deserialize)]
pub struct AuditConsoleForm {
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub ip: String,
}

async fn audit_console_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM audit_consoles")
        .fetch_one(&st.pool)
        .await?;
    let rows = sqlx::query_as::<_, AuditConsole>(
        "SELECT * FROM audit_consoles ORDER BY id DESC LIMIT $1 OFFSET $2",
    )
    .bind(s)
    .bind((p - 1) * s)
    .fetch_all(&st.pool)
    .await?;
    Ok(ok(page(rows, total, p, s)))
}

async fn audit_console_add(State(st): State<AppState>, headers: HeaderMap, Json(f): Json<AuditConsoleForm>) -> AResult {
    let uid = current_uid(&st, &headers).await.unwrap_or(0);
    sqlx::query(
        "INSERT INTO audit_consoles (user_id, action, detail, ip) VALUES ($1,$2,$3,$4)",
    )
    .bind(uid)
    .bind(&f.action)
    .bind(&f.detail)
    .bind(&f.ip)
    .execute(&st.pool)
    .await?;
    Ok(ok("success"))
}

async fn audit_console_delete(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    sqlx::query("DELETE FROM audit_consoles WHERE id = $1")
        .bind(f.id)
        .execute(&st.pool)
        .await?;
    Ok(ok("success"))
}

async fn risk_rule_list(State(st): State<AppState>) -> AResult {
    let rows = sqlx::query_as::<_, RiskRule>("SELECT * FROM risk_rules ORDER BY id")
        .fetch_all(&st.pool)
        .await?;
    Ok(ok(json!(rows)))
}

#[derive(Debug, Deserialize)]
pub struct RiskRuleForm {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub rule_type: String,
    #[serde(default)]
    pub threshold: i64,
    #[serde(default)]
    pub window_sec: i64,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub remark: String,
}

async fn risk_rule_update(State(st): State<AppState>, Json(f): Json<RiskRuleForm>) -> AResult {
    if f.rule_type.trim().is_empty() {
        return Err(AppError::bad("RuleTypeRequired"));
    }
    let row = sqlx::query_as::<_, RiskRule>(
        "INSERT INTO risk_rules (rule_type, threshold, window_sec, enabled, remark)
         VALUES ($1,$2,$3,$4,$5)
         ON CONFLICT (rule_type) DO UPDATE SET
            threshold = EXCLUDED.threshold,
            window_sec = EXCLUDED.window_sec,
            enabled = EXCLUDED.enabled,
            remark = EXCLUDED.remark,
            updated_at = now()
         RETURNING *",
    )
    .bind(&f.rule_type)
    .bind(f.threshold)
    .bind(if f.window_sec <= 0 { 60 } else { f.window_sec })
    .bind(f.enabled)
    .bind(&f.remark)
    .fetch_one(&st.pool)
    .await?;
    Ok(ok(json!(row)))
}

async fn risk_rule_delete(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    sqlx::query("DELETE FROM risk_rules WHERE id = $1")
        .bind(f.id)
        .execute(&st.pool)
        .await?;
    Ok(ok("success"))
}

/// 从 Bearer 头拿当前登录用户 id（JWT 或 user_tokens），拿不到返回 None
async fn current_uid(st: &AppState, headers: &HeaderMap) -> Option<i64> {
    let token = bearer(headers)?;
    if let Ok(uid) = crate::routes::verify_jwt(st, &token) {
        if uid > 0 {
            return Some(uid);
        }
    }
    let ut = sqlx::query_scalar::<_, i64>(
        "SELECT user_id FROM user_tokens WHERE token = $1 LIMIT 1",
    )
    .bind(&token)
    .fetch_optional(&st.pool)
    .await
    .ok()
    .flatten()?;
    Some(ut)
}

async fn peer_permission_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let peer = q.get("peer_id").cloned().unwrap_or_default();
    let has_peer = !peer.is_empty();
    let total: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM peer_permissions WHERE ($1::bool = false OR peer_id = $2)",
    )
    .bind(has_peer)
    .bind(&peer)
    .fetch_one(&st.pool)
    .await?;
    let rows = sqlx::query_as::<_, PeerPermission>(
        "SELECT * FROM peer_permissions WHERE ($1::bool = false OR peer_id = $2)
         ORDER BY id DESC LIMIT $3 OFFSET $4",
    )
    .bind(has_peer)
    .bind(&peer)
    .bind(s)
    .bind((p - 1) * s)
    .fetch_all(&st.pool)
    .await?;
    Ok(ok(page(rows, total, p, s)))
}

#[derive(Debug, Deserialize)]
pub struct PeerPermissionForm {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub peer_id: String,
    #[serde(default)]
    pub user_id: i64,
    #[serde(default)]
    pub group_id: i64,
    #[serde(default)]
    pub device_group_id: i64,
    #[serde(default)]
    pub permission: i16,
    #[serde(default)]
    pub remark: String,
}

async fn peer_permission_assign(State(st): State<AppState>, Json(f): Json<PeerPermissionForm>) -> AResult {
    if f.peer_id.trim().is_empty() {
        return Err(AppError::bad("PeerIdRequired"));
    }
    if f.user_id == 0 && f.group_id == 0 && f.device_group_id == 0 {
        return Err(AppError::bad("TargetRequired"));
    }
    let perm = if f.permission < 0 { 0 } else if f.permission > 3 { 3 } else { f.permission };
    // 依赖唯一索引 uniq_peer_permissions_target 做并发安全的 upsert
    let row = sqlx::query_as::<_, PeerPermission>(
        "INSERT INTO peer_permissions (peer_id, user_id, group_id, device_group_id, permission, remark)
         VALUES ($1,$2,$3,$4,$5,$6)
         ON CONFLICT (peer_id, user_id, group_id, device_group_id)
         DO UPDATE SET permission = EXCLUDED.permission, remark = EXCLUDED.remark, updated_at = now()
         RETURNING *",
    )
    .bind(&f.peer_id)
    .bind(f.user_id)
    .bind(f.group_id)
    .bind(f.device_group_id)
    .bind(perm)
    .bind(&f.remark)
    .fetch_one(&st.pool)
    .await?;
    Ok(ok(json!(row)))
}

async fn peer_permission_revoke(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    let n = sqlx::query("DELETE FROM peer_permissions WHERE id = $1")
        .bind(f.id)
        .execute(&st.pool)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(AppError::not_found("permission not found"));
    }
    Ok(ok("success"))
}

async fn access_control_rules_get(State(st): State<AppState>) -> AResult {
    let rows = sqlx::query_as::<_, AccessControlRule>(
        "SELECT * FROM access_control_rules ORDER BY id",
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ok(json!(rows)))
}

#[derive(Debug, Deserialize)]
pub struct AccessRuleForm {
    #[serde(default)]
    pub rule_key: String,
    #[serde(default)]
    pub rule_value: String,
}

async fn access_control_rules_set(State(st): State<AppState>, Json(f): Json<AccessRuleForm>) -> AResult {
    if f.rule_key.trim().is_empty() {
        return Err(AppError::bad("RuleKeyRequired"));
    }
    let row = sqlx::query_as::<_, AccessControlRule>(
        "INSERT INTO access_control_rules (rule_key, rule_value) VALUES ($1,$2)
         ON CONFLICT (rule_key) DO UPDATE SET rule_value = EXCLUDED.rule_value, updated_at = now()
         RETURNING *",
    )
    .bind(&f.rule_key)
    .bind(&f.rule_value)
    .fetch_one(&st.pool)
    .await?;
    Ok(ok(json!(row)))
}

#[derive(Debug, Deserialize)]
pub struct AccessCheckForm {
    #[serde(default)]
    pub peer_id: String,
    #[serde(default)]
    pub user_id: i64,
}

async fn access_control_check(State(st): State<AppState>, Json(f): Json<AccessCheckForm>) -> AResult {
    let perm = check_peer_access(&st, &f.peer_id, f.user_id).await;
    Ok(ok(json!({"peer_id": f.peer_id, "user_id": f.user_id, "permission": perm})))
}

/// 访问判定：用户级 > 用户组 > 设备组 > 全局默认
/// 优先级从 3 到 1 依次匹配，命中返回 permission；否则查全局规则
pub async fn check_peer_access(st: &AppState, peer_id: &str, user_id: i64) -> i16 {
    // 取用户所在组
    let group_id: i64 = sqlx::query_scalar("SELECT group_id FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(&st.pool)
        .await
        .ok()
        .flatten()
        .unwrap_or(0);
    // 取设备所在设备组
    let dg_id: i64 = sqlx::query_scalar("SELECT group_id FROM peers WHERE id = $1 LIMIT 1")
        .bind(peer_id)
        .fetch_optional(&st.pool)
        .await
        .ok()
        .flatten()
        .unwrap_or(0);

    // 1) 用户级
    if let Some(p) = sqlx::query_scalar::<_, i16>(
        "SELECT permission FROM peer_permissions WHERE peer_id = $1 AND user_id = $2 LIMIT 1",
    )
    .bind(peer_id)
    .bind(user_id)
    .fetch_optional(&st.pool)
    .await
    .ok()
    .flatten()
    {
        return p;
    }
    // 2) 用户组
    if group_id > 0 {
        if let Some(p) = sqlx::query_scalar::<_, i16>(
            "SELECT permission FROM peer_permissions WHERE peer_id = $1 AND group_id = $2 LIMIT 1",
        )
        .bind(peer_id)
        .bind(group_id)
        .fetch_optional(&st.pool)
        .await
        .ok()
        .flatten()
        {
            return p;
        }
    }
    // 3) 设备组
    if dg_id > 0 {
        if let Some(p) = sqlx::query_scalar::<_, i16>(
            "SELECT permission FROM peer_permissions WHERE peer_id = $1 AND device_group_id = $2 LIMIT 1",
        )
        .bind(peer_id)
        .bind(dg_id)
        .fetch_optional(&st.pool)
        .await
        .ok()
        .flatten()
        {
            return p;
        }
    }
    // 4) 全局默认：allow_unassigned（未分配设备是否允许访问），默认关闭
    let allow: Option<String> = sqlx::query_scalar(
        "SELECT rule_value FROM access_control_rules WHERE rule_key = 'allow_unassigned'",
    )
    .fetch_optional(&st.pool)
    .await
    .ok()
    .flatten();
    if allow.as_deref() == Some("true") {
        2
    } else {
        0
    }
}

async fn strategy_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM strategies")
        .fetch_one(&st.pool)
        .await?;
    let rows = sqlx::query_as::<_, Strategy>(
        "SELECT * FROM strategies ORDER BY id DESC LIMIT $1 OFFSET $2",
    )
    .bind(s)
    .bind((p - 1) * s)
    .fetch_all(&st.pool)
    .await?;
    Ok(ok(page(rows, total, p, s)))
}

#[derive(Debug, Deserialize)]
pub struct StrategyForm {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub remark: String,
}

async fn strategy_create(State(st): State<AppState>, Json(f): Json<StrategyForm>) -> AResult {
    if f.name.trim().is_empty() {
        return Err(AppError::bad("NameRequired"));
    }
    let content = if f.content.trim().is_empty() { "{}".to_string() } else { f.content };
    match serde_json::from_str::<serde_json::Value>(&content) {
        Ok(v) if v.is_object() => {}
        _ => return Err(AppError::bad("InvalidJson")),
    }
    let row = sqlx::query_as::<_, Strategy>(
        "INSERT INTO strategies (name, content, remark) VALUES ($1,$2,$3) RETURNING *",
    )
    .bind(&f.name)
    .bind(&content)
    .bind(&f.remark)
    .fetch_one(&st.pool)
    .await?;
    Ok(ok(json!(row)))
}

async fn strategy_update(State(st): State<AppState>, Json(f): Json<StrategyForm>) -> AResult {
    if f.id <= 0 {
        return Err(AppError::bad("IdRequired"));
    }
    if f.name.trim().is_empty() {
        return Err(AppError::bad("NameRequired"));
    }
    let content = if f.content.trim().is_empty() { "{}".to_string() } else { f.content };
    match serde_json::from_str::<serde_json::Value>(&content) {
        Ok(v) if v.is_object() => {}
        _ => return Err(AppError::bad("InvalidJson")),
    }
    let row = sqlx::query_as::<_, Strategy>(
        "UPDATE strategies SET name=$1, content=$2, remark=$3, updated_at=now() WHERE id=$4 RETURNING *",
    )
    .bind(&f.name)
    .bind(&content)
    .bind(&f.remark)
    .bind(f.id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::not_found("strategy not found"))?;
    Ok(ok(json!(row)))
}

async fn strategy_delete(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    let n = sqlx::query("DELETE FROM strategies WHERE id = $1")
        .bind(f.id)
        .execute(&st.pool)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(AppError::not_found("strategy not found"));
    }
    Ok(ok("success"))
}

#[derive(Debug, Deserialize)]
pub struct BindForm {
    #[serde(default)]
    pub strategy_id: i64,
    #[serde(default)]
    pub peer_id: String,
    #[serde(default)]
    pub user_id: i64,
    #[serde(default)]
    pub device_group_id: i64,
}

async fn strategy_bind(State(st): State<AppState>, Json(f): Json<BindForm>) -> AResult {
    if f.strategy_id <= 0 {
        return Err(AppError::bad("StrategyIdRequired"));
    }
    if f.peer_id.trim().is_empty() && f.user_id == 0 && f.device_group_id == 0 {
        return Err(AppError::bad("TargetRequired"));
    }
    // '*' 是全局默认层（安全设置同步）的保留值，普通绑定不得占用
    if f.peer_id.trim() == "*" {
        return Err(AppError::bad("ReservedTarget"));
    }
    // 去重：同一 strategy + 同一 target 只保留一行（存在则更新 strategy_id）
    let existing = sqlx::query_scalar::<_, i64>(
        "SELECT id FROM strategy_bindings
         WHERE strategy_id = $1 AND peer_id = $2 AND user_id = $3 AND device_group_id = $4 LIMIT 1",
    )
    .bind(f.strategy_id)
    .bind(&f.peer_id)
    .bind(f.user_id)
    .bind(f.device_group_id)
    .fetch_optional(&st.pool)
    .await?;
    let row = if let Some(eid) = existing {
        sqlx::query_as::<_, StrategyBinding>(
            "UPDATE strategy_bindings SET updated_at = now() WHERE id = $1 RETURNING *",
        )
        .bind(eid)
        .fetch_one(&st.pool)
        .await?
    } else {
        sqlx::query_as::<_, StrategyBinding>(
            "INSERT INTO strategy_bindings (strategy_id, peer_id, user_id, device_group_id)
             VALUES ($1,$2,$3,$4) RETURNING *",
        )
        .bind(f.strategy_id)
        .bind(&f.peer_id)
        .bind(f.user_id)
        .bind(f.device_group_id)
        .fetch_one(&st.pool)
        .await?
    };
    Ok(ok(json!(row)))
}

async fn strategy_unbind(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    let n = sqlx::query("DELETE FROM strategy_bindings WHERE id = $1")
        .bind(f.id)
        .execute(&st.pool)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(AppError::not_found("binding not found"));
    }
    Ok(ok("success"))
}

async fn strategy_bindings(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let sid: i64 = q.get("strategy_id").and_then(|v| v.parse().ok()).unwrap_or(0);
    let rows = sqlx::query_as::<_, StrategyBinding>(
        "SELECT * FROM strategy_bindings WHERE ($1 = 0 OR strategy_id = $1) ORDER BY id DESC",
    )
    .bind(sid)
    .fetch_all(&st.pool)
    .await?;
    Ok(ok(json!(rows)))
}

/// 安全设置同步：读当前全局安全策略（Security 模板策略的 content）
async fn security_current(State(st): State<AppState>) -> AResult {
    // 找 name='Security' 的策略
    let row = sqlx::query_as::<_, Strategy>(
        "SELECT * FROM strategies WHERE name = 'Security' ORDER BY id LIMIT 1",
    )
    .fetch_optional(&st.pool)
    .await?;
    match row {
        Some(r) => Ok(ok(json!({
            "strategy_id": r.id,
            "content": r.content,
            "updated_at": r.updated_at,
        }))),
        None => Ok(ok(json!({"strategy_id": 0, "content": "{}", "updated_at": null}))),
    }
}

#[derive(Debug, Deserialize)]
pub struct SecurityForm {
    #[serde(default)]
    pub content: String,
}

/// 保存安全策略：写 Security 策略 + 绑定到全局（peer_id='*'）
async fn security_save(State(st): State<AppState>, Json(f): Json<SecurityForm>) -> AResult {
    let content = if f.content.trim().is_empty() { "{}".to_string() } else { f.content };
    // 校验：必须是合法 JSON 对象（否则写入后客户端解析不到，安全项静默失效）
    match serde_json::from_str::<serde_json::Value>(&content) {
        Ok(v) if v.is_object() => {}
        _ => return Err(AppError::bad("InvalidJson")),
    }
    // 找或建 Security 策略
    let existing = sqlx::query_as::<_, Strategy>(
        "SELECT * FROM strategies WHERE name = 'Security' ORDER BY id LIMIT 1",
    )
    .fetch_optional(&st.pool)
    .await?;
    let sid: i64 = if let Some(r) = existing {
        sqlx::query("UPDATE strategies SET content = $1, updated_at = now() WHERE id = $2")
            .bind(&content)
            .bind(r.id)
            .execute(&st.pool)
            .await?;
        // 清理重复的 Security 策略（保留 id 最小的）
        let _ = sqlx::query(
            "DELETE FROM strategies WHERE name = 'Security' AND id <> $1",
        )
        .bind(r.id)
        .execute(&st.pool)
        .await;
        r.id
    } else {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO strategies (name, content, remark) VALUES ('Security', $1, '安全设置同步') RETURNING id",
        )
        .bind(&content)
        .fetch_one(&st.pool)
        .await?;
        id
    };
    // 全局绑定（peer_id='*'）存在则复用，否则插入
    let bid: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM strategy_bindings WHERE peer_id = '*' LIMIT 1",
    )
    .fetch_optional(&st.pool)
    .await?;
    match bid {
        Some(id) => {
            sqlx::query("UPDATE strategy_bindings SET strategy_id = $1, updated_at = now() WHERE id = $2")
                .bind(sid)
                .bind(id)
                .execute(&st.pool)
                .await?;
        }
        None => {
            sqlx::query(
                "INSERT INTO strategy_bindings (strategy_id, peer_id, user_id, device_group_id)
                 VALUES ($1, '*', 0, 0)",
            )
            .bind(sid)
            .execute(&st.pool)
            .await?;
        }
    }
    Ok(ok(json!({"strategy_id": sid, "content": content})))
}

async fn ab_collection_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM address_book_collections")
        .fetch_one(&st.pool).await?;
    let rows = sqlx::query_as::<_, AddressBookCollection>(
        "SELECT * FROM address_book_collections ORDER BY id DESC LIMIT $1 OFFSET $2",
    )
    .bind(s).bind((p - 1) * s)
    .fetch_all(&st.pool).await?;
    Ok(ok(page(rows, total, p, s)))
}

#[derive(Debug, Deserialize)]
pub struct AbCollectionForm {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub user_id: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub is_shared: bool,
}

async fn ab_collection_create(State(st): State<AppState>, Json(f): Json<AbCollectionForm>) -> AResult {
    if f.name.trim().is_empty() {
        return Err(AppError::bad("NameRequired"));
    }
    let row = sqlx::query_as::<_, AddressBookCollection>(
        "INSERT INTO address_book_collections (user_id, name, is_shared) VALUES ($1,$2,$3) RETURNING *",
    )
    .bind(f.user_id).bind(&f.name).bind(f.is_shared)
    .fetch_one(&st.pool).await?;
    Ok(ok(json!(row)))
}

async fn ab_collection_update(State(st): State<AppState>, Json(f): Json<AbCollectionForm>) -> AResult {
    if f.id <= 0 {
        return Err(AppError::bad("IdRequired"));
    }
    let row = sqlx::query_as::<_, AddressBookCollection>(
        "UPDATE address_book_collections SET name = $1, is_shared = $2, updated_at = now() WHERE id = $3 RETURNING *",
    )
    .bind(&f.name).bind(f.is_shared).bind(f.id)
    .fetch_optional(&st.pool).await?
    .ok_or_else(|| AppError::not_found("collection not found"))?;
    Ok(ok(json!(row)))
}

async fn ab_collection_delete(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    let n = sqlx::query("DELETE FROM address_book_collections WHERE id = $1")
        .bind(f.id).execute(&st.pool).await?.rows_affected();
    if n == 0 {
        return Err(AppError::not_found("collection not found"));
    }
    Ok(ok("success"))
}

#[derive(Debug, Deserialize)]
pub struct AbShareForm {
    #[serde(default)]
    pub collection_id: i64,
    #[serde(default)]
    pub rule: i32,
    #[serde(default)]
    pub rule_type: i32,
    #[serde(default)]
    pub to_id: i64,
    #[serde(default)]
    pub user_id: i64,
}

async fn ab_collection_share(State(st): State<AppState>, Json(f): Json<AbShareForm>) -> AResult {
    if f.collection_id <= 0 {
        return Err(AppError::bad("CollectionIdRequired"));
    }
    // 去重：同一 collection + type + to_id 已存在则更新 rule
    let existing = sqlx::query_scalar::<_, i64>(
        "SELECT id FROM address_book_collection_rules
         WHERE collection_id = $1 AND type = $2 AND to_id = $3 LIMIT 1",
    )
    .bind(f.collection_id)
    .bind(f.rule_type)
    .bind(f.to_id)
    .fetch_optional(&st.pool)
    .await?;
    let row = if let Some(eid) = existing {
        sqlx::query_as::<_, AddressBookCollectionRule>(
            "UPDATE address_book_collection_rules SET rule = $1, updated_at = now() WHERE id = $2 RETURNING *",
        )
        .bind(f.rule)
        .bind(eid)
        .fetch_one(&st.pool)
        .await?
    } else {
        sqlx::query_as::<_, AddressBookCollectionRule>(
            "INSERT INTO address_book_collection_rules (collection_id, rule, type, to_id, user_id)
             VALUES ($1,$2,$3,$4,$5) RETURNING *",
        )
        .bind(f.collection_id).bind(f.rule).bind(f.rule_type).bind(f.to_id).bind(f.user_id)
        .fetch_one(&st.pool)
        .await?
    };
    Ok(ok(json!(row)))
}

async fn ab_collection_unshare(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    let n = sqlx::query("DELETE FROM address_book_collection_rules WHERE id = $1")
        .bind(f.id).execute(&st.pool).await?.rows_affected();
    if n == 0 {
        return Err(AppError::not_found("rule not found"));
    }
    Ok(ok("success"))
}

async fn ab_collection_rules(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let cid: i64 = q.get("collection_id").and_then(|v| v.parse().ok()).unwrap_or(0);
    let rows = sqlx::query_as::<_, AddressBookCollectionRule>(
        "SELECT * FROM address_book_collection_rules WHERE ($1 = 0 OR collection_id = $1) ORDER BY id DESC",
    )
    .bind(cid).fetch_all(&st.pool).await?;
    Ok(ok(json!(rows)))
}

async fn ab_trash_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM address_books WHERE deleted_at IS NOT NULL")
        .fetch_one(&st.pool).await?;
    let rows = sqlx::query_as::<_, AddressBook>(
        "SELECT * FROM address_books WHERE deleted_at IS NOT NULL ORDER BY row_id DESC LIMIT $1 OFFSET $2",
    )
    .bind(s).bind((p - 1) * s).fetch_all(&st.pool).await?;
    Ok(ok(page(rows, total, p, s)))
}

async fn ab_restore(State(st): State<AppState>, Json(f): Json<IdForm>) -> AResult {
    let n = sqlx::query("UPDATE address_books SET deleted_at = NULL, updated_at = now() WHERE row_id = $1")
        .bind(f.id).execute(&st.pool).await?.rows_affected();
    if n == 0 {
        return Err(AppError::not_found("address book entry not found"));
    }
    Ok(ok("success"))
}

// ==================== 2FA (P4-1) ====================

#[derive(Debug, serde::Deserialize)]
pub struct AlertAckForm {
    pub audit_conn_id: i64,
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub note: String,
}

/// 告警处置（独立记录表，审计闭环）：谁处置 / 何时 / 动作 / 备注
async fn audit_alert_ack(State(st): State<AppState>, headers: HeaderMap, Json(f): Json<AlertAckForm>) -> AResult {
    let u = require(&st, &headers).await?;
    let action = if f.action.is_empty() { "ack".to_string() } else { f.action };
    if !["ack", "reopen", "escalate"].contains(&action.as_str()) {
        return Err(AppError::bad("InvalidAction"));
    }
    let exists: Option<i64> = sqlx::query_scalar("SELECT id FROM audit_conns WHERE id = $1")
        .bind(f.audit_conn_id).fetch_optional(&st.pool).await?;
    if exists.is_none() {
        return Err(AppError::not_found("AuditConnNotFound"));
    }
    sqlx::query(
        "INSERT INTO audit_alert_actions (audit_conn_id, action, note, operator_id, operator_name) VALUES ($1,$2,$3,$4,$5)",
    )
    .bind(f.audit_conn_id).bind(&action).bind(&f.note).bind(u.id).bind(&u.username)
    .execute(&st.pool).await?;
    Ok(ok(json!({"audit_conn_id": f.audit_conn_id, "action": action})))
}

/// 处置历史（单条告警的时间线，审计可追溯）
async fn audit_alert_actions(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let cid: i64 = q.get("audit_conn_id").and_then(|v| v.parse().ok()).unwrap_or(0);
    if cid <= 0 {
        return Err(AppError::bad("audit_conn_id required"));
    }
    let rows = sqlx::query(
        "SELECT id, action, note, operator_name, created_at FROM audit_alert_actions WHERE audit_conn_id = $1 ORDER BY id DESC LIMIT 50",
    )
    .bind(cid).fetch_all(&st.pool).await?;
    let list: Vec<Value> = rows.iter().map(|r| json!({
        "id": r.get::<i64, _>("id"),
        "action": r.get::<String, _>("action"),
        "note": r.get::<String, _>("note"),
        "operator_name": r.get::<String, _>("operator_name"),
        "created_at": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at"),
    })).collect();
    Ok(ok(json!({"list": list})))
}

async fn twofa_status(State(st): State<AppState>, headers: HeaderMap) -> AResult {
    let u = require(&st, &headers).await?;
    let row = sqlx::query_as::<_, (i64, String, bool)>(
        "SELECT user_id, secret, enabled FROM user_2fa WHERE user_id = $1",
    )
    .bind(u.id)
    .fetch_optional(&st.pool)
    .await?;
    match row {
        Some((_, _secret, enabled)) => Ok(ok(json!({"enabled": enabled}))),
        None => Ok(ok(json!({"enabled": false}))),
    }
}

async fn twofa_setup(State(st): State<AppState>, headers: HeaderMap, body: Option<Json<Value>>) -> AResult {
    let u = require(&st, &headers).await?;
    // 已启用 2FA 的用户要重设，必须先提供当前 TOTP 码（防止拿 token 直接关掉 2FA）
    let cur = sqlx::query_as::<_, (String, bool)>(
        "SELECT secret, enabled FROM user_2fa WHERE user_id = $1",
    )
    .bind(u.id)
    .fetch_optional(&st.pool)
    .await
    .ok()
    .flatten();
    if let Some((old_secret, true)) = cur {
        let code = body
            .as_ref()
            .and_then(|Json(v)| v.get("code"))
            .and_then(|c| c.as_str())
            .unwrap_or("");
        if !crate::totp::verify(&old_secret, code) {
            return Err(AppError::bad("NeedCurrentOtp"));
        }
    }
    let secret = crate::totp::new_secret();
    sqlx::query(
        "INSERT INTO user_2fa (user_id, secret, enabled) VALUES ($1,$2,false)
         ON CONFLICT (user_id) DO UPDATE SET secret = EXCLUDED.secret, enabled = false, updated_at = now()",
    )
    .bind(u.id)
    .bind(&secret)
    .execute(&st.pool)
    .await?;
    let otpauth = format!(
        "otpauth://totp/RustDesk:{}?secret={}&issuer=RustDesk",
        u.username, secret
    );
    Ok(ok(json!({"secret": secret, "otpauth": otpauth})))
}

#[derive(Debug, Deserialize)]
pub struct TwoFaEnableForm {
    #[serde(default)]
    pub code: String,
}

async fn twofa_enable(State(st): State<AppState>, headers: HeaderMap, Json(f): Json<TwoFaEnableForm>) -> AResult {
    let u = require(&st, &headers).await?;
    let secret: Option<String> = sqlx::query_scalar(
        "SELECT secret FROM user_2fa WHERE user_id = $1",
    )
    .bind(u.id)
    .fetch_optional(&st.pool)
    .await
    .ok()
    .flatten();
    let secret = secret.ok_or_else(|| AppError::bad("NotSetup"))?;
    if !crate::totp::verify(&secret, &f.code) {
        return Err(AppError::bad("InvalidCode"));
    }
    sqlx::query("UPDATE user_2fa SET enabled = true, updated_at = now() WHERE user_id = $1")
        .bind(u.id)
        .execute(&st.pool)
        .await?;
    // 生成 6 个备用码（明文只返回一次；库里存 sha256）
    let mut plain_codes = Vec::new();
    for _ in 0..6 {
        let c = uuid::Uuid::new_v4().simple().to_string()[..8].to_string();
        plain_codes.push(c);
    }
    let _ = sqlx::query("DELETE FROM user_backup_codes WHERE user_id = $1")
        .bind(u.id)
        .execute(&st.pool)
        .await;
    for c in &plain_codes {
        let hash = crate::token::hash_token(c);
        sqlx::query("INSERT INTO user_backup_codes (user_id, code_hash) VALUES ($1,$2)")
            .bind(u.id)
            .bind(&hash)
            .execute(&st.pool)
            .await?;
    }
    Ok(ok(json!({"enabled": true, "backup_codes": plain_codes})))
}

#[derive(Debug, Deserialize)]
pub struct TwoFaDisableForm {
    #[serde(default)]
    pub code: String,
}

async fn twofa_disable(State(st): State<AppState>, headers: HeaderMap, Json(f): Json<TwoFaDisableForm>) -> AResult {
    let u = require(&st, &headers).await?;
    let row = sqlx::query_as::<_, (String, bool)>(
        "SELECT secret, enabled FROM user_2fa WHERE user_id = $1",
    )
    .bind(u.id)
    .fetch_optional(&st.pool)
    .await?;
    let (secret, enabled) = row.ok_or_else(|| AppError::not_found("2fa not set"))?;
    if enabled && !crate::totp::verify(&secret, &f.code) {
        return Err(AppError::bad("InvalidCode"));
    }
    sqlx::query("UPDATE user_2fa SET enabled = false, updated_at = now() WHERE user_id = $1")
        .bind(u.id)
        .execute(&st.pool)
        .await?;
    let _ = sqlx::query("DELETE FROM user_backup_codes WHERE user_id = $1")
        .bind(u.id)
        .execute(&st.pool)
        .await;
    Ok(ok(json!({"enabled": false})))
}

// ==================== SMTP (P4-2) ====================

async fn smtp_current(State(st): State<AppState>) -> AResult {
    let row = sqlx::query_as::<_, (String, i32, String, String, String, bool)>(
        "SELECT host, port, username, password, from_addr, tls FROM smtp_config ORDER BY id LIMIT 1",
    )
    .fetch_optional(&st.pool)
    .await?;
    match row {
        Some((host, port, username, password, from_addr, tls)) => Ok(ok(json!({
            "host": host, "port": port, "username": username,
            "password_set": !password.is_empty(),
            "from_addr": from_addr, "tls": tls,
        }))),
        None => Ok(ok(json!({
            "host": "", "port": 587, "username": "", "password_set": false,
            "from_addr": "", "tls": true,
        }))),
    }
}

#[derive(Debug, Deserialize)]
pub struct SmtpForm {
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub port: i32,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub from_addr: String,
    #[serde(default = "default_true")]
    pub tls: bool,
}

fn default_true() -> bool { true }

async fn smtp_save(State(st): State<AppState>, Json(f): Json<SmtpForm>) -> AResult {
    if f.host.trim().is_empty() {
        return Err(AppError::bad("HostRequired"));
    }
    if f.from_addr.trim().is_empty() {
        return Err(AppError::bad("FromRequired"));
    }
    let port = if f.port <= 0 { 587 } else { f.port };
    if port > 65535 {
        return Err(AppError::bad("PortInvalid"));
    }
    let existing = sqlx::query_scalar::<_, i64>("SELECT id FROM smtp_config ORDER BY id LIMIT 1")
        .fetch_optional(&st.pool)
        .await?;
    if let Some(eid) = existing {
        // 密码留空表示不修改
        let stored = if f.password.is_empty() {
            sqlx::query_scalar::<_, String>("SELECT password FROM smtp_config WHERE id = $1")
                .bind(eid).fetch_one(&st.pool).await?
        } else {
            f.password.clone()
        };
        let pwd = crate::crypto::encrypt_password(&crate::crypto::decrypt_password(&stored));
        sqlx::query(
            "UPDATE smtp_config SET host=$1, port=$2, username=$3, password=$4, from_addr=$5, tls=$6, updated_at=now() WHERE id=$7",
        )
        .bind(&f.host).bind(port).bind(&f.username).bind(&pwd).bind(&f.from_addr).bind(f.tls).bind(eid)
        .execute(&st.pool).await?;
    } else {
        sqlx::query(
            "INSERT INTO smtp_config (host, port, username, password, from_addr, tls) VALUES ($1,$2,$3,$4,$5,$6)",
        )
        .bind(&f.host).bind(port).bind(&f.username).bind(crate::crypto::encrypt_password(&f.password)).bind(&f.from_addr).bind(f.tls)
        .execute(&st.pool).await?;
    }
    Ok(ok(json!({"saved": true})))
}

#[derive(Debug, Deserialize)]
pub struct SmtpTestForm {
    #[serde(default)]
    pub to: String,
}

async fn smtp_test(State(st): State<AppState>, Json(f): Json<SmtpTestForm>) -> AResult {
    if f.to.trim().is_empty() {
        return Err(AppError::bad("ToRequired"));
    }
    let row = sqlx::query_as::<_, (String, i32, String, String, String, bool)>(
        "SELECT host, port, username, password, from_addr, tls FROM smtp_config ORDER BY id LIMIT 1",
    )
    .fetch_optional(&st.pool)
    .await?;
    let (host, port, username, password, from_addr, tls) =
        row.ok_or_else(|| AppError::bad("SmtpNotConfigured"))?;
    let password = crate::crypto::decrypt_password(&password);    match crate::smtp::send_mail(&host, port, &username, &password, &from_addr, tls, &f.to, "ZephDesk 测试邮件", "这是一封来自 ZephDesk 控制台的测试邮件。").await {
        Ok(_) => Ok(ok(json!({"sent": true}))),
        Err(e) => Err(AppError::bad(format!("SendFailed: {e}"))),
    }
}

// ================= P4-3 OIDC 配置 =================

#[derive(Debug, Deserialize)]
pub struct OidcForm {
    #[serde(default)]
    pub issuer: String,
    #[serde(default)]
    pub client_id: String,
    #[serde(default)]
    pub client_secret: String,
    #[serde(default)]
    pub redirect_uri: String,
    #[serde(default)]
    pub scopes: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_true")]
    pub auto_create: bool,
    #[serde(default)]
    pub default_group: String,
}

async fn oidc_current(State(st): State<AppState>) -> AResult {
    let row = sqlx::query_as::<_, (String, String, String, String, String, bool, bool, String)>(
        "SELECT issuer, client_id, client_secret, redirect_uri, scopes, enabled, auto_create, default_group FROM oidc_config ORDER BY id LIMIT 1",
    )
    .fetch_optional(&st.pool)
    .await?;
    match row {
        Some((issuer, client_id, client_secret, redirect_uri, scopes, enabled, auto_create, default_group)) => Ok(ok(json!({
            "issuer": issuer,
            "client_id": client_id,
            "client_secret_set": !client_secret.is_empty(),
            "redirect_uri": redirect_uri,
            "scopes": scopes,
            "enabled": enabled,
            "auto_create": auto_create,
            "default_group": default_group,
        }))),
        None => Ok(ok(json!({
            "issuer": "", "client_id": "", "client_secret_set": false,
            "redirect_uri": "", "scopes": "openid email profile",
            "enabled": false, "auto_create": true, "default_group": "",
        }))),
    }
}

async fn oidc_save(State(st): State<AppState>, Json(f): Json<OidcForm>) -> AResult {
    if f.issuer.trim().is_empty() {
        return Err(AppError::bad("IssuerRequired"));
    }
    if f.client_id.trim().is_empty() {
        return Err(AppError::bad("ClientIdRequired"));
    }
    if f.redirect_uri.trim().is_empty() {
        return Err(AppError::bad("RedirectUriRequired"));
    }
    let scopes = if f.scopes.trim().is_empty() { "openid email profile".to_string() } else { f.scopes.clone() };
    let existing = sqlx::query_scalar::<_, i64>("SELECT id FROM oidc_config ORDER BY id LIMIT 1")
        .fetch_optional(&st.pool)
        .await?;
    if let Some(eid) = existing {
        // client_secret 留空表示不修改
        let secret = if f.client_secret.is_empty() {
            sqlx::query_scalar::<_, String>("SELECT client_secret FROM oidc_config WHERE id = $1")
                .bind(eid).fetch_one(&st.pool).await?
        } else {
            f.client_secret.clone()
        };
        sqlx::query(
            "UPDATE oidc_config SET issuer=$1, client_id=$2, client_secret=$3, redirect_uri=$4, scopes=$5, enabled=$6, auto_create=$7, default_group=$8, updated_at=now() WHERE id=$9",
        )
        .bind(&f.issuer).bind(&f.client_id).bind(&secret).bind(&f.redirect_uri).bind(&scopes)
        .bind(f.enabled).bind(f.auto_create).bind(&f.default_group).bind(eid)
        .execute(&st.pool).await?;
    } else {
        sqlx::query(
            "INSERT INTO oidc_config (issuer, client_id, client_secret, redirect_uri, scopes, enabled, auto_create, default_group) VALUES ($1,$2,$3,$4,$5,$6,$7,$8)",
        )
        .bind(&f.issuer).bind(&f.client_id).bind(&f.client_secret).bind(&f.redirect_uri).bind(&scopes)
        .bind(f.enabled).bind(f.auto_create).bind(&f.default_group)
        .execute(&st.pool).await?;
    }
    Ok(ok(json!({"saved": true})))
}

// ================= P4-4 LDAP 配置 =================

#[derive(Debug, Deserialize)]
pub struct LdapForm {
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub port: i32,
    #[serde(default)]
    pub base_dn: String,
    #[serde(default)]
    pub bind_dn: String,
    #[serde(default)]
    pub bind_password: String,
    #[serde(default)]
    pub user_filter: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub tls: bool,
}

async fn ldap_current(State(st): State<AppState>) -> AResult {
    let row = sqlx::query_as::<_, (String, i32, String, String, String, String, bool, bool)>(
        "SELECT host, port, base_dn, bind_dn, bind_password, user_filter, enabled, tls FROM ldap_config ORDER BY id LIMIT 1",
    )
    .fetch_optional(&st.pool)
    .await?;
    match row {
        Some((host, port, base_dn, bind_dn, bind_password, user_filter, enabled, tls)) => Ok(ok(json!({
            "host": host, "port": port, "base_dn": base_dn, "bind_dn": bind_dn,
            "bind_password_set": !bind_password.is_empty(),
            "user_filter": user_filter, "enabled": enabled, "tls": tls,
        }))),
        None => Ok(ok(json!({
            "host": "", "port": 389, "base_dn": "", "bind_dn": "",
            "bind_password_set": false, "user_filter": "(uid={username})",
            "enabled": false, "tls": false,
        }))),
    }
}

async fn ldap_save(State(st): State<AppState>, Json(f): Json<LdapForm>) -> AResult {
    if f.host.trim().is_empty() {
        return Err(AppError::bad("HostRequired"));
    }
    if f.base_dn.trim().is_empty() {
        return Err(AppError::bad("BaseDnRequired"));
    }
    let port = if f.port <= 0 { 389 } else { f.port };
    if port > 65535 {
        return Err(AppError::bad("PortInvalid"));
    }
    let filter = if f.user_filter.trim().is_empty() { "(uid={username})".to_string() } else { f.user_filter.clone() };
    if !filter.contains("{username}") {
        return Err(AppError::bad("UserFilterInvalid"));
    }
    let existing = sqlx::query_scalar::<_, i64>("SELECT id FROM ldap_config ORDER BY id LIMIT 1")
        .fetch_optional(&st.pool)
        .await?;
    if let Some(eid) = existing {
        // bind_password 留空表示不修改
        let pwd = if f.bind_password.is_empty() {
            sqlx::query_scalar::<_, String>("SELECT bind_password FROM ldap_config WHERE id = $1")
                .bind(eid).fetch_one(&st.pool).await?
        } else {
            f.bind_password.clone()
        };
        sqlx::query(
            "UPDATE ldap_config SET host=$1, port=$2, base_dn=$3, bind_dn=$4, bind_password=$5, user_filter=$6, enabled=$7, tls=$8, updated_at=now() WHERE id=$9",
        )
        .bind(&f.host).bind(port).bind(&f.base_dn).bind(&f.bind_dn).bind(&pwd)
        .bind(&filter).bind(f.enabled).bind(f.tls).bind(eid)
        .execute(&st.pool).await?;
    } else {
        sqlx::query(
            "INSERT INTO ldap_config (host, port, base_dn, bind_dn, bind_password, user_filter, enabled, tls) VALUES ($1,$2,$3,$4,$5,$6,$7,$8)",
        )
        .bind(&f.host).bind(port).bind(&f.base_dn).bind(&f.bind_dn).bind(&f.bind_password)
        .bind(&filter).bind(f.enabled).bind(f.tls)
        .execute(&st.pool).await?;
    }
    Ok(ok(json!({"saved": true})))
}

async fn require(st: &AppState, headers: &HeaderMap) -> Result<User, AppError> {
    // 注：handler 只能拿到 HeaderMap，拿不到请求扩展；
    // 因此这里也用同样的 token 解析（JWT → user_tokens → API Token）

    let token = bearer(headers).ok_or_else(|| AppError::unauthorized("Please login first"))?;
    let uid = crate::routes::verify_jwt(st, &token).ok();
    if let Some(uid) = uid {
        if uid > 0 {
            let u = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
                .bind(uid)
                .fetch_optional(&st.pool)
                .await?;
            if let Some(u) = u {
                if u.status != 1 {
                    return Err(AppError::forbidden("UserDisabled"));
                }
                return Ok(u);
            }
        }
    }
    // 退回 user_tokens 表查
    let ut = sqlx::query_as::<_, UserToken>("SELECT * FROM user_tokens WHERE token = $1 LIMIT 1")
        .bind(&token)
        .fetch_optional(&st.pool)
        .await?;
    if let Some(ut) = ut {
        let u = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
            .bind(ut.user_id)
            .fetch_optional(&st.pool)
            .await?;
        if let Some(u) = u {
            if u.status != 1 {
                return Err(AppError::forbidden("UserDisabled"));
            }
            return Ok(u);
        }
    }
    // 最后按 API Token 兜底
    if let Some(uid) = api_token_user(st, &token).await {
        if let Some(u) = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
            .bind(uid)
            .fetch_optional(&st.pool)
            .await?
        {
            if u.status != 1 {
                return Err(AppError::forbidden("UserDisabled"));
            }
            return Ok(u);
        }
    }
    Err(AppError::unauthorized("Please login first"))
}


/// admin 鉴权中间件：校验 Authorization Bearer token（JWT 或 user_tokens 表）
async fn audit_action_middleware(
    State(st): State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let headers = req.headers().clone();
    let ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .or_else(|| headers.get("x-real-ip").and_then(|v| v.to_str().ok()).map(|v| v.to_string()))
        .or_else(|| req.extensions().get::<axum::extract::ConnectInfo<std::net::SocketAddr>>().map(|a| a.0.ip().to_string()))
        .unwrap_or_default();
    let resp = next.run(req).await;
    let skip = path.ends_with("/login")
        || path.ends_with("/logout")
        || path.contains("/audit_console")
        || path.contains("/build_job/list")
        || path.ends_with("/list");
    if method == axum::http::Method::POST && resp.status().is_success() && !skip {
        let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        let action = if segs.len() >= 2 {
            format!("{}/{}", segs[segs.len() - 2], segs[segs.len() - 1])
        } else {
            path.clone()
        };
        let detail = path.replacen("/api/admin/", "", 1);
        let uid = current_uid(&st, &headers).await.unwrap_or(0);
        let _ = sqlx::query(
            "INSERT INTO audit_consoles (user_id, action, detail, ip) VALUES ($1,$2,$3,$4)",
        )
        .bind(uid)
        .bind(&action)
        .bind(&detail)
        .bind(&ip)
        .execute(&st.pool)
        .await;
    }
    resp
}

async fn console_activity_list(State(st): State<AppState>, Query(q): Query<HashMap<String, String>>) -> AResult {
    let (p, s) = pagination(&q);
    let total: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM audit_consoles) + (SELECT count(*) FROM login_logs WHERE client = 'web-console')",
    )
    .fetch_one(&st.pool)
    .await?;
    let rows = sqlx::query(
        "SELECT src, id, user_id, username, action, detail, ip, created_at FROM (
            SELECT 'ac' AS src, ac.id, ac.user_id, u.username, ac.action, ac.detail, ac.ip, ac.created_at
            FROM audit_consoles ac LEFT JOIN users u ON u.id = ac.user_id
            UNION ALL
            SELECT 'lg' AS src, l.id, l.user_id, u.username,
                   CASE WHEN l.type = 'fail' THEN '登录失败' ELSE '登录' END AS action,
                   '登录 Web 控制台' AS detail,

                   l.ip, l.created_at
            FROM login_logs l LEFT JOIN users u ON u.id = l.user_id
            WHERE l.client = 'web-console'
        ) t ORDER BY created_at DESC LIMIT $1 OFFSET $2",
    )
    .bind(s)
    .bind((p - 1) * s)
    .fetch_all(&st.pool)
    .await?;
    let list: Vec<Value> = rows
        .iter()
        .map(|r| {
            json!({
                "src": r.get::<String, _>("src"),
                "id": r.get::<i64, _>("id"),
                "user_id": r.get::<i64, _>("user_id"),
                "username": r.get::<Option<String>, _>("username").unwrap_or_default(),
                "action": r.get::<String, _>("action"),
                "detail": r.get::<String, _>("detail"),
                "ip": r.get::<String, _>("ip"),
                "created_at": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at"),
            })
        })
        .collect();
    Ok(ok(page(list, total, p, s)))
}

async fn welcome_stats(State(st): State<AppState>) -> AResult {
    let devices_total: i64 = sqlx::query_scalar("SELECT count(*) FROM peers")
        .fetch_one(&st.pool).await?;
    let devices_online: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM peers WHERE last_online_time > EXTRACT(epoch FROM now()) - 120",
    )
    .fetch_one(&st.pool).await?;
    let users_total: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE status = 1")
        .fetch_one(&st.pool).await?;
    let week_conns: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit_conns WHERE created_at > now() - interval '7 days'",
    )
    .fetch_one(&st.pool).await?;
    let rows = sqlx::query(
        "SELECT id, hostname, alias, os, last_online_time FROM peers ORDER BY row_id DESC LIMIT 8",
    )
    .fetch_all(&st.pool)
    .await?;
    let now = chrono::Utc::now().timestamp();
    let recent: Vec<Value> = rows
        .iter()
        .map(|r| {
            let online = r.get::<i64, _>("last_online_time") > now - 120;
            json!({
                "id": r.get::<String, _>("id"),
                "hostname": r.get::<String, _>("hostname"),
                "alias": r.get::<String, _>("alias"),
                "os": r.get::<String, _>("os"),
                "online": online,
            })
        })
        .collect();
    Ok(ok(json!({
        "devices_total": devices_total,
        "devices_online": devices_online,
        "users_total": users_total,
        "week_conns": week_conns,
        "recent": recent,
    })))
}

async fn auth_middleware(
    State(st): State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let headers = req.headers();
    let token = crate::routes::bearer(headers);
    let mut ok = false;
    let mut api_user_id: Option<i64> = None;
    let token_for_uid = token.clone();
    if let Some(t) = token {
        // a) 先按管理端 JWT 校验（必须仍在 user_tokens 表里 → 登出即失效）
        let ut = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM user_tokens WHERE token = $1",
        )
        .bind(&t)
        .fetch_one(&st.pool)
        .await
        .unwrap_or(0);
        if ut > 0 && matches!(crate::routes::verify_jwt(&st, &t).ok(), Some(id) if id > 0) {
            ok = true;
        }
        // b) 再按 API Token 校验（SHA-256 查表，enabled 且未过期）
        if !ok {
            if let Some(uid) = api_token_user(&st, &t).await {
                ok = true;
                api_user_id = Some(uid);
            }
        }
    }
    if ok {
        // 命中 API Token 时把 user_id 写进请求扩展，供 require() 复用
        // （角色权限由后段 AdminOnly + needed_perm_for_path 细粒度检查统一处理）
        let mut req = req;
        if let Some(uid) = api_user_id {
            req.extensions_mut().insert(ApiTokenUser(uid));
        }

        // 管理员校验：取 token 对应 user，要求 is_admin 且 status==1
        let token_opt = crate::routes::bearer(req.headers());
        let uid_opt = match token_opt {
            Some(t) => {
                if let Some(u) = api_user_id {
                    Some(u)
                } else {
                    crate::routes::verify_jwt(&st, &t).ok().filter(|x| *x > 0)
                }
            }
            None => None,
        };
        let admin_ok = match uid_opt {
            Some(uid) => {
                let row = sqlx::query_as::<_, User>(
                    "SELECT * FROM users WHERE id = $1 LIMIT 1",
                )
                .bind(uid)
                .fetch_optional(&st.pool)
                .await
                .ok()
                .flatten();
                match row {
                    Some(u) if u.status == 1 => {
                        // 管理员：is_admin=true 或角色权限位里有任意 admin 类权限
                        if u.is_admin || crate::perm::is_super(&st, &u).await {
                            true
                        } else {
                            let p = crate::perm::perms_of(&st, &u).await;
                            // 有任意管理能力才算 admin 端用户
                            ["devices.view","users.view","users.create","users.edit","users.delete",
                             "groups.manage","device_groups.manage","settings.manage","logs.view",
                             "companies.manage","departments.manage","roles.manage"]
                                .iter()
                                .any(|k| p.get(*k).and_then(|v| v.as_bool()).unwrap_or(false))
                        }
                    }
                    _ => false,
                }
            }
            None => false,
        };
        if !admin_ok {
            // 自助白名单：当前用户信息 / 修改自己密码（任何登录用户可用）
            let self_path = req.uri().path().to_string();
            let self_svc = self_path.contains("/user/current") || self_path.contains("/user/changeCurPwd");
            if !self_svc {
                use axum::response::IntoResponse;
                return AppError::forbidden("AdminOnly").into_response();
            }
        }

        // 细粒度权限位检查：按请求路径匹配所需权限（super_admin 直接跳过）
        if let Some(uid) = uid_opt {
            if let Ok(Some(u)) = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1 LIMIT 1")
                .bind(uid).fetch_optional(&st.pool).await
            {
                if !crate::perm::is_super(&st, &u).await {
                    let path = req.uri().path();
                    if let Some(perm) = needed_perm_for_path(path) {
                        if !crate::perm::has_perm(&st, &u, perm).await {
                            use axum::response::IntoResponse;
                            return AppError::forbidden(format!("MissingPermission:{perm}")).into_response();
                        }
                    }
                }
            }
        }
        next.run(req).await
    } else {
        use axum::response::IntoResponse;
        AppError::unauthorized("Please login first").into_response()
    }
}

/// 带 API Token 命中的 user_id（插入请求扩展）
#[derive(Clone, Copy)]
pub struct ApiTokenUser(pub i64);

/// 校验 API Token：SHA-256 查表 → enabled 且未过期 → 返回 user_id
/// 同时更新 last_used_at / last_used_ip（失败不影响主流程）
pub async fn api_token_user(st: &AppState, plain: &str) -> Option<i64> {
    let hash = crate::token::hash_token(plain);
    let row = sqlx::query_as::<_, ApiToken>(
        "SELECT * FROM api_tokens WHERE token_hash = $1 LIMIT 1",
    )
    .bind(&hash)
    .fetch_optional(&st.pool)
    .await
    .ok()
    .flatten()?;
    if !row.enabled {
        return None;
    }
    let now = chrono::Utc::now().timestamp();
    if row.expires_at > 0 && row.expires_at < now {
        return None;
    }
    // 异步更新 last_used（忽略错误）
    let pool = st.pool.clone();
    let id = row.id;
    let _ = tokio::spawn(async move {
        let _ = sqlx::query(
            "UPDATE api_tokens SET last_used_at = $1 WHERE id = $2",
        )
        .bind(now)
        .bind(id)
        .execute(&pool)
        .await;
    });
    Some(row.user_id)
}

/// LDAP 登录兜底：配置启用时，按 LDAP 校验口令。
/// 校验通过后：若本地存在同名用户则返回之（需本地已建账号），否则按需自动创建。
async fn ldap_login_fallback(st: &AppState, username: &str, password: &str) -> Option<User> {
    let cfg = sqlx::query_as::<_, (String, i32, String, String, String, String, bool, bool)>(
        "SELECT host, port, base_dn, bind_dn, bind_password, user_filter, enabled, tls FROM ldap_config ORDER BY id LIMIT 1",
    )
    .fetch_optional(&st.pool)
    .await
    .ok()
    .flatten();
    let (host, port, base_dn, bind_dn, bind_password, user_filter, enabled, tls) = cfg?;
    if !enabled {
        return None;
    }
    // 先做 TCP 探测（2 秒超时），避免 LDAP 主机不可达时 login 长挂
    if tokio::time::timeout(
        std::time::Duration::from_secs(2),
        tokio::net::TcpStream::connect(format!("{host}:{port}")),
    )
    .await
    .map(|r| r.is_err())
    .unwrap_or(true)
    {
        tracing::warn!("ldap host {host}:{port} unreachable, skip ldap fallback");
        return None;
    }
    let settings = crate::ldap::LdapSettings {
        host, port, base_dn, bind_dn, bind_password, user_filter, tls,
    };
    let uname = username.to_string();
    let pwd = password.to_string();
    let verify_res = tokio::task::spawn_blocking(move || {
        crate::ldap::verify(&settings, &uname, &pwd)
    })
    .await
    .ok()?;
    let label = verify_res.ok()?;
    // 找本地用户
    let existing = sqlx::query_as::<_, User>("SELECT * FROM users WHERE username = $1 LIMIT 1")
        .bind(username)
        .fetch_optional(&st.pool)
        .await
        .ok()
        .flatten();
    if let Some(u) = existing {
        return if u.status == 1 { Some(u) } else { None };
    }
    // 本地没有 → 自动创建（随机密码占位，LDAP 用户后续走 LDAP 登录）
    let pwd_placeholder = uuid::Uuid::new_v4().to_string();
    let r = sqlx::query_as::<_, User>(
        "INSERT INTO users (username, password, nickname, is_admin, status) VALUES ($1,$2,$3,false,1) RETURNING *",
    )
    .bind(username)
    .bind(&pwd_placeholder)
    .bind(&label)
    .fetch_one(&st.pool)
    .await
    .ok()?;
    Some(r)
}


/// 按请求路径（/api/admin/ 之后的部分）→ 所需权限位。
/// 返回 None 表示「没有更细粒度要求」或「属于自助/公开能力」。
fn needed_perm_for_path(path: &str) -> Option<&'static str> {
    // 去掉 /api/admin 前缀
    let p = path.trim_start_matches("/api/admin").trim_start_matches('/');
    // 自助接口不需要权限位（登录即可）
    if p.starts_with("user/current") || p.starts_with("user/changeCurPwd") { return None; }
    if p.starts_with("2fa/") { return None; }
    if p.starts_with("api_token/") { return Some(crate::perm::APIKEY_MANAGE); }

    if p.starts_with("user/list") || p.starts_with("user/detail") { return Some(crate::perm::USERS_VIEW); }
    if p.starts_with("user/create") { return Some(crate::perm::USERS_CREATE); }
    if p.starts_with("user/update") || p.starts_with("user/changePwd") { return Some(crate::perm::USERS_EDIT); }
    if p.starts_with("user/delete") { return Some(crate::perm::USERS_DELETE); }

    if p.starts_with("group/list") || p.starts_with("group/detail") { return Some(crate::perm::GROUPS_VIEW); }
    if p.starts_with("group/") { return Some(crate::perm::GROUPS_MANAGE); }
    if p.starts_with("device_group/list") || p.starts_with("device_group/detail") { return Some(crate::perm::DEVICE_GROUPS_VIEW); }
    if p.starts_with("device_group/") { return Some(crate::perm::DEVICE_GROUPS_MANAGE); }

    if p.starts_with("peer/list") || p.starts_with("peer/detail") || p.starts_with("peer/simpleData") { return Some(crate::perm::DEVICES_VIEW); }
    if p.starts_with("peer/create") { return Some(crate::perm::DEVICES_CREATE); }
    if p.starts_with("peer/update") { return Some(crate::perm::DEVICES_EDIT); }
    if p.starts_with("peer/delete") || p.starts_with("peer/batchDelete") { return Some(crate::perm::DEVICES_DELETE); }

    // 审计/日志
    if p.starts_with("audit_") || p.starts_with("login_log/") || p.starts_with("user_token/")
        || p.starts_with("audit_conn/") || p.starts_with("audit_file/") || p.starts_with("audit_console/")
        || p.starts_with("share_record/") || p.starts_with("risk_rule/") || p.starts_with("access_control/")
    {
        return Some(crate::perm::LOGS_VIEW);
    }
    // 设置类（SMTP/OIDC/LDAP/安全/策略/附件/配置/自定义客户端）
    if p.starts_with("smtp/") || p.starts_with("oidc/") || p.starts_with("ldap/")
        || p.starts_with("security/") || p.starts_with("strategy/") || p.starts_with("config/")
        || p.starts_with("rustdesk/") || p.starts_with("custom") || p.starts_with("peer/permission")
    {
        return Some(crate::perm::SETTINGS_MANAGE);
    }
    // 角色/组织 管理
    if p.starts_with("role/") || p.starts_with("company/") || p.starts_with("department/") {
        return Some(crate::perm::SETTINGS_MANAGE);
    }
    // 品牌设置（白标）
    if p.starts_with("branding/") { return Some(crate::perm::SETTINGS_MANAGE); }
    // P5-1：源码包 / 构建任务 → settings.manage
    if p.starts_with("source_pkg/") || p.starts_with("build_job/") || p.starts_with("server_upgrade/") { return Some(crate::perm::SETTINGS_MANAGE); }
    if p.starts_with("github/") { return Some(crate::perm::SETTINGS_MANAGE); }
    // P5-2：中继管理 → settings.manage
    // 地址簿/标签：归到 devices.edit
    if p.starts_with("address_book/") || p.starts_with("ab_collection/") || p.starts_with("ab_peers/")
        || p.starts_with("ab_") || p.starts_with("tag/") {
        return Some(crate::perm::DEVICES_EDIT);
    }
    None
}


// ---------- 品牌设置（白标） ----------

async fn branding_current(State(st): State<AppState>) -> AResult {
    let row: Option<(String, String, String, String, String, bool, String)> = sqlx::query_as(
        "SELECT site_name, logo_data, favicon_data, primary_color, login_subtitle, show_subtitle, footer_text FROM branding_config ORDER BY id LIMIT 1",
    )
    .fetch_optional(&st.pool)
    .await?;
    match row {
        Some((site_name, logo_data, favicon_data, primary_color, login_subtitle, show_subtitle, footer_text)) => {
            Ok(ok(json!({
                "site_name": site_name, "logo_data": logo_data, "favicon_data": favicon_data,
                "primary_color": primary_color, "login_subtitle": login_subtitle,
                "show_subtitle": show_subtitle, "footer_text": footer_text,
            })))
        }
        None => Ok(ok(json!({
            "site_name": "", "logo_data": "", "favicon_data": "", "primary_color": "",
            "login_subtitle": "", "show_subtitle": true, "footer_text": "",
        }))),
    }
}

#[derive(Debug, Deserialize)]
pub struct BrandingInput {
    #[serde(default)] pub site_name: String,
    #[serde(default)] pub logo_data: String,
    #[serde(default)] pub favicon_data: String,
    #[serde(default)] pub primary_color: String,
    #[serde(default)] pub login_subtitle: String,
    #[serde(default)] pub show_subtitle: Option<bool>,
    #[serde(default)] pub footer_text: String,
}

async fn branding_save(State(st): State<AppState>, Json(f): Json<BrandingInput>) -> AResult {
    // 限制 data URL 大小（logo/favicon 各 ≤ 512KB）
    if f.logo_data.len() > 600_000 || f.favicon_data.len() > 600_000 {
        return Err(AppError::bad("图片过大（logo/favicon 需 ≤ 512KB）"));
    }
    let show_sub = f.show_subtitle.unwrap_or(true);
    // 验证 primary_color 形式（空 or #rgb/#rrggbb）
    if !f.primary_color.is_empty()
        && !(f.primary_color.starts_with('#') && (f.primary_color.len() == 4 || f.primary_color.len() == 7))
    {
        return Err(AppError::bad("primary_color 需为 #RGB 或 #RRGGBB"));
    }
    let existing: Option<i64> = sqlx::query_scalar("SELECT id FROM branding_config ORDER BY id LIMIT 1")
        .fetch_optional(&st.pool).await?;
    match existing {
        Some(id) => {
            sqlx::query("UPDATE branding_config SET site_name=$1, logo_data=$2, favicon_data=$3, primary_color=$4, login_subtitle=$5, show_subtitle=$6, footer_text=$7, updated_at=now() WHERE id=$8")
                .bind(&f.site_name).bind(&f.logo_data).bind(&f.favicon_data).bind(&f.primary_color)
                .bind(&f.login_subtitle).bind(show_sub).bind(&f.footer_text).bind(id)
                .execute(&st.pool).await?;
        }
        None => {
            sqlx::query("INSERT INTO branding_config (site_name, logo_data, favicon_data, primary_color, login_subtitle, show_subtitle, footer_text) VALUES ($1,$2,$3,$4,$5,$6,$7)")
                .bind(&f.site_name).bind(&f.logo_data).bind(&f.favicon_data).bind(&f.primary_color)
                .bind(&f.login_subtitle).bind(show_sub).bind(&f.footer_text)
                .execute(&st.pool).await?;
        }
    }
    Ok(ok("success"))
}


// ---------- P5-1 自定义客户端生成器（源码包 / 构建任务） ----------

/// 数据目录根（与容器卷 /app/data 一致，可用 env 覆盖）
fn p5_data_dir() -> String {
    std::env::var("RD_DATA_DIR").unwrap_or_else(|_| "/app/data".to_string())
}

/// 源码包列表
async fn source_pkg_list(
    State(st): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> AResult {
    let kind = q.get("kind").cloned().unwrap_or_default();
    let rows = if kind.is_empty() {
        sqlx::query(
            "SELECT id, kind, version, filename, sha256, size_bytes, path, is_active, created_at FROM source_packages ORDER BY id DESC",
        ).fetch_all(&st.pool).await?
    } else {
        sqlx::query(
            "SELECT id, kind, version, filename, sha256, size_bytes, path, is_active, created_at FROM source_packages WHERE kind = $1 ORDER BY id DESC",
        ).bind(&kind).fetch_all(&st.pool).await?
    };
    use sqlx::Row;
    let list: Vec<Value> = rows.iter().map(|r| {
        json!({
            "id": r.get::<i64, _>("id"),
            "kind": r.get::<String, _>("kind"),
            "version": r.get::<String, _>("version"),
            "filename": r.get::<String, _>("filename"),
            "sha256": r.get::<String, _>("sha256"),
            "size_bytes": r.get::<i64, _>("size_bytes"),
            "is_active": r.get::<bool, _>("is_active"),
            "created_at": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at"),
        })
    }).collect();
    Ok(ok(json!({ "list": list, "total": list.len() })))
}

#[derive(Debug, Deserialize)]
pub struct SourcePkgUpload {
    #[serde(default)] pub kind: String,     // client | server
    #[serde(default)] pub version: String,
    #[serde(default)] pub filename: String,
    #[serde(default)] pub data_base64: String,
}

/// 上传源码包（JSON + base64）
async fn source_pkg_upload(State(st): State<AppState>, Json(f): Json<SourcePkgUpload>) -> AResult {
    let kind = if f.kind.is_empty() { "client".to_string() } else { f.kind.clone() };
    if kind != "client" && kind != "server" && kind != "api_bin" {
        return Err(AppError::bad("kind must be client, server or api_bin"));
    }
    if f.data_base64.is_empty() {
        return Err(AppError::bad("data_base64 is empty"));
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(f.data_base64.as_bytes())
        .map_err(|e| AppError::bad(format!("base64 decode failed: {e}")))?;
    let sha = format!("{:x}", Sha256::digest(&bytes));
    let fname = if f.filename.is_empty() { format!("{kind}.tar.gz") } else { f.filename.clone() };

    // 先插入拿 id
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO source_packages (kind, version, filename, sha256, size_bytes, path) VALUES ($1,$2,$3,$4,$5,'') RETURNING id",
    )
    .bind(&kind).bind(&f.version).bind(&fname).bind(&sha).bind(bytes.len() as i64)
    .fetch_one(&st.pool).await?;

    // 落盘 /app/data/srcpkgs/<id>/<filename>
    let dir = format!("{}/srcpkgs/{}", p5_data_dir(), id);
    tokio::fs::create_dir_all(&dir).await.ok();
    // 文件名去掉路径分隔符，避免穿越
    let safe_name: String = fname.chars().map(|c| if c == '/' || c == '\\' { '_' } else { c }).collect();
    let path = format!("{dir}/{safe_name}");
    tokio::fs::write(&path, &bytes).await.map_err(|e| AppError::internal(format!("write failed: {e}")))?;

    sqlx::query("UPDATE source_packages SET path = $1 WHERE id = $2")
        .bind(&path).bind(id).execute(&st.pool).await?;

    // api_bin：上传的是 api 可执行文件（不是源码包），必须校验能跑，否则回滚删除
    if kind == "api_bin" {
        if let Err(msg) = validate_api_binary(&path).await {
            let _ = tokio::fs::remove_file(&path).await;
            let _ = tokio::fs::remove_dir_all(&dir).await;
            let _ = sqlx::query("DELETE FROM source_packages WHERE id = $1").bind(id).execute(&st.pool).await;
            return Err(AppError::bad(format!("二进制校验失败：{msg}")));
        }
    }

    Ok(ok(json!({ "id": id, "kind": kind, "version": f.version, "filename": safe_name, "sha256": sha, "size_bytes": bytes.len() })))
}

/// 校验上传的 api 可执行文件：ELF 头 + x86-64 + 真正跑一次 --version
async fn validate_api_binary(path: &str) -> Result<(), String> {
    let data = tokio::fs::read(path).await.map_err(|e| format!("读取失败: {e}"))?;
    if data.len() < 64 {
        return Err(format!("文件太小（{} 字节），不是可执行文件", data.len()));
    }
    if &data[0..4] != b"\x7fELF" {
        return Err("不是 ELF 可执行文件（缺少 \x7fELF 魔数）".to_string());
    }
    // e_machine 偏移 18，2 字节小端；0x3e = x86-64
    let machine = u16::from_le_bytes([data[18], data[19]]);
    if machine != 0x3e {
        return Err(format!("架构不匹配：ELF machine=0x{machine:02x}，需要 x86-64(0x3e)"));
    }
    // 可执行权限
    use std::os::unix::fs::PermissionsExt;
    let meta = std::fs::metadata(path).map_err(|e| format!("stat 失败: {e}"))?;
    let mut perm = meta.permissions();
    perm.set_mode(perm.mode() | 0o755);
    std::fs::set_permissions(path, perm).map_err(|e| format!("chmod 失败: {e}"))?;
    // 真正跑一次能加载（这个二进制没有 --version，会要求 DATABASE_URL）。
    // 判据：能启动 = 依赖库齐全。只要不是「无法执行 / 段错误 / 缺动态库」就算过。
    let out = tokio::time::timeout(
        std::time::Duration::from_secs(15),
        tokio::process::Command::new(path)
            .arg("--version")
            .env("DATABASE_URL", "postgres://x:x@127.0.0.1:1/x")
            .output(),
    ).await;
    match out {
        Err(_) => Err("执行超时（15s）——可能卡在启动/连接".to_string()),
        Ok(Err(e)) => Err(format!("无法执行（可能缺依赖库）: {e}")),
        Ok(Ok(o)) => {
            let stderr = String::from_utf8_lossy(&o.stderr);
            let low = stderr.to_lowercase();
            // 动态链接器报错 → 不能加载
            if low.contains("error while loading shared libraries") || low.contains("not found") {
                return Err(format!("缺动态库: {}", stderr.lines().next().unwrap_or("")));
            }
            // 段错误/非法指令
            if o.status.code() == Some(139) || o.status.code() == Some(132) {
                return Err("二进制崩溃（段错误/非法指令）".to_string());
            }
            Ok(())
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct IdReq {
    pub id: i64,
}

/// 设为当前使用（同 kind 只能有一个 active）
async fn source_pkg_activate(State(st): State<AppState>, Json(f): Json<IdReq>) -> AResult {
    let kind: Option<String> = sqlx::query_scalar("SELECT kind FROM source_packages WHERE id = $1")
        .bind(f.id).fetch_optional(&st.pool).await?;
    let kind = kind.ok_or_else(|| AppError::not_found("source package not found"))?;
    sqlx::query("UPDATE source_packages SET is_active = false WHERE kind = $1")
        .bind(&kind).execute(&st.pool).await?;
    sqlx::query("UPDATE source_packages SET is_active = true WHERE id = $1")
        .bind(f.id).execute(&st.pool).await?;
    Ok(ok(json!({ "id": f.id, "is_active": true })))
}

async fn source_pkg_delete(State(st): State<AppState>, Json(f): Json<IdReq>) -> AResult {
    let path: Option<String> = sqlx::query_scalar("SELECT path FROM source_packages WHERE id = $1")
        .bind(f.id).fetch_optional(&st.pool).await?;
    if let Some(p) = path {
        if !p.is_empty() { let _ = tokio::fs::remove_file(&p).await; }
    }
    sqlx::query("DELETE FROM source_packages WHERE id = $1")
        .bind(f.id).execute(&st.pool).await?;
    Ok(ok(json!({ "id": f.id })))
}


/// 取 hbbs 公钥：env KEY 优先，否则读挂载的 hbbs 数据卷（/data/id_ed25519.pub 或 KEY_FILE）
async fn hbbs_public_key() -> String {
    if let Ok(k) = std::env::var("KEY") {
        let k = k.trim().to_string();
        if !k.is_empty() { return k; }
    }
    if let Ok(f) = std::env::var("KEY_FILE") {
        let f = f.trim().to_string();
        if !f.is_empty() {
            if let Ok(t) = tokio::fs::read_to_string(&f).await {
                let t = t.trim().to_string();
                if !t.is_empty() { return t; }
            }
        }
    }
    // 挂载的 hbbs 数据卷（compose: rd-hbbs-data:/data:ro）
    for cand in ["/data/id_ed25519.pub", "/app/data/id_ed25519.pub"] {
        if let Ok(t) = tokio::fs::read_to_string(cand).await {
            let t = t.trim().to_string();
            if !t.is_empty() { return t; }
        }
    }
    String::new()
}

/// 取当前服务器配置作为模板（host/key/api/relay）
async fn custom_client_template(State(st): State<AppState>) -> AResult {
    let cfg = &st.cfg;
    let key = hbbs_public_key().await;
    Ok(ok(json!({
        "host": cfg.id_server,
        "key": key,
        "api_server": cfg.api_server,
        "relay_server": cfg.relay_server,
    })))
}

#[derive(Debug, Deserialize)]
pub struct GenCfg {
    #[serde(default)] pub host: String,
    #[serde(default)] pub key: String,
    #[serde(default)] pub api_server: String,
    #[serde(default)] pub relay_server: String,
}

/// 生成配置字符串（客户端可导入的 custom-config 文本）
async fn custom_client_generate(State(st): State<AppState>, Json(f): Json<GenCfg>) -> AResult {
    let cfg = &st.cfg;
    let host = if f.host.is_empty() { cfg.id_server.clone() } else { f.host.clone() };
    let key = if f.key.is_empty() { hbbs_public_key().await } else { f.key.clone() };
    let api = if f.api_server.is_empty() { cfg.api_server.clone() } else { f.api_server.clone() };
    let relay = if f.relay_server.is_empty() { cfg.relay_server.clone() } else { f.relay_server.clone() };
    let text = format!("host={host}\nkey={key}\napi={api}\nrelay={relay}\n");
    Ok(ok(json!({ "config_string": text })))
}

#[derive(Debug, Deserialize)]
pub struct BuildJobCreate {
    #[serde(default)] pub builder: String,
    #[serde(default)] pub brand_name: String,
    #[serde(default)] pub brand_icon: String,
    #[serde(default)] pub platform: String,
    #[serde(default)] pub host: String,
    #[serde(default)] pub key: String,
    #[serde(default)] pub api_server: String,
    #[serde(default)] pub relay_server: String,
    #[serde(default)] pub source_pkg_id: i64,
}

/// 创建构建任务
async fn build_job_create(State(st): State<AppState>, headers: HeaderMap, Json(f): Json<BuildJobCreate>) -> AResult {
    let uid = crate::routes::bearer(&headers)
        .and_then(|t| crate::routes::verify_jwt(&st, &t).ok())
        .unwrap_or(0);
    let cfg = &st.cfg;
    let platform = if f.platform.is_empty() { "windows".to_string() } else { f.platform.clone() };
    let host = if f.host.is_empty() { cfg.id_server.clone() } else { f.host.clone() };
    let key = if f.key.is_empty() { hbbs_public_key().await } else { f.key.clone() };
    let api = if f.api_server.is_empty() { cfg.api_server.clone() } else { f.api_server.clone() };
    let relay = if f.relay_server.is_empty() { cfg.relay_server.clone() } else { f.relay_server.clone() };
    let builder = match f.builder.as_str() {
        "github" | "github_actions" | "actions" => "github".to_string(),
        "local" | "" => "local".to_string(),
        other => other.to_string(),
    };

    // 自动选当前 active 的 client 源码包
    let mut pkg_id = f.source_pkg_id;
    if pkg_id <= 0 {
        pkg_id = sqlx::query_scalar::<_, i64>(
            "SELECT id FROM source_packages WHERE kind='client' AND is_active = true ORDER BY id DESC LIMIT 1",
        ).fetch_optional(&st.pool).await?.unwrap_or(0);
    }

    let id: i64 = sqlx::query_scalar(
        "INSERT INTO build_jobs (brand_name, brand_icon, platform, host, key, api_server, relay_server, source_pkg_id, status, created_by, builder) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,'queued',$9,$10) RETURNING id",
    )
    .bind(&f.brand_name).bind(&f.brand_icon).bind(&platform).bind(&host).bind(&key).bind(&api).bind(&relay).bind(pkg_id).bind(uid).bind(&builder)
    .fetch_one(&st.pool).await?;

    Ok(ok(json!({ "id": id, "status": "queued", "platform": platform, "source_pkg_id": pkg_id, "builder": builder })))
}

/// 构建任务列表
async fn build_job_list(
    State(st): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> AResult {
    let (page_no, page_size) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM build_jobs").fetch_one(&st.pool).await?;
    let rows = sqlx::query(
        "SELECT id, brand_name, platform, builder, status, progress, message, artifact_name, artifact_size, artifacts_json, created_at, updated_at FROM build_jobs ORDER BY id DESC LIMIT $1 OFFSET $2",
    )
    .bind(page_size).bind((page_no - 1) * page_size)
    .fetch_all(&st.pool).await?;
    use sqlx::Row;
    let list: Vec<Value> = rows.iter().map(|r| json!({
        "id": r.get::<i64, _>("id"),
        "brand_name": r.get::<String, _>("brand_name"),
        "platform": r.get::<String, _>("platform"),
        "builder": r.get::<String, _>("builder"),
        "status": r.get::<String, _>("status"),
        "progress": r.get::<i32, _>("progress"),
        "message": r.get::<String, _>("message"),
        "artifact_name": r.get::<String, _>("artifact_name"),
        "artifact_size": r.get::<i64, _>("artifact_size"),
        "artifacts": parse_artifacts_json(&r.get::<String, _>("artifacts_json")),
        "created_at": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at"),
        "updated_at": r.get::<chrono::DateTime<chrono::Utc>, _>("updated_at"),
    })).collect();
    Ok(ok(page(list, total, page_no, page_size)))
}

/// 构建任务详情
async fn build_job_detail(State(st): State<AppState>, Path(id): Path<i64>) -> AResult {
    let row = sqlx::query(
        "SELECT id, brand_name, platform, host, api_server, relay_server, builder, status, progress, message, log, artifact_name, artifact_size, artifacts_json, created_at, updated_at FROM build_jobs WHERE id = $1",
    ).bind(id).fetch_optional(&st.pool).await?
    .ok_or_else(|| AppError::not_found("build job not found"))?;
    use sqlx::Row;
    Ok(ok(json!({
        "id": row.get::<i64, _>("id"),
        "brand_name": row.get::<String, _>("brand_name"),
        "platform": row.get::<String, _>("platform"),
        "host": row.get::<String, _>("host"),
        "api_server": row.get::<String, _>("api_server"),
        "relay_server": row.get::<String, _>("relay_server"),
        "builder": row.get::<String, _>("builder"),
        "status": row.get::<String, _>("status"),
        "progress": row.get::<i32, _>("progress"),
        "message": row.get::<String, _>("message"),
        "log": row.get::<String, _>("log"),
        "artifact_name": row.get::<String, _>("artifact_name"),
        "artifact_size": row.get::<i64, _>("artifact_size"),
        "artifacts": parse_artifacts_json(&row.get::<String, _>("artifacts_json")),
        "created_at": row.get::<chrono::DateTime<chrono::Utc>, _>("created_at"),
        "updated_at": row.get::<chrono::DateTime<chrono::Utc>, _>("updated_at"),
    })))
}

async fn build_job_delete(State(st): State<AppState>, Json(f): Json<IdReq>) -> AResult {
    let path: Option<String> = sqlx::query_scalar("SELECT artifact_path FROM build_jobs WHERE id = $1")
        .bind(f.id).fetch_optional(&st.pool).await?;
    if let Some(p) = path { if !p.is_empty() { let _ = tokio::fs::remove_file(&p).await; } }
    // 多产物：删 artifacts_json 里所有文件
    let aj: Option<String> = sqlx::query_scalar("SELECT artifacts_json FROM build_jobs WHERE id = $1")
        .bind(f.id).fetch_optional(&st.pool).await?;
    if let Some(a) = aj {
        if let Ok(v) = serde_json::from_str::<Vec<serde_json::Value>>(&a) {
            for it in v { if let Some(p) = it.get("path").and_then(|x| x.as_str()) { if !p.is_empty() { let _ = tokio::fs::remove_file(p).await; } } }
        }
    }
    sqlx::query("DELETE FROM build_jobs WHERE id = $1").bind(f.id).execute(&st.pool).await?;
    Ok(ok(json!({ "id": f.id })))
}

fn parse_artifacts_json(s: &str) -> serde_json::Value {
    if s.trim().is_empty() { return json!([]); }
    match serde_json::from_str::<serde_json::Value>(s) {
        Ok(v) if v.is_array() => v,
        _ => json!([]),
    }
}

/// 下载产物
async fn build_job_download(
    State(st): State<AppState>,
    Path(id): Path<i64>,
    Query(q): Query<HashMap<String, String>>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    let row: Option<(String, String, String)> = sqlx::query_as(
        "SELECT artifact_path, artifact_name, artifacts_json FROM build_jobs WHERE id = $1",
    ).bind(id).fetch_optional(&st.pool).await.ok().flatten();
    let (mut path, mut name, aj) = match row { Some(x) => x, None => return (StatusCode::NOT_FOUND, "job not found").into_response() };
    // 如果指定了 ?name= 就在多产物里找
    if let Some(want) = q.get("name") {
        if let Ok(v) = serde_json::from_str::<Vec<serde_json::Value>>(&aj) {
            if let Some(it) = v.iter().find(|x| x.get("name").and_then(|n| n.as_str()) == Some(want.as_str())) {
                if let Some(p) = it.get("path").and_then(|x| x.as_str()) { path = p.to_string(); }
                if let Some(n) = it.get("name").and_then(|x| x.as_str()) { name = n.to_string(); }
            }
        }
    }
    if path.is_empty() {
        return (StatusCode::NOT_FOUND, "artifact not ready").into_response();
    }
    match tokio::fs::read(&path).await {
        Ok(data) => {
            let mut headers = axum::http::HeaderMap::new();
            headers.insert(axum::http::header::CONTENT_TYPE, "application/octet-stream".parse().unwrap());
            let disp = format!("attachment; filename=\"{}\"", name.replace('"', ""));
            headers.insert(axum::http::header::CONTENT_DISPOSITION, disp.parse().unwrap_or("attachment".parse().unwrap()));
            (StatusCode::OK, headers, data).into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "artifact file missing").into_response(),
    }
}


// ==================== P5-1 服务端升级（hbbs / api） ====================

#[derive(serde::Deserialize)]
pub struct UpgradeReq {
    #[serde(default)] pub kind: String,           // hbbs | api
    #[serde(default)] pub source_pkg_id: i64,     // 0 = 用 active server 包
    #[serde(default)] pub version: String,
}

/// 升级任务列表（含当前部署版本）
async fn server_upgrade_list(
    State(st): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> AResult {
    use sqlx::Row;
    let kind = q.get("kind").cloned().unwrap_or_default();
    let rows = if kind.is_empty() {
        sqlx::query("SELECT id, kind, source_pkg_id, version, image_tag, status, progress, message, created_at, updated_at FROM server_upgrades ORDER BY id DESC LIMIT 50")
            .fetch_all(&st.pool).await?
    } else {
        sqlx::query("SELECT id, kind, source_pkg_id, version, image_tag, status, progress, message, created_at, updated_at FROM server_upgrades WHERE kind=$1 ORDER BY id DESC LIMIT 50")
            .bind(&kind).fetch_all(&st.pool).await?
    };
    let list: Vec<Value> = rows.iter().map(|r| json!({
        "id": r.get::<i64, _>("id"),
        "kind": r.get::<String, _>("kind"),
        "source_pkg_id": r.get::<i64, _>("source_pkg_id"),
        "version": r.get::<String, _>("version"),
        "image_tag": r.get::<String, _>("image_tag"),
        "status": r.get::<String, _>("status"),
        "progress": r.get::<i32, _>("progress"),
        "message": r.get::<String, _>("message"),
        "created_at": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at"),
        "updated_at": r.get::<chrono::DateTime<chrono::Utc>, _>("updated_at"),
    })).collect();

    let mut dep: Vec<Value> = sqlx::query("SELECT kind, version, image, updated_at FROM deployed_versions")
        .fetch_all(&st.pool).await.unwrap_or_default()
        .iter().map(|r| json!({
            "kind": r.get::<String, _>("kind"),
            "version": r.get::<String, _>("version"),
            "image": r.get::<String, _>("image"),
            "updated_at": r.get::<chrono::DateTime<chrono::Utc>, _>("updated_at"),
        })).collect();

    // P5-1: api 的「当前部署版本」以容器实际运行的镜像为准（deployed_versions 只在升级任务上报成功时写入，
    // 直接 docker compose 换 tag 时不会更新）。compose 把 API_IMAGE 注入 env。
    if let Ok(img) = std::env::var("API_IMAGE") {
        let img = img.trim().to_string();
        if !img.is_empty() {
            let ver = img.rsplit(':').next().filter(|_| img.contains(':')).unwrap_or("").to_string();
            let mut found = false;
            for d in dep.iter_mut() {
                if d.get("kind").and_then(|k| k.as_str()) == Some("api") {
                    d["image"] = json!(img);
                    if !ver.is_empty() { d["version"] = json!(ver); }
                    found = true;
                }
            }
            if !found {
                dep.push(json!({ "kind": "api", "version": ver, "image": img, "updated_at": chrono::Utc::now() }));
            }
        }
    }

    Ok(ok(json!({ "list": list, "deployed": dep })))
}

/// 创建升级任务
async fn server_upgrade_create(State(st): State<AppState>, headers: HeaderMap, Json(f): Json<UpgradeReq>) -> AResult {
    let uid = crate::routes::bearer(&headers)
        .and_then(|t| crate::routes::verify_jwt(&st, &t).ok())
        .unwrap_or(0);
    let kind = if f.kind.is_empty() { "hbbs".to_string() } else { f.kind.clone() };
    if kind != "hbbs" && kind != "api" {
        return Err(AppError::not_found("kind must be hbbs or api"));
    }
    let mut pkg_id = f.source_pkg_id;
    let mut ver = f.version.clone();
    if kind == "hbbs" && pkg_id <= 0 {
        pkg_id = sqlx::query_scalar::<_, i64>(
            "SELECT id FROM source_packages WHERE kind='server' AND is_active=true ORDER BY id DESC LIMIT 1",
        ).fetch_optional(&st.pool).await?.unwrap_or(0);
    }
    if ver.is_empty() && pkg_id > 0 {
        ver = sqlx::query_scalar::<_, String>("SELECT version FROM source_packages WHERE id=$1")
            .bind(pkg_id).fetch_optional(&st.pool).await?.unwrap_or_default();
    }
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO server_upgrades (kind, source_pkg_id, version, status, created_by) VALUES ($1,$2,$3,'queued',$4) RETURNING id",
    ).bind(&kind).bind(pkg_id).bind(&ver).bind(uid).fetch_one(&st.pool).await?;
    Ok(ok(json!({ "id": id, "kind": kind, "status": "queued", "source_pkg_id": pkg_id, "version": ver })))
}

/// 升级任务详情
async fn server_upgrade_detail(State(st): State<AppState>, Path(id): Path<i64>) -> AResult {
    use sqlx::Row;
    let row = sqlx::query(
        "SELECT id, kind, source_pkg_id, version, image_tag, status, progress, message, log, created_at, updated_at FROM server_upgrades WHERE id=$1",
    ).bind(id).fetch_optional(&st.pool).await?
    .ok_or_else(|| AppError::not_found("upgrade job not found"))?;
    Ok(ok(json!({
        "id": row.get::<i64, _>("id"),
        "kind": row.get::<String, _>("kind"),
        "source_pkg_id": row.get::<i64, _>("source_pkg_id"),
        "version": row.get::<String, _>("version"),
        "image_tag": row.get::<String, _>("image_tag"),
        "status": row.get::<String, _>("status"),
        "progress": row.get::<i32, _>("progress"),
        "message": row.get::<String, _>("message"),
        "log": row.get::<String, _>("log"),
        "created_at": row.get::<chrono::DateTime<chrono::Utc>, _>("created_at"),
        "updated_at": row.get::<chrono::DateTime<chrono::Utc>, _>("updated_at"),
    })))
}

/// 删除升级任务
async fn server_upgrade_delete(State(st): State<AppState>, Json(f): Json<IdReq>) -> AResult {
    sqlx::query("DELETE FROM server_upgrades WHERE id=$1").bind(f.id).execute(&st.pool).await?;
    Ok(ok(json!({ "id": f.id })))
}

// ==================== 131 升级执行器（agent）用的接口 ====================

/// 取一个 queued 的升级任务，并置为 running（131 的 agent 轮询用）
async fn server_upgrade_next(State(st): State<AppState>) -> AResult {
    use sqlx::Row;
    let row = sqlx::query(
        "SELECT id, kind, source_pkg_id, version FROM server_upgrades WHERE status='queued' ORDER BY id ASC LIMIT 1",
    ).fetch_optional(&st.pool).await?;
    let Some(row) = row else { return Ok(ok(json!({ "job": null }))); };
    let id: i64 = row.get("id");
    // 抢占：只有 status 还是 queued 才能置 running（防并发）
    let n = sqlx::query("UPDATE server_upgrades SET status='running', progress=5, message='已分配执行器', updated_at=now() WHERE id=$1 AND status='queued'")
        .bind(id).execute(&st.pool).await?.rows_affected();
    if n == 0 { return Ok(ok(json!({ "job": null }))); }
    Ok(ok(json!({ "job": {
        "id": id,
        "kind": row.get::<String, _>("kind"),
        "source_pkg_id": row.get::<i64, _>("source_pkg_id"),
        "version": row.get::<String, _>("version"),
    }})))
}

#[derive(serde::Deserialize)]
pub struct UpgradeReport {
    #[serde(default)] pub id: i64,
    #[serde(default)] pub status: String,     // running | success | failed
    #[serde(default)] pub progress: i32,
    #[serde(default)] pub message: String,
    #[serde(default)] pub log: String,
    #[serde(default)] pub image_tag: String,
}

/// 上报升级进度/结果
async fn server_upgrade_report(State(st): State<AppState>, Json(f): Json<UpgradeReport>) -> AResult {
    let status = if f.status.is_empty() { "running".to_string() } else { f.status.clone() };
    if !["running", "success", "failed"].contains(&status.as_str()) {
        return Err(AppError::not_found("bad status"));
    }
    sqlx::query(
        "UPDATE server_upgrades SET status=$1, progress=$2, message=$3, log=$4, image_tag=CASE WHEN $5='' THEN image_tag ELSE $5 END, updated_at=now() WHERE id=$6",
    ).bind(&status).bind(f.progress).bind(&f.message).bind(&f.log).bind(&f.image_tag).bind(f.id)
    .execute(&st.pool).await?;
    // 成功：记到 deployed_versions
    if status == "success" && f.id > 0 {
        let row: Option<(String, String)> = sqlx::query_as("SELECT kind, image_tag FROM server_upgrades WHERE id=$1")
            .bind(f.id).fetch_optional(&st.pool).await.ok().flatten();
        if let Some((kind, tag)) = row {
            let _ = sqlx::query(
                "INSERT INTO deployed_versions (kind, version, image, updated_at) VALUES ($1, $2, $3, now()) ON CONFLICT (kind) DO UPDATE SET version=EXCLUDED.version, image=EXCLUDED.image, updated_at=now()",
            ).bind(&kind).bind(&f.message).bind(&tag).execute(&st.pool).await;
        }
    }
    Ok(ok(json!({ "id": f.id, "status": status })))
}

/// 下载源码包（给 131 升级执行器用）
async fn source_pkg_download(
    State(st): State<AppState>,
    Path(id): Path<i64>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT path, filename FROM source_packages WHERE id = $1",
    ).bind(id).fetch_optional(&st.pool).await.ok().flatten();
    let (path, name) = match row { Some(x) => x, None => return (StatusCode::NOT_FOUND, "pkg not found").into_response() };
    if path.is_empty() { return (StatusCode::NOT_FOUND, "pkg path empty").into_response(); }
    match tokio::fs::read(&path).await {
        Ok(data) => {
            let mut headers = axum::http::HeaderMap::new();
            headers.insert(axum::http::header::CONTENT_TYPE, "application/octet-stream".parse().unwrap());
            let disp = format!("attachment; filename=\"{}\"", name.replace('"', ""));
            headers.insert(axum::http::header::CONTENT_DISPOSITION, disp.parse().unwrap_or("attachment".parse().unwrap()));
            (StatusCode::OK, headers, data).into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "pkg file missing").into_response(),
    }
}

// ---------- P5-1 GitHub 设置（P5-1-github） ----------

#[derive(serde::Deserialize)]
pub struct GithubConfigReq {
    #[serde(default)] pub repo: String,
    #[serde(default)] pub token: String,
    #[serde(default)] pub workflow: String,
    #[serde(default)] pub proxy_enabled: Option<bool>,
    #[serde(default)] pub proxy_scheme: String,
    #[serde(default)] pub proxy_host: String,
    #[serde(default)] pub proxy_port: i32,
    #[serde(default)] pub proxy_user: String,
    #[serde(default)] pub proxy_pass: String,
}

/// 取 GitHub 配置（token/pass 掩码返回）
async fn github_current(State(st): State<AppState>) -> AResult {
    use sqlx::Row;
    let row = sqlx::query(
        "SELECT repo, token, workflow, proxy_enabled, proxy_scheme, proxy_host, proxy_port, proxy_user, proxy_pass, ssh_public_key FROM github_config ORDER BY id LIMIT 1",
    ).fetch_optional(&st.pool).await?;
    match row {
        Some(r) => {
            let token: String = r.get("token");
            let pass: String = r.get("proxy_pass");
            Ok(ok(json!({
                "configured": true,
                "repo": r.get::<String, _>("repo"),
                "token_set": !token.is_empty(),
                "token_mask": mask_secret(&token),
                "workflow": r.get::<String, _>("workflow"),
                "proxy_enabled": r.get::<bool, _>("proxy_enabled"),
                "proxy_scheme": r.get::<String, _>("proxy_scheme"),
                "proxy_host": r.get::<String, _>("proxy_host"),
                "proxy_port": r.get::<i32, _>("proxy_port"),
                "proxy_user": r.get::<String, _>("proxy_user"),
                "proxy_pass_set": !pass.is_empty(),
                "proxy_pass_mask": mask_secret(&pass),
                "ssh_public_key": r.get::<String, _>("ssh_public_key"),
            })))
        }
        None => Ok(ok(json!({ "configured": false, "repo": "", "token_set": false, "workflow": "", "proxy_enabled": false, "proxy_scheme": "http", "proxy_host": "", "proxy_port": 0, "proxy_user": "", "proxy_pass_set": false, "ssh_public_key": "" }))),
    }
}

fn mask_secret(s: &str) -> String {
    if s.is_empty() { return String::new(); }
    let dec = crate::crypto::decrypt_password(s);   // 解出真实值再掩码
    let raw = if dec.is_empty() { s.to_string() } else { dec };
    let n = raw.chars().count();
    if n <= 8 { return "*".repeat(n); }
    let head: String = raw.chars().take(4).collect();
    let tail: String = raw.chars().skip(n - 4).collect();
    format!("{head}…{tail}")
}

/// 保存 GitHub 配置
async fn github_save(State(st): State<AppState>, Json(f): Json<GithubConfigReq>) -> AResult {
    let repo = if f.repo.trim().is_empty() { "575700808/zephdesk".to_string() } else { f.repo.trim().to_string() };
    let scheme = if f.proxy_scheme.is_empty() { "http".to_string() } else { f.proxy_scheme.trim().to_lowercase() };
    if !["http", "https", "socks5", "socks5h"].contains(&scheme.as_str()) {
        return Err(AppError::bad("proxy_scheme 仅支持 http / https / socks5"));
    }
    let enabled = f.proxy_enabled.unwrap_or(false);
    if enabled && f.proxy_host.trim().is_empty() {
        return Err(AppError::bad("启用代理时 proxy_host 不能为空"));
    }
    let token = crate::crypto::encrypt_password(&f.token);
    let pass = crate::crypto::encrypt_password(&f.proxy_pass);
    let existing: Option<i64> = sqlx::query_scalar("SELECT id FROM github_config ORDER BY id LIMIT 1")
        .fetch_optional(&st.pool).await?;
    match existing {
        Some(id) => {
            sqlx::query(
                "UPDATE github_config SET repo=$1, token=CASE WHEN $2='' THEN token ELSE $2 END, workflow=$3, proxy_enabled=$4, proxy_scheme=$5, proxy_host=$6, proxy_port=$7, proxy_user=$8, proxy_pass=CASE WHEN $9='' THEN proxy_pass ELSE $9 END, updated_at=now() WHERE id=$10",
            ).bind(&repo).bind(&token).bind(&f.workflow).bind(enabled).bind(&scheme)
              .bind(&f.proxy_host).bind(f.proxy_port).bind(&f.proxy_user).bind(&pass).bind(id)
              .execute(&st.pool).await?;
        }
        None => {
            sqlx::query(
                "INSERT INTO github_config (repo, token, workflow, proxy_enabled, proxy_scheme, proxy_host, proxy_port, proxy_user, proxy_pass) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)",
            ).bind(&repo).bind(&token).bind(&f.workflow).bind(enabled).bind(&scheme)
              .bind(&f.proxy_host).bind(f.proxy_port).bind(&f.proxy_user).bind(&pass)
              .execute(&st.pool).await?;
        }
    }
    Ok(ok(json!({ "saved": true })))
}

/// 生成 SSH 密钥对（ed25519），公钥返回 + 私钥加密存库
async fn github_gen_ssh_key(State(st): State<AppState>) -> AResult {
    let tmpdir = std::env::temp_dir().join(format!("ghkey-{}", uuid::Uuid::new_v4()));
    let keypath = tmpdir.join("id_ed25519");
    let _ = std::fs::create_dir_all(&tmpdir);
    let out = std::process::Command::new("ssh-keygen")
        .args(["-t", "ed25519", "-N", "", "-C", "zephdesk-github", "-f"])
        .arg(&keypath)
        .output()
        .map_err(|e| AppError::internal(format!("ssh-keygen 执行失败: {e}")))?;
    if !out.status.success() {
        let _ = std::fs::remove_dir_all(&tmpdir);
        return Err(AppError::internal(format!("ssh-keygen 失败: {}", String::from_utf8_lossy(&out.stderr))));
    }
    let priv_key = std::fs::read_to_string(&keypath).unwrap_or_default();
    let pub_key = std::fs::read_to_string(keypath.with_extension("pub")).unwrap_or_default().trim().to_string();
    let _ = std::fs::remove_dir_all(&tmpdir);
    let priv_enc = crate::crypto::encrypt_password(&priv_key);
    // 更新/插入到配置行
    let existing: Option<i64> = sqlx::query_scalar("SELECT id FROM github_config ORDER BY id LIMIT 1")
        .fetch_optional(&st.pool).await?;
    match existing {
        Some(id) => {
            sqlx::query("UPDATE github_config SET ssh_private_key=$1, ssh_public_key=$2, updated_at=now() WHERE id=$3")
                .bind(&priv_enc).bind(&pub_key).bind(id).execute(&st.pool).await?;
        }
        None => {
            sqlx::query("INSERT INTO github_config (repo, ssh_private_key, ssh_public_key) VALUES ($1,$2,$3)")
                .bind("575700808/zephdesk").bind(&priv_enc).bind(&pub_key).execute(&st.pool).await?;
        }
    }
    Ok(ok(json!({ "public_key": pub_key, "hint": "复制公钥 → GitHub Settings → SSH keys → New SSH key" })))
}
