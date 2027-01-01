use std::collections::HashMap;

use sqlx::Row;
use axum::{
    extract::ConnectInfo,
    extract::{Path, Query, State},
    http::HeaderMap,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::models::*;
use crate::routes::{bearer, ok, page, pagination, AppError, AppResult};
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(index))
        .route("/branding", get(branding_get))
        .route("/version", get(version))
        .route("/heartbeat", post(heartbeat))
        .route("/peer_access", get(peer_access_check))
        .route("/login-options", get(login_options))
        .route("/login", post(login))
        .route("/auth/oidc/login", get(oidc_login))
        .route("/auth/oidc/callback", get(oidc_callback))
        .route("/logout", post(logout))
        .route("/user/info", get(user_info))
        .route("/currentUser", post(user_info))
        .route("/users", get(users))
        .route("/peers", get(peers))
        .route("/device-group/accessible", get(device_group_accessible))
        .route("/ab", get(ab_get).post(ab_update))
        .route("/ab/personal", get(ab_personal).post(ab_personal))
        .route("/ab/settings", get(ab_settings).post(ab_settings))
        .route("/ab/shared/profiles", get(ab_shared_profiles).post(ab_shared_profiles))
        .route("/ab/peers", get(ab_peers).post(ab_peers))
        .route("/ab/tags/{guid}", get(ab_tags).post(ab_tags))
        .route("/ab/peer/add/{guid}", get(ab_peer_add).post(ab_peer_add))
        .route("/ab/peer/{guid}", axum::routing::delete(ab_peer_del))
        .route("/ab/peer/update/{guid}", axum::routing::put(ab_peer_update))
        .route("/ab/tag/add/{guid}", get(ab_tag_add).post(ab_tag_add))
        .route("/ab/tag/rename/{guid}", axum::routing::put(ab_tag_rename))
        .route("/ab/tag/update/{guid}", axum::routing::put(ab_tag_update))
        .route("/ab/tag/{guid}", axum::routing::delete(ab_tag_del))
        .route("/shared-peer", get(shared_peer).post(shared_peer))
        .route("/lic/wc", get(lic_wc))
        .route("/lic", get(lic_wc))
        .route("/server-config", post(server_config))
        .route("/server-config-v2", post(server_config))
        .route("/sysinfo", post(sysinfo))
        .route("/sysinfo_ver", post(sysinfo_ver))
        .route("/audit/conn", post(audit_conn))
        .route("/audit/file", post(audit_file))
}

/// hbbs punch 前的 ACL 查询：user_id 对 peer_id 有无连接权限（0=无）
async fn peer_access_check(
    State(st): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    Query(q): Query<HashMap<String, String>>,
) -> Result<Json<Value>, AppError> {
    // 内部端点：hbbs punch 前的 ACL 查询。
    // 信任来源 = 私有网段（docker compose 网络 / 内网），不带 token；
    // 只返回 allowed 布尔，无敏感数据。公网来源一律拒绝。
    let ip = peer.ip();
    let trusted = match ip {
        std::net::IpAddr::V4(v4) => v4.is_private() || v4.is_loopback(),
        std::net::IpAddr::V6(_) => true, // docker 网络 IPv6
    };
    if !trusted {
        return Ok(Json(json!({ "allowed": false, "reason": "forbidden_source" })));
    }
    let peer_id = q.get("peer_id").cloned().unwrap_or_default();
    let user_id = q.get("user_id").and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
    if peer_id.is_empty() || user_id == 0 {
        return Ok(Json(json!({ "allowed": false, "reason": "bad_params" })));
    }
    let perm = crate::routes::admin::check_peer_access(&st, &peer_id, user_id).await;
    Ok(Json(json!({ "allowed": perm > 0, "perm": perm })))
}

async fn index() -> Json<Value> {
    ok(json!("Hello"))
}

async fn version() -> Json<Value> {
    ok(json!("2.7"))
}

#[derive(Debug, Default, Deserialize)]
pub struct HeartbeatReq {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub uuid: String,
    #[serde(default)]
    pub ver: i64,
}

async fn heartbeat(State(st): State<AppState>, Json(req): Json<HeartbeatReq>) -> Json<Value> {
    if req.uuid.is_empty() || req.id.is_empty() {
        return Json(json!({}));
    }
    let _ = sqlx::query(
        "UPDATE peers SET last_online_time = $1 WHERE id = $2 AND uuid = $3",
    )
    .bind(chrono::Utc::now().timestamp())
    .bind(&req.id)
    .bind(&req.uuid)
    .execute(&st.pool)
    .await;
    Json(json!({}))
}

async fn login_options(State(st): State<AppState>) -> Json<Value> {
    let enabled: Option<bool> = sqlx::query_scalar::<_, bool>(
        "SELECT enabled FROM oidc_config ORDER BY id LIMIT 1",
    )
    .fetch_optional(&st.pool)
    .await
    .ok()
    .flatten();
    if enabled.unwrap_or(false) {
        Json(json!([{"type": "oidc", "name": "OIDC", "login_url": "/api/auth/oidc/login"}]))
    } else {
        Json(json!([]))
    }
}

#[derive(Debug, Deserialize)]
pub struct LoginForm {
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub uuid: String,
    #[serde(default, alias = "deviceInfo")]
    pub device_info: DeviceInfo,
}

#[derive(Debug, Default, Deserialize)]
pub struct DeviceInfo {
    #[serde(default, rename = "type")]
    pub client_type: String,
    #[serde(default)]
    pub os: String,
    #[serde(default)]
    pub name: String,
}

pub async fn record_login_fail(pool: &sqlx::PgPool, client: &str, platform: &str, ip: &str, username: &str) {
    let _ = sqlx::query(
        "INSERT INTO login_logs (user_id, client, device_id, uuid, ip, type, platform) VALUES (0,$1,'',$2,$3,'fail',$4)",
    )
    .bind(client)
    .bind(username)
    .bind(ip)
    .bind(platform)
    .execute(pool)
    .await;
}

async fn login(
    State(st): State<AppState>,
    headers: HeaderMap,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    Json(f): Json<LoginForm>,
) -> Result<Json<Value>, AppError> {
    // D批1：客户端协议登录限速（与 console 同策略：5 分钟 10 次失败）
    if st.login_fail_count(&f.username).await >= 10 {
        return Err(AppError { status: axum::http::StatusCode::TOO_MANY_REQUESTS, message: "TooManyAttempts".into() });
    }
    let ua = headers.get("user-agent").and_then(|v| v.to_str().ok()).unwrap_or("");
    let client = if headers.get("referer").is_some() || ua.contains("Mozilla") {
        "webclient".to_string()
    } else if f.device_info.client_type.is_empty() {
        "app".to_string()
    } else {
        f.device_info.client_type.clone()
    };
    let ua_lower = ua.to_lowercase();
    let platform = if !f.device_info.os.is_empty() {
        f.device_info.os.clone()
    } else if ua_lower.contains("windows") {
        "windows".to_string()
    } else if ua_lower.contains("mac os") || ua_lower.contains("macintosh") {
        "macos".to_string()
    } else if ua_lower.contains("android") {
        "android".to_string()
    } else if ua_lower.contains("iphone") || ua_lower.contains("ipad") {
        "ios".to_string()
    } else if ua_lower.contains("linux") {
        "linux".to_string()
    } else {
        "unknown".to_string()
    };
    let ip = headers.get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .or_else(|| headers.get("x-real-ip").and_then(|v| v.to_str().ok()).map(|v| v.to_string()))
        .unwrap_or_else(|| peer.ip().to_string());
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE username = $1 LIMIT 1",
    )
    .bind(&f.username)
    .fetch_optional(&st.pool)
    .await?;

    let user = match user {
        Some(u) if !u.password.is_empty() && { let (ok, up) = crate::pwd::verify(&u.password, &f.password); if ok && up { crate::pwd::upgrade(&st.pool, u.id, &f.password).await; } ok } => u,
        _ => {
            let _ = st.note_login_fail(&f.username).await;
            record_login_fail(&st.pool, &client, &platform, &ip, &f.username).await;
            return Err(AppError::bad("UsernameOrPasswordError"));
        }
    };

    if user.status != 1 {
        record_login_fail(&st.pool, &client, &platform, &ip, &f.username).await;
        return Err(AppError::bad("UserDisabled"));
    }


    let _ = st.clear_login_fail(&f.username).await;

    let now = chrono::Utc::now().timestamp();
    let exp = now + 7 * 24 * 3600;
    let token = crate::routes::sign_jwt(&st.cfg.jwt_key, user.id, 7 * 24 * 3600);

    let _ = sqlx::query(
        "INSERT INTO user_tokens (user_id, device_uuid, device_id, token, expired_at) VALUES ($1,$2,$3,$4,$5)",
    )
    .bind(user.id)
    .bind(&f.uuid)
    .bind(&f.id)
    .bind(&token)
    .bind(exp)
    .execute(&st.pool)
    .await;

    let _ = sqlx::query(
        "INSERT INTO login_logs (user_id, client, device_id, uuid, ip, type, platform) VALUES ($1,$2,$3,$4,$5,$6,$7)",
    )
    .bind(user.id)
    .bind(&client)
    .bind(&f.id)
    .bind(&f.uuid)
    .bind(&ip)
    .bind("account")
    .bind(&platform)
    .execute(&st.pool)
    .await;

    // WebClient(Flutter) 登录成功后读的是 user.name / user.display_name
    // （见 main.dart.js：b.user.name / b.user.display_name / b.user.avatar / b.user.status）
    // user_payload 只有 username / nickname，这里补别名，username 保持兼容 admin 前端。
    let mut user_obj = user_payload(&user);
    if let Some(obj) = user_obj.as_object_mut() {
        // is_admin 按角色派生（RustDesk 协议的唯一权限位）
        let p = crate::perm::perms_of(&st, &user).await;
        let derived = p.get("super_admin").and_then(|v| v.as_bool()).unwrap_or(false)
            || p.get("devices.edit").and_then(|v| v.as_bool()).unwrap_or(false);
        obj.insert("is_admin".into(), json!(user.is_admin || derived));
        obj.insert("name".into(), json!(user.username));
        obj.insert(
            "display_name".into(),
            json!(if user.nickname.is_empty() { user.username.clone() } else { user.nickname.clone() }),
        );
        obj.insert("note".into(), json!(user.remark));
    }
    Ok(Json(json!({
        "access_token": token,
        "type": "access_token",
        "user": user_obj,
    })))
}

fn user_payload(u: &User) -> Value {
    json!({
        "id": u.id,
        "username": u.username,
        "email": u.email,
        "nickname": u.nickname,
        "avatar": u.avatar,
        "group_id": u.group_id,
        // RustDesk 协议只有 is_admin 布尔位（客户端显示管理入口用）。
        // 按角色派生：super_admin / 管理员角色 → true；其余 false。
        // role 的细粒度权限只在 console（/api/admin/*）生效，与客户端无关。
        "is_admin": u.is_admin,
        "status": u.status,
        "remark": u.remark,
        "must_change_pwd": u.must_change_pwd,
    })
}

async fn logout(State(st): State<AppState>, headers: HeaderMap) -> Json<Value> {
    if let Some(token) = bearer(&headers) {
        let _ = sqlx::query("DELETE FROM user_tokens WHERE token = $1")
            .bind(&token)
            .execute(&st.pool)
            .await;
    }
    Json(json!(null))
}

async fn current_user(st: &AppState, headers: &HeaderMap) -> Result<Option<User>, AppError> {
    let token = match bearer(headers) {
        Some(t) => t,
        None => return Ok(None),
    };
    if let Ok(uid) = crate::routes::verify_jwt(st, &token) {
        if uid > 0 {
            let u = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
                .bind(uid)
                .fetch_optional(&st.pool)
                .await?;
            if let Some(u) = u {
                if u.status != 1 {
                    return Ok(None);
                }
                return Ok(Some(u));
            }
        }
    }
    let ut = sqlx::query_as::<_, UserToken>("SELECT * FROM user_tokens WHERE token = $1 LIMIT 1")
        .bind(&token)
        .fetch_optional(&st.pool)
        .await?;
    if let Some(ut) = ut {
        let u = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
            .bind(ut.user_id)
            .fetch_optional(&st.pool)
            .await?;
        return Ok(u.filter(|x| x.status == 1));
    }
    Ok(None)
}

async fn user_info(State(st): State<AppState>, headers: HeaderMap) -> Result<Json<Value>, AppError> {
    match current_user(&st, &headers).await? {
        Some(u) => {
            // WebClient(Flutter) 的 /api/currentUser 解析器读的是 name / display_name
            // （见 main.dart.js 的 ban()：name, display_name, avatar, email, note, verifier, status, is_admin）
            // 我们库里是 username / nickname，这里做一次别名映射，username 保持不变兼容旧前端。
            let mut v = user_payload(&u);
            if let Some(obj) = v.as_object_mut() {
                let p = crate::perm::perms_of(&st, &u).await;
                let derived = p.get("super_admin").and_then(|x| x.as_bool()).unwrap_or(false)
                    || p.get("devices.edit").and_then(|x| x.as_bool()).unwrap_or(false);
                obj.insert("is_admin".into(), json!(u.is_admin || derived));
                let name = u.username.clone();
                let display = if u.nickname.is_empty() { u.username.clone() } else { u.nickname.clone() };
                obj.insert("name".into(), json!(name));
                obj.insert("display_name".into(), json!(display));
                obj.insert("note".into(), json!(u.remark));
            }
            Ok(Json(v))
        }
        None => Err(AppError::unauthorized("Please login first")),
    }
}

async fn users(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Result<Json<Value>, AppError> {
    let _u = require_user(&st, &headers).await?;
    let (page_no, page_size) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&st.pool)
        .await?;
    let rows = sqlx::query_as::<_, User>(
        "SELECT * FROM users ORDER BY id LIMIT $1 OFFSET $2",
    )
    .bind(page_size)
    .bind((page_no - 1) * page_size)
    .fetch_all(&st.pool)
    .await?;
    let list: Vec<Value> = rows.iter().map(user_payload).collect();
    Ok(ok(page(list, total, page_no, page_size)))
}

async fn peers(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Result<Json<Value>, AppError> {
    let u = require_user(&st, &headers).await?;
    let (page_no, page_size) = pagination(&q);
    // 与地址簿一致的范围过滤：超管→全部；部门管理员→本部门树下的用户；普通用户→自己。
    // （之前是 `SELECT * FROM peers` 无过滤 → 任何登录用户都能列出全部设备）
    let scope = ab_scope_user_ids(&st, &u).await;
    let (total, rows) = match scope {
        None => {
            let total: i64 = sqlx::query_scalar("SELECT count(*) FROM peers")
                .fetch_one(&st.pool).await?;
            let rows = sqlx::query_as::<_, Peer>(
                "SELECT * FROM peers ORDER BY row_id LIMIT $1 OFFSET $2",
            )
            .bind(page_size).bind((page_no - 1) * page_size)
            .fetch_all(&st.pool).await?;
            (total, rows)
        }
        Some(ids) => {
            let total: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM peers WHERE user_id = ANY($1)",
            )
            .bind(&ids).fetch_one(&st.pool).await?;
            let rows = sqlx::query_as::<_, Peer>(
                "SELECT * FROM peers WHERE user_id = ANY($1) ORDER BY row_id LIMIT $2 OFFSET $3",
            )
            .bind(&ids).bind(page_size).bind((page_no - 1) * page_size)
            .fetch_all(&st.pool).await?;
            (total, rows)
        }
    };
    Ok(ok(page(rows, total, page_no, page_size)))
}

async fn device_group_accessible(
    State(st): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> Result<Json<Value>, AppError> {
    let (page_no, page_size) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM device_groups")
        .fetch_one(&st.pool)
        .await?;
    let rows = sqlx::query_as::<_, DeviceGroup>(
        "SELECT * FROM device_groups ORDER BY id LIMIT $1 OFFSET $2",
    )
    .bind(page_size)
    .bind((page_no - 1) * page_size)
    .fetch_all(&st.pool)
    .await?;
    Ok(ok(page(rows, total, page_no, page_size)))
}

// ---------- address book ----------


/// 把 AddressBook 行转成 WebClient 期望的 peer JSON（camelCase 字段）
pub async fn build_ab_peers(st: &AppState, rows: &[AddressBook]) -> Vec<Value> {
    // 实时在线状态：以 peers 表 last_online_time（120 秒内）为准，不再用静态列
    let now = chrono::Utc::now().timestamp();
    let online_rows = sqlx::query(
        "SELECT id, last_online_time, os, hostname, username, mac, board, disks, gpu, nics FROM peers",
    )
    .bind(now - 120)
    .fetch_all(&st.pool)
    .await
    .unwrap_or_default();
    let mut online_map: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
    let mut info_map: std::collections::HashMap<String, (String, String, String)> = std::collections::HashMap::new();
    let mut hw_map: std::collections::HashMap<String, (String, String, String, String)> = std::collections::HashMap::new();
    let mut nics_map: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for r in &online_rows {
        let id: String = r.get("id");
        online_map.insert(id.clone(), true);
        let os: String = r.get("os");
        // 存完整 os（如 "ubuntu / Linux 26.04"）：platform 判定用包含匹配，覆盖各 Linux 发行版名
        let family = os;
        let hostname: String = r.get("hostname");
        let uname: String = r.get("username");
        let mac: String = r.get("mac");
        let board: String = r.get("board");
        let disks: String = r.get("disks");
        let gpu: String = r.get("gpu");
        let nics_v: String = r.get("nics");
        nics_map.insert(id.clone(), nics_v);
        hw_map.insert(id.clone(), (mac, board, disks, gpu));
        info_map.insert(id, (family, hostname, uname));
    }
    rows.iter().map(|r| {
        let tags_val: Value = serde_json::from_str(&r.tags).unwrap_or(json!([]));
        let fam = if r.platform.is_empty() {
            info_map.get(&r.id).map(|x| x.0.clone()).unwrap_or_default().to_lowercase()
        } else {
            r.platform.clone().to_lowercase()
        };
        // r.platform 非空 = 客户端上报标准值（linux/windows/macos/android）；
        // 空 = peers.os 完整串（"ubuntu / Linux 26.04"），发行版名千差万别，用包含匹配
        let platform_val = if fam.contains("android") {
            "Android".to_string()
        } else if fam.contains("linux") {
            "Linux".to_string()
        } else if fam.contains("mac") {
            "Mac OS".to_string()
        } else {
            "Windows".to_string()
        };
        json!({
            "id": r.id,
            "row_id": r.row_id,
            "user_id": r.user_id,
            "hash": r.hash,
            "password": crate::crypto::decrypt_password(&r.password),
            "username": if r.username.is_empty() { info_map.get(&r.id).map(|x| x.2.clone()).unwrap_or_default() } else { r.username.clone() },
            "hostname": if r.hostname.is_empty() { info_map.get(&r.id).map(|x| x.1.clone()).unwrap_or_default() } else { r.hostname.clone() },
            "mac": hw_map.get(&r.id).map(|x| x.0.clone()).unwrap_or_default(),
            "board": hw_map.get(&r.id).map(|x| x.1.clone()).unwrap_or_default(),
            "disks": hw_map.get(&r.id).map(|x| x.2.clone()).unwrap_or_default(),
            "gpu": hw_map.get(&r.id).map(|x| x.3.clone()).unwrap_or_default(),
            "nics": serde_json::from_str::<serde_json::Value>(&nics_map.get(&r.id).cloned().unwrap_or_default()).unwrap_or(json!([])),
            "platform": platform_val,
            "alias": r.alias,
            "tags": tags_val,
            "forceAlwaysRelay": r.force_always_relay,
            "rdpPort": r.rdp_port,
            "rdpUsername": r.rdp_username,
            "loginName": r.login_name,
            "online": online_map.get(&r.id).copied().unwrap_or(false),
            "collection_id": r.collection_id,
        })
    }).collect()
}

/// 递归取部门树下所有部门 id（含自身）
async fn department_subtree(st: &AppState, root: i64) -> Vec<i64> {
    let mut out: Vec<i64> = Vec::new();
    let mut queue: Vec<i64> = vec![root];
    let mut guard = 0;
    while let Some(d) = queue.pop() {
        if out.contains(&d) || guard > 1000 { continue; }
        out.push(d);
        guard += 1;
        if let Ok(kids) = sqlx::query_scalar::<_, i64>(
            "SELECT id FROM departments WHERE parent_id = $1",
        ).bind(d).fetch_all(&st.pool).await {
            for k in kids { queue.push(k); }
        }
    }
    out
}

/// 当前用户能看到哪些 user_id 的地址簿：
/// - 超管 / is_admin 无 role → None（全部）
/// - 有 devices.view（全局查看，非 super_admin）→ 部门管理员：本部门树下的用户 id 列表
/// - 其他 → Some(vec![自己])
async fn ab_scope_user_ids(st: &AppState, u: &User) -> Option<Vec<i64>> {
    let super_admin = crate::perm::is_super(st, u).await
        || (u.is_admin && u.role_id == 0);
    if super_admin { return None; }
    if crate::perm::has_perm(st, u, crate::perm::DEVICES_VIEW).await {
        // 部门管理员：本部门（含子部门）下的用户
        if u.department_id <= 0 { return Some(vec![u.id]); }
        let depts = department_subtree(st, u.department_id).await;
        let ids: Vec<i64> = sqlx::query_scalar(
            "SELECT id FROM users WHERE department_id = ANY($1)",
        ).bind(&depts).fetch_all(&st.pool).await.unwrap_or_default();
        let mut out = ids;
        if !out.contains(&u.id) { out.push(u.id); }
        return Some(out);
    }
    Some(vec![u.id])
}

async fn ab_get(State(st): State<AppState>, headers: HeaderMap) -> Result<Json<Value>, AppError> {
    let u = require_user(&st, &headers).await?;
    // 地址簿可见范围（权限 + 组织架构）：
    //   超管/管理员(无role) → 全部
    //   部门管理员（有 devices.view 非 super_admin）→ 本部门树下的用户
    //   普通用户 → 只看自己
    let rows = match ab_scope_user_ids(&st, &u).await {
        None => sqlx::query_as::<_, AddressBook>(
            "SELECT * FROM address_books ORDER BY row_id",
        )
        .fetch_all(&st.pool)
        .await?,
        Some(ids) => sqlx::query_as::<_, AddressBook>(
            "SELECT * FROM address_books WHERE user_id = ANY($1) ORDER BY row_id",
        )
        .bind(&ids)
        .fetch_all(&st.pool)
        .await?,
    };

    // WebClient(Flutter) 的地址簿解析（main.dart.js: aJw()）期望的 JSON 结构：
    //   { "tags": [...], "peers": [ { id, hash, password, username, hostname, platform,
    //       alias, tags: [...], forceAlwaysRelay, rdpPort, rdpUsername, loginName, ... } ],
    //     "tag_colors": "<json string>" }
    // 字段是 camelCase（不是 DB 的下划线命名）。之前我们返回 {list,total} → peers 找不到 →
    // WebClient 显示「地址簿内无被控端」。
    let peers = build_ab_peers(&st, &rows).await;
    // 顶层 tags：客户端标签色板/过滤列表 —— 聚合该用户所有条目的去重标签
    let user_ids: Vec<i64> = rows.iter().map(|r| r.user_id).collect();
    let mut all_tags: Vec<String> = Vec::new();
    if !user_ids.is_empty() {
        let tag_rows: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT jsonb_array_elements_text(tags::jsonb) FROM address_books WHERE user_id = ANY($1) AND tags LIKE '[%'",
        )
        .bind(&user_ids)
        .fetch_all(&st.pool)
        .await
        .unwrap_or_default();
        all_tags = tag_rows;
    }
    let mut tag_colors = std::collections::HashMap::new();
    for t in all_tags.iter() {
        tag_colors.insert(t.clone(), tag_color_of(&st, u.id, t).await);
    }
    let tag_colors_json = serde_json::to_string(&tag_colors).unwrap_or_else(|_| "{}".to_string());
    let inner = json!({ "tags": all_tags, "peers": peers, "tag_colors": tag_colors_json });
    // data 必须是 JSON 字符串（WebClient 做 JSON.parse(resp.data)）
    Ok(ok(json!(inner.to_string())))
}

#[derive(Debug, Deserialize)]
pub struct AbUpdateReq {
    #[serde(default)]
    pub list: Vec<AddressBookInput>,
}

#[derive(Debug, Default, Deserialize, serde::Serialize)]
pub struct AddressBookInput {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub hostname: String,
    #[serde(default)]
    pub alias: String,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub tags: Value,
    #[serde(default)]
    pub hash: String,
    #[serde(default, rename = "rdpPort")]
    pub rdp_port: String,
    #[serde(default, rename = "rdpUsername")]
    pub rdp_username: String,
    #[serde(default, rename = "forceAlwaysRelay")]
    pub force_always_relay: bool,
    #[serde(default, rename = "sameServer")]
    pub same_server: bool,
    #[serde(default, rename = "loginName")]
    pub login_name: String,
    #[serde(default)]
    pub collection_id: i64,
}

async fn ab_update(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AbUpdateReq>,
) -> Result<Json<Value>, AppError> {
    let u = require_user(&st, &headers).await?;
    let _ = sqlx::query("DELETE FROM address_books WHERE user_id = $1")
        .bind(u.id)
        .execute(&st.pool)
        .await;
    for item in &req.list {
        insert_ab(&st, u.id, item, item.collection_id).await?;
    }
    Ok(ok(json!("success")))
}

async fn insert_ab(st: &AppState, user_id: i64, item: &AddressBookInput, collection_id: i64) -> Result<(), AppError> {
    let tags = serde_json::to_string(&item.tags).unwrap_or_else(|_| "[]".into());
    sqlx::query(
        "INSERT INTO address_books (id, username, password, hostname, alias, platform, tags, hash, user_id, force_always_relay, rdp_port, rdp_username, login_name, same_server, collection_id)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15)",
    )
    .bind(&item.id)
    .bind(&item.username)
    .bind(&crate::crypto::encrypt_password(&item.password))
    .bind(&item.hostname)
    .bind(&item.alias)
    .bind(&item.platform)
    .bind(&tags)
    .bind(&item.hash)
    .bind(user_id)
    .bind(item.force_always_relay)
    .bind(&item.rdp_port)
    .bind(&item.rdp_username)
    .bind(&item.login_name)
    .bind(item.same_server)
    .bind(collection_id)
    .execute(&st.pool)
    .await?;
    Ok(())
}

async fn ab_personal(State(st): State<AppState>, headers: HeaderMap) -> Result<Json<Value>, AppError> {
    // 个人地址簿：不管是不是管理员，都只看自己的（与 /api/ab 的「管理员看全部」区分开）
    let u = require_user(&st, &headers).await?;
    let rows = sqlx::query_as::<_, AddressBook>(
        "SELECT * FROM address_books WHERE user_id = $1 ORDER BY row_id",
    )
    .bind(u.id)
    .fetch_all(&st.pool)
    .await?;
    let peers = build_ab_peers(&st, &rows).await;
    // WebClient 的 /api/ab/personal 解析（main.dart.js EI/aNc）读的是【顶层】的 `guid`：
    //   n.e = J.U(j, "guid")
    // 没有 guid → n.e=null → 「我的地址簿」集合不会被加入 → 地址簿下拉消失（只剩标签）。
    // 所以这里返回扁平 JSON（不包 {code,data}），顶层带 guid。
    // tags：客户端标签色板/过滤器数据源 —— 聚合该用户条目的去重标签。
    let all_tags = all_tag_names(&st, u.id).await;
    let guid = format!("personal-{}", u.id);
    let mut tag_colors = std::collections::HashMap::new();
    for t in all_tags.iter() {
        tag_colors.insert(t.clone(), tag_color_of(&st, u.id, t).await);
    }
    let tag_colors_json = serde_json::to_string(&tag_colors).unwrap_or_else(|_| "{}".to_string());
    Ok(Json(json!({
        "guid": guid,
        "tags": all_tags,
        "peers": peers,
        "tag_colors": tag_colors_json,
    })))
}

async fn ab_settings() -> Json<Value> {
    ok(json!({}))
}

async fn ab_shared_profiles(State(st): State<AppState>, headers: HeaderMap) -> Result<Json<Value>, AppError> {
    let u = require_user(&st, &headers).await?;
    // 共享给我的集合：规则 type=1 用户 / type=2 用户组 / type=3 所有人
    let group_id: i64 = u.group_id;
    let rows = sqlx::query_as::<_, AddressBookCollection>(
        "SELECT c.* FROM address_book_collections c
         WHERE c.is_shared = true AND c.user_id <> $1
           AND EXISTS (
             SELECT 1 FROM address_book_collection_rules r
             WHERE r.collection_id = c.id
               AND ( (r.type = 1 AND r.to_id = $1)
                  OR (r.type = 2 AND r.to_id = $2)
                  OR (r.type = 3) )
           )
         ORDER BY c.id",
    )
    .bind(u.id)
    .bind(group_id)
    .fetch_all(&st.pool)
    .await?;
    // WebClient（main.dart.js: _getSharedAbProfiles）读的是**顶层**的 `total` + `data` 数组，
    // 每项字段：guid / name / owner / note / info / rule。
    // 不是 {code,data:{list}} 包装（我们之前用 ok(page(...)) → 它找 data 找不到 → 地址簿列表空白）。
    let mut list: Vec<Value> = rows
        .iter()
        .map(|c| {
            json!({
                "guid": c.id.to_string(),
                "name": c.name,
                "owner": c.user_id.to_string(),
                "note": "",
                "info": "",
                "rule": 0,
            })
        })
        .collect();

    // 超管 / 部门管理员：把范围内每个用户的「个人地址簿」也作为一个 profile 列出来
    // （WebClient 的地址簿下拉 = 「我的地址簿」+ shared/profiles 里的每一项）。
    // 这样超管能看到「user1 的地址簿」等其他人的地址簿。
    if let Some(scope_ids) = ab_scope_user_ids(&st, &u).await {
        // 非超管（部门管理员/普通用户）：只列自己（个人地址簿已在客户端是默认项，无需重复）
        let _ = scope_ids;
    } else {
        // None = 超管 → 列出所有有设备地址簿的用户
        if let Ok(users) = sqlx::query_as::<_, User>(
            "SELECT * FROM users ORDER BY id",
        ).fetch_all(&st.pool).await {
            for uu in users {
                if uu.id == u.id { continue; }  // 自己的就是「我的地址簿」，不重复
                // 只有当这个用户有 address_books 记录时才列
                let cnt: i64 = sqlx::query_scalar(
                    "SELECT count(*) FROM address_books WHERE user_id = $1 AND deleted_at IS NULL",
                ).bind(uu.id).fetch_one(&st.pool).await.unwrap_or(0);
                if cnt > 0 {
                    list.push(json!({
                        "guid": format!("personal-{}", uu.id),
                        "name": format!("{} 的地址簿", uu.username),
                        "owner": uu.id.to_string(),
                        "note": "",
                        "info": "",
                        "rule": 0,
                    }));
                }
            }
        }
    }

    let total = list.len() as i64;
    Ok(Json(json!({ "data": list, "total": total })))
}

/// 地址簿权限判定：用户规则 > 用户组规则 > 所有人规则 > 0
async fn ab_permission(st: &AppState, collection_id: i64, user_id: i64, group_id: i64) -> i32 {
    // 用户级
    if let Ok(p) = sqlx::query_scalar::<_, i32>(
        "SELECT rule FROM address_book_collection_rules WHERE collection_id = $1 AND type = 1 AND to_id = $2 LIMIT 1",
    )
    .bind(collection_id).bind(user_id)
    .fetch_optional(&st.pool).await
    {
        if let Some(v) = p { return v; }
    }
    // 用户组
    if group_id > 0 {
        if let Ok(p) = sqlx::query_scalar::<_, i32>(
            "SELECT rule FROM address_book_collection_rules WHERE collection_id = $1 AND type = 2 AND to_id = $2 LIMIT 1",
        )
        .bind(collection_id).bind(group_id)
        .fetch_optional(&st.pool).await
        {
            if let Some(v) = p { return v; }
        }
    }
    // 所有人
    if let Ok(p) = sqlx::query_scalar::<_, i32>(
        "SELECT rule FROM address_book_collection_rules WHERE collection_id = $1 AND type = 3 LIMIT 1",
    )
    .bind(collection_id)
    .fetch_optional(&st.pool).await
    {
        if let Some(v) = p { return v; }
    }
    0
}

async fn ab_peers(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Result<Json<Value>, AppError> {
    let u = require_user(&st, &headers).await?;
    // `ab` 参数是地址簿集合 guid：
    //   - "personal-<user_id>" → 该用户的个人地址簿（超管/部门管理员可按范围查看别人的）
    //   - 其他/缺省 → 自己的个人地址簿
    let ab_guid = q.get("ab").cloned().unwrap_or_default();
    let target_uid: i64 = if let Some(rest) = ab_guid.strip_prefix("personal-") {
        rest.parse::<i64>().unwrap_or(u.id)
    } else {
        u.id
    };

    // 权限校验：只能看自己；或者超管；或者（部门管理员）target 在本部门树的范围内
    if target_uid != u.id {
        match ab_scope_user_ids(&st, &u).await {
            None => {} // 超管：放行
            Some(ids) => {
                if !ids.contains(&target_uid) {
                    return Err(AppError::forbidden("no permission to view this address book"));
                }
            }
        }
    }

    // 个人地址簿（未删除）——按 target user 取
    let rows = sqlx::query_as::<_, AddressBook>(
        "SELECT * FROM address_books WHERE user_id = $1 AND deleted_at IS NULL ORDER BY row_id",
    )
    .bind(target_uid)
    .fetch_all(&st.pool)
    .await?;
    let _ = &u; // (u used above)
    let mut list: Vec<Value> = rows
        .iter()
        .map(|r| serde_json::to_value(r).unwrap_or(Value::Null))
        .collect();

    // 共享集合里的地址簿（只读/读写都可读）
    let shared = sqlx::query_as::<_, AddressBook>(
        "SELECT a.* FROM address_books a
         JOIN address_book_collections c ON c.id = a.collection_id
         WHERE a.deleted_at IS NULL AND c.is_shared = true AND c.user_id <> $1
           AND EXISTS (
             SELECT 1 FROM address_book_collection_rules r
             WHERE r.collection_id = c.id
               AND ( (r.type = 1 AND r.to_id = $1)
                  OR (r.type = 2 AND r.to_id = $2)
                  OR (r.type = 3) )
           )
         ORDER BY a.row_id",
    )
    .bind(u.id)
    .bind(u.group_id)
    .fetch_all(&st.pool)
    .await?;
    for r in shared {
        let mut v = serde_json::to_value(&r).unwrap_or(Value::Null);
        if let Some(obj) = v.as_object_mut() {
            obj.insert("shared".to_string(), Value::Bool(true));
        }
        list.push(v);
    }

    // WebClient（main.dart.js _getAbPeers）读的是【顶层】的 `total` + `data` 数组
    // （不是 {code,data:{list}} 包装；包装会让它找不到 data → 「地址簿内无被控端」）
    // 每项用 A.x2() 解析 —— 要 camelCase 字段（forceAlwaysRelay/rdpPort/rdpUsername/loginName）。
    let total = list.len() as i64;
    // 与 /api/ab/personal 一致：peers 表回填 os/hostname/username + 120s 实时在线
    let peers = build_ab_peers(&st, &rows).await;
    Ok(Json(json!({ "data": peers, "total": total })))
}

/// 标签名 → ARGB 颜色。优先取 tags 表里该用户的自定义色；没有则用名字哈希的稳定色。
/// （0 是全透明会导致客户端色标不可见，自定义时也要避免存 0）
/// 该用户的全部标签：地址簿条目里用到的 UNION tags 表里的独立标签（可在没有条目时单独新建）
async fn all_tag_names(st: &AppState, user_id: i64) -> Vec<String> {
    let mut names: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT jsonb_array_elements_text(tags::jsonb) FROM address_books WHERE user_id = $1 AND tags LIKE '[%'",
    )
    .bind(user_id)
    .fetch_all(&st.pool)
    .await
    .unwrap_or_default();
    let independent: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM tags WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_all(&st.pool)
    .await
    .unwrap_or_default();
    for n in independent {
        if !names.contains(&n) {
            names.push(n);
        }
    }
    names
}

async fn tag_color_of(st: &AppState, user_id: i64, name: &str) -> i64 {
    let custom: Option<i64> = sqlx::query_scalar(
        "SELECT color FROM tags WHERE user_id = $1 AND name = $2 LIMIT 1",
    )
    .bind(user_id)
    .bind(name)
    .fetch_optional(&st.pool)
    .await
    .ok()
    .flatten();
    if let Some(c) = custom {
        if c != 0 {
            return c;
        }
    }
    const PALETTE: [i64; 12] = [
        0xFFE57373, 0xFFF06292, 0xFFBA68C8, 0xFF9575CD, 0xFF7986CB, 0xFF64B5F6,
        0xFF4DD0E1, 0xFF4DB6AC, 0xFF81C784, 0xFFDCE775, 0xFFFFF176, 0xFFFF8A65,
    ];
    let h = name.bytes().map(|b| b as usize).sum::<usize>() % PALETTE.len();
    PALETTE[h] as i64
}

async fn ab_tags(
    State(st): State<AppState>,
    Path(guid): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    // WebClient 的 /api/ab/tags/{guid} 解析（main.dart.js: Eu）直接对响应体 JSON.parse 的结果
    // 做 for 循环（期望【顶层是数组】，元素 {name, color}）。
    // 数据源：该用户地址簿条目里实际用到的标签（DISTINCT），与 console/web 编辑保持同一份。
    let u = require_user(&st, &headers).await?;
    let names = all_tag_names(&st, u.id).await;
    // color 必须是 int（客户端 AbTag.color 是 int；String 会崩，0 是全透明色标不可见）
    let mut tags: Vec<Value> = Vec::new();
    for n in names {
        let c = tag_color_of(&st, u.id, &n).await;
        tags.push(json!({ "name": n, "color": c }));
    }
    Ok(Json(json!(tags)))
}

async fn ab_peer_add(
    State(st): State<AppState>,
    Path(guid): Path<String>,
    headers: HeaderMap,
    Json(item): Json<AddressBookInput>,
) -> Result<axum::response::Response, AppError> {
    let u = require_user(&st, &headers).await?;
    // 共享集合：非本人集合需权限 >= 2（读写/完全控制）才能写入
    if item.collection_id > 0 {
        let owner: Option<i64> = sqlx::query_scalar(
            "SELECT user_id FROM address_book_collections WHERE id = $1 LIMIT 1",
        )
        .bind(item.collection_id)
        .fetch_optional(&st.pool)
        .await
        .ok()
        .flatten();
        if let Some(owner_id) = owner {
            if owner_id != u.id {
                let perm = ab_permission(&st, item.collection_id, u.id, u.group_id).await;
                if perm < 2 {
                    return Err(AppError::forbidden("NoPermission"));
                }
            }
        }
    }
    let _ = sqlx::query("UPDATE address_books SET online = true WHERE user_id = $1 AND id = $2")
        .bind(u.id)
        .bind(&guid)
        .execute(&st.pool)
        .await;
    let tags = serde_json::to_string(&item.tags).unwrap_or_else(|_| "[]".into());
    sqlx::query(
        "INSERT INTO address_books (id, username, password, hostname, alias, platform, tags, hash, user_id, collection_id) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)",
    )
    .bind(&item.id)
    .bind(&item.username)
    .bind(&crate::crypto::encrypt_password(&item.password))
    .bind(&item.hostname)
    .bind(&item.alias)
    .bind(&item.platform)
    .bind(&tags)
    .bind(&item.hash)
    .bind(u.id)
    .bind(item.collection_id)
    .execute(&st.pool)
    .await?;
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

async fn ab_peer_del(
    State(st): State<AppState>,
    Path(guid): Path<String>,
    headers: HeaderMap,
    Json(ids): Json<serde_json::Value>,
) -> Result<axum::response::Response, AppError> {
    // 客户端 delete：body = ["设备ID", ...]（JSON 数组）；URL 的 guid 是地址簿 id
    let u = require_user(&st, &headers).await?;
    if let Some(arr) = ids.as_array() {
        for id in arr.iter().filter_map(|v| v.as_str()) {
            let _ = sqlx::query("DELETE FROM address_books WHERE user_id = $1 AND id = $2")
                .bind(u.id)
                .bind(id)
                .execute(&st.pool)
                .await;
        }
    }
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

async fn ab_peer_update(
    State(st): State<AppState>,
    Path(guid): Path<String>,
    headers: HeaderMap,
    Json(raw): Json<serde_json::Value>,
) -> Result<axum::response::Response, AppError> {
    let u = require_user(&st, &headers).await?;
    // 客户端各操作只发它要改的字段（rename 只发 alias；改标签只发 tags；备注只发 note）。
    // 收原始 JSON：客户端发的键才更新，serde(default) 反序列化会把没发的字段填默认值，
    // 用结构体就无法区分「没发」和「发了空」。
    let obj = raw.as_object().cloned().unwrap_or_default();
    let peer_id = obj.get("id").and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let mut sets: Vec<(&str, String)> = Vec::new();
    if let Some(v) = obj.get("alias").and_then(|v| v.as_str()) {
        sets.push(("alias", v.to_string()));
    }
    if let Some(v) = obj.get("hostname").and_then(|v| v.as_str()) {
        if !v.is_empty() {
            sets.push(("hostname", v.to_string()));
        }
    }
    if let Some(v) = obj.get("platform").and_then(|v| v.as_str()) {
        if !v.is_empty() {
            sets.push(("platform", v.to_string()));
        }
    }
    if let Some(v) = obj.get("username").and_then(|v| v.as_str()) {
        if !v.is_empty() {
            sets.push(("username", v.to_string()));
        }
    }
    if let Some(v) = obj.get("note").and_then(|v| v.as_str()) {
        sets.push(("note", v.to_string()));
    }
    if let Some(v) = obj.get("hash").and_then(|v| v.as_str()) {
        sets.push(("hash", v.to_string()));
    }
    if let Some(v) = obj.get("password").and_then(|v| v.as_str()) {
        sets.push(("password", crate::crypto::encrypt_password(v)));
    }
    if let Some(v) = obj.get("tags") {
        let tags_json = match v {
            Value::Null => "[]".to_string(),
            a @ Value::Array(_) => a.to_string(),
            Value::String(sv) => {
                let t = sv.trim();
                if t.starts_with('[') { t.to_string() } else { "[]".to_string() }
            }
            _ => "[]".to_string(),
        };
        sets.push(("tags", tags_json));
    }
    if !sets.is_empty() && !peer_id.is_empty() {
        let cols: Vec<String> = sets.iter().enumerate().map(|(i, (c, _))| format!("{} = ${}", c, i + 1)).collect();
        let sql = format!(
            "UPDATE address_books SET {} WHERE user_id = ${} AND id = ${}",
            cols.join(", "),
            sets.len() + 1,
            sets.len() + 2,
        );
        let mut q = sqlx::query(sqlx::AssertSqlSafe(sql));
        for (_, v) in &sets {
            q = q.bind(v);
        }
        // WHERE 匹配的设备 ID 在 body（URL 的 guid 是地址簿 id personal-N）
        q = q.bind(u.id).bind(&peer_id);
        let _ = q.execute(&st.pool).await;
    }
    let _ = guid;
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

async fn ab_tag_add(
    State(st): State<AppState>,
    Path(guid): Path<String>,
    headers: HeaderMap,
    Json(f): Json<serde_json::Value>,
) -> Result<axum::response::Response, AppError> {
    // 客户端「增加标签」：落 tags 表（name+color，per user），聚合时下发
    let u = require_user(&st, &headers).await?;
    let name = f.get("name").and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let color = f.get("color").and_then(|v| v.as_i64()).unwrap_or(0);
    if !name.is_empty() {
        let _ = sqlx::query(
            "INSERT INTO tags (name, color, user_id, collection_id) VALUES ($1,$2,$3,0) ON CONFLICT DO NOTHING",
        )
        .bind(&name)
        .bind(color)
        .bind(u.id)
        .execute(&st.pool)
        .await;
    }
    let _ = guid;
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

async fn ab_tag_rename(
    State(st): State<AppState>,
    Path(guid): Path<String>,
    headers: HeaderMap,
    Json(f): Json<serde_json::Value>,
) -> Result<axum::response::Response, AppError> {
    // RustDesk 客户端 rename：body = {"old": 旧名, "new": 新名}；URL 的 guid 是地址簿 id
    let u = require_user(&st, &headers).await?;
    let old_name = f.get("old").and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let new_name = f.get("new").and_then(|v| v.as_str()).unwrap_or_default().to_string();
    if old_name.is_empty() || new_name.is_empty() {
        return Ok(axum::response::Response::new(axum::body::Body::empty()));
    }
    // tags 表同步改名
    let _ = sqlx::query("UPDATE tags SET name = $1 WHERE user_id = $2 AND name = $3")
        .bind(&new_name)
        .bind(u.id)
        .bind(&old_name)
        .execute(&st.pool)
        .await;
    let rows = sqlx::query(
        "SELECT row_id, tags FROM address_books WHERE user_id = $1 AND tags::jsonb ? $2",
    )
    .bind(u.id)
    .bind(&old_name)
    .fetch_all(&st.pool)
    .await
    .unwrap_or_default();
    let rows: Vec<(i64, String)> = rows
        .iter()
        .map(|r| (r.get("row_id"), r.get("tags")))
        .collect();
    for (row_id, tags) in rows {
        if let Ok(mut arr) = serde_json::from_str::<Vec<String>>(&tags) {
            for t in arr.iter_mut() {
                if *t == old_name {
                    *t = new_name.clone();
                }
            }
            let _ = sqlx::query("UPDATE address_books SET tags = $1 WHERE row_id = $2")
                .bind(serde_json::to_string(&arr).unwrap_or_else(|_| "[]".to_string()))
                .bind(row_id)
                .execute(&st.pool)
                .await;
        }
    }
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

async fn ab_tag_update(
    State(st): State<AppState>,
    Path(guid): Path<String>,
    headers: HeaderMap,
    Json(f): Json<serde_json::Value>,
) -> Result<axum::response::Response, AppError> {
    // 客户端改标签色：upsert 到 tags 表
    let u = require_user(&st, &headers).await?;
    let name = f.get("name").and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let color = f.get("color").and_then(|v| v.as_i64()).unwrap_or(0);
    if !name.is_empty() {
        let existing: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM tags WHERE user_id = $1 AND name = $2 LIMIT 1",
        )
        .bind(u.id)
        .bind(&name)
        .fetch_optional(&st.pool)
        .await
        .ok()
        .flatten();
        if let Some(id) = existing {
            let _ = sqlx::query("UPDATE tags SET color = $1 WHERE id = $2")
                .bind(color)
                .bind(id)
                .execute(&st.pool)
                .await;
        } else {
            let _ = sqlx::query(
                "INSERT INTO tags (name, color, user_id, collection_id) VALUES ($1,$2,$3,0)",
            )
            .bind(&name)
            .bind(color)
            .bind(u.id)
            .execute(&st.pool)
            .await;
        }
    }
    let _ = guid;
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

async fn ab_tag_del(
    State(st): State<AppState>,
    Path(guid): Path<String>,
    headers: HeaderMap,
    Json(f): Json<serde_json::Value>,
) -> Result<axum::response::Response, AppError> {
    // 客户端 delete：body = ["标签名", ...]（JSON 数组）；URL 的 guid 是地址簿 id
    let u = require_user(&st, &headers).await?;
    let names: Vec<String> = f
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default();
    for tag_name in names {
        let _ = sqlx::query("DELETE FROM tags WHERE user_id = $1 AND name = $2")
            .bind(u.id)
            .bind(&tag_name)
            .execute(&st.pool)
            .await;
        let rows = sqlx::query(
            "SELECT row_id, tags FROM address_books WHERE user_id = $1 AND tags::jsonb ? $2",
        )
        .bind(u.id)
        .bind(&tag_name)
        .fetch_all(&st.pool)
        .await
        .unwrap_or_default();
        for r in rows {
            let row_id: i64 = r.get("row_id");
            let tags: String = r.get("tags");
            if let Ok(mut arr) = serde_json::from_str::<Vec<String>>(&tags) {
                arr.retain(|t| *t != tag_name);
                let _ = sqlx::query("UPDATE address_books SET tags = $1 WHERE row_id = $2")
                    .bind(serde_json::to_string(&arr).unwrap_or_else(|_| "[]".to_string()))
                    .bind(row_id)
                    .execute(&st.pool)
                    .await;
            }
        }
    }
    Ok(axum::response::Response::new(axum::body::Body::empty()))
}

// ---------- webclient ----------

#[derive(Debug, Deserialize)]
pub struct SharedPeerReq {
    #[serde(default)]
    pub share_token: String,
}

async fn shared_peer(
    State(st): State<AppState>,
    Json(req): Json<SharedPeerReq>,
) -> Result<Json<Value>, AppError> {
    let rec = sqlx::query_as::<_, ShareRecord>(
        "SELECT * FROM share_records WHERE share_token = $1 LIMIT 1",
    )
    .bind(&req.share_token)
    .fetch_optional(&st.pool)
    .await?;
    match rec {
        Some(r) => Ok(ok(json!({"peer_id": r.peer_id, "user_id": r.user_id}))),
        None => Err(AppError::not_found("share token not found")),
    }
}

async fn server_config(State(st): State<AppState>, headers: HeaderMap, body: Option<Json<Value>>) -> Json<Value> {
    // 客户端可能带 peer_id（从 body 里取），用于解析策略
    let mut peer_id = String::new();
    if let Some(Json(v)) = body {
        peer_id = v.get("peer_id").and_then(|x| x.as_str()).map(|x| x.to_string())
            .or_else(|| v.get("id").and_then(|x| x.as_str()).map(|x| x.to_string()))
            .unwrap_or_default();
    }
    // user_id 只认 token 对应的人，禁止客户端伪造
    let mut user_id: i64 = 0;
    if let Some(u) = current_user(&st, &headers).await.ok().flatten() {
        user_id = u.id;
    }
    let settings = resolve_strategy(&st, &peer_id, user_id).await;
    ok(json!({
        "id_server": st.cfg.id_server,
        "key": st.cfg.key,
        "relay_server": st.cfg.relay_server,
        "api_server": st.cfg.api_server,
        "settings": settings,
    }))
}

/// 解析策略：设备策略 > 用户策略 > 设备组策略 > 内置默认
/// 返回合并后的 settings（后面的覆盖前面的，所以从低到高依次 merge）
async fn resolve_strategy(st: &AppState, peer_id: &str, user_id: i64) -> Value {
    let mut out = serde_json::Map::new();

    // 全局默认（peer_id='*'）：最底层
    if let Ok(Some(sid)) = sqlx::query_scalar::<_, i64>(
        "SELECT strategy_id FROM strategy_bindings WHERE peer_id = '*' LIMIT 1",
    )
    .fetch_optional(&st.pool)
    .await
    {
        if let Some(StrategyContent { content }) = fetch_strategy(st, sid).await {
            merge_json(&mut out, &content);
        }
    }

    // 设备组策略（次底层）
    if let Ok(dg) = sqlx::query_scalar::<_, i64>(
        "SELECT device_group_id FROM strategy_bindings WHERE device_group_id > 0
           AND device_group_id = (SELECT group_id FROM peers WHERE id = $1 LIMIT 1) LIMIT 1",
    )
    .bind(peer_id)
    .fetch_optional(&st.pool)
    .await
    {
        if let Some(dg_id) = dg {
            merge_strategy_content(st, &mut out, "strategy_bindings.device_group_id", dg_id).await;
        }
    }
    // 用户策略
    if user_id > 0 {
        if let Ok(Some(sid)) = sqlx::query_scalar::<_, i64>(
            "SELECT strategy_id FROM strategy_bindings WHERE user_id = $1 LIMIT 1",
        )
        .bind(user_id)
        .fetch_optional(&st.pool)
        .await
        {
            if let Some(StrategyContent { content }) = fetch_strategy(st, sid).await {
                merge_json(&mut out, &content);
            }
        }
    }
    // 设备策略（最高）
    if !peer_id.is_empty() {
        if let Ok(Some(sid)) = sqlx::query_scalar::<_, i64>(
            "SELECT strategy_id FROM strategy_bindings WHERE peer_id = $1 LIMIT 1",
        )
        .bind(peer_id)
        .fetch_optional(&st.pool)
        .await
        {
            if let Some(StrategyContent { content }) = fetch_strategy(st, sid).await {
                merge_json(&mut out, &content);
            }
        }
    }

    serde_json::Value::Object(out)
}

struct StrategyContent {
    content: serde_json::Map<String, Value>,
}

async fn fetch_strategy(st: &AppState, sid: i64) -> Option<StrategyContent> {
    let raw: Option<String> = sqlx::query_scalar("SELECT content FROM strategies WHERE id = $1")
        .bind(sid)
        .fetch_optional(&st.pool)
        .await
        .ok()
        .flatten();
    let raw = raw?;
    let v: Value = serde_json::from_str(&raw).ok()?;
    let obj = v.as_object()?.clone();
    Some(StrategyContent { content: obj })
}

fn merge_json(out: &mut serde_json::Map<String, Value>, src: &serde_json::Map<String, Value>) {
    for (k, v) in src {
        out.insert(k.clone(), v.clone());
    }
}

/// 辅助：按 device_group_id 查绑定并合并（占位用，实际逻辑见上）
async fn merge_strategy_content(
    st: &AppState,
    out: &mut serde_json::Map<String, Value>,
    _field: &str,
    dg_id: i64,
) {
    if let Ok(Some(sid)) = sqlx::query_scalar::<_, i64>(
        "SELECT strategy_id FROM strategy_bindings WHERE device_group_id = $1 LIMIT 1",
    )
    .bind(dg_id)
    .fetch_optional(&st.pool)
    .await
    {
        if let Some(StrategyContent { content }) = fetch_strategy(st, sid).await {
            merge_json(out, &content);
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SysInfoReq {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub uuid: String,
    #[serde(default)]
    pub cpu: String,
    #[serde(default)]
    pub hostname: String,
    #[serde(default)]
    pub memory: String,
    #[serde(default)]
    pub os: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub mac: String,
    #[serde(default)]
    pub board: String,
    #[serde(default)]
    pub disks: String,
    #[serde(default)]
    pub gpu: String,
    #[serde(default)]
    pub nics: serde_json::Value,
}


fn json_val_to_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::Null => String::new(),
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

async fn sysinfo(State(st): State<AppState>, headers: HeaderMap, ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>, Json(req): Json<SysInfoReq>) -> Json<Value> {
    // 心跳来源 IP：反代优先（X-Forwarded-For / X-Real-IP），否则直连 socket 对端
    let online_ip = headers.get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .or_else(|| headers.get("x-real-ip").and_then(|v| v.to_str().ok()).map(|v| v.to_string()))
        .unwrap_or_else(|| peer.ip().to_string());
    if req.uuid.is_empty() || req.id.is_empty() {
        return Json(json!({}));
    }
    let exists: Option<i64> = sqlx::query_scalar("SELECT row_id FROM peers WHERE id = $1 LIMIT 1")
        .bind(&req.id)
        .fetch_optional(&st.pool)
        .await
        .ok()
        .flatten();
    if exists.is_some() {
        let _ = sqlx::query(
            "UPDATE peers SET cpu=$1, hostname=$2, memory=$3, os=$4, username=$5, version=$6, uuid=$7, last_online_time=$8, mac=$9, board=$10, disks=$11, gpu=$12, nics=$13, last_online_ip=$14, updated_at=now() WHERE id=$15",
        )
        .bind(&req.cpu)
        .bind(&req.hostname)
        .bind(&req.memory)
        .bind(&req.os)
        .bind(&req.username)
        .bind(&req.version)
        .bind(&req.uuid)
        .bind(chrono::Utc::now().timestamp())
        .bind(&req.mac)
        .bind(&req.board)
        .bind(&req.disks)
        .bind(&req.gpu)
        .bind(json_val_to_string(&req.nics))
        .bind(&online_ip)
        .bind(&req.id)
        .execute(&st.pool)
        .await;
    } else {
        let _ = sqlx::query(
            "INSERT INTO peers (id, cpu, hostname, memory, os, username, uuid, version, last_online_time, mac, board, disks, gpu, nics, last_online_ip) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15)",
        )
        .bind(&req.id)
        .bind(&req.cpu)
        .bind(&req.hostname)
        .bind(&req.memory)
        .bind(&req.os)
        .bind(&req.username)
        .bind(&req.uuid)
        .bind(&req.version)
        .bind(chrono::Utc::now().timestamp())
        .bind(&req.mac)
        .bind(&req.board)
        .bind(&req.disks)
        .bind(&req.gpu)
        .bind(json_val_to_string(&req.nics))
        .bind(&online_ip)
        .execute(&st.pool)
        .await;
    }
    Json(json!({}))
}

#[derive(Debug, Deserialize)]
pub struct SysInfoVerReq {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub version: String,
}

async fn sysinfo_ver(State(st): State<AppState>, Json(req): Json<SysInfoVerReq>) -> Json<Value> {
    let _ = sqlx::query("UPDATE peers SET version = $1 WHERE id = $2")
        .bind(&req.version)
        .bind(&req.id)
        .execute(&st.pool)
        .await;
    Json(json!({}))
}

#[derive(Debug, Deserialize)]
pub struct AuditConnReq {
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub conn_id: i64,
    #[serde(default)]
    pub peer_id: String,
    #[serde(default)]
    pub from_peer: String,
    #[serde(default)]
    pub from_name: String,
    #[serde(default)]
    pub ip: String,
    #[serde(default)]
    pub session_id: String,
    #[serde(default, rename = "type")]
    pub conn_type: i32,
    #[serde(default)]
    pub uuid: String,
    #[serde(default)]
    pub close_time: i64,
}

async fn audit_conn(State(st): State<AppState>, Json(req): Json<AuditConnReq>) -> Json<Value> {
    // close 动作：按 session_id 找最近一条未关闭记录，补 close_time（由 audit-agent 从 hbbs 日志解析转发）
    if req.action == "close" && !req.session_id.is_empty() {
        let _ = sqlx::query(
            "UPDATE audit_conns SET close_time = $1, updated_at = now() WHERE session_id = $2 AND close_time = 0",
        )
        .bind(req.close_time)
        .bind(&req.session_id)
        .execute(&st.pool)
        .await
        .ok();
        return ok(json!("closed"));
    }
    // 主控设备 ID 缺失时按来源 IP 反查（peers.last_online_ip，内网 IP 唯一时精确）
    let mut req = req;
    if req.from_peer.is_empty() && !req.ip.is_empty() {
        if let Some(fp) = sqlx::query_scalar::<_, String>(
            "SELECT id FROM peers WHERE last_online_ip = $1 LIMIT 1",
        )
        .bind(&req.ip)
        .fetch_optional(&st.pool)
        .await
        .ok()
        .flatten()
        {
            req.from_peer = fp;
        }
    }
    // 主控用户名补齐：from_peer -> peers.user_id -> users.username（agent 不认识用户，API 落库时补全）
    // 兜底：peers.user_id=0（无归属用户）时按 peer_permissions 最高授权用户取
    if req.from_name.is_empty() && !req.from_peer.is_empty() {
        if let Some(n) = sqlx::query_scalar::<_, String>(
            "SELECT u.username FROM peers p \
             LEFT JOIN peer_permissions pp ON pp.peer_id::text = p.id::text \
             LEFT JOIN users u ON u.id = COALESCE(NULLIF(p.user_id, 0), pp.user_id) \
             WHERE p.id::text = $1 AND u.id IS NOT NULL \
             ORDER BY (p.user_id > 0) DESC, pp.permission DESC NULLS LAST, pp.user_id LIMIT 1",
        )
        .bind(&req.from_peer)
        .fetch_optional(&st.pool)
        .await
        .ok()
        .flatten()
        {
            req.from_name = n;
        }
    }
    // 会话号补齐：p2p 直连（punch）没有 relay UUID，合成稳定会话号（console 会话列可见、可检索）
    if req.session_id.is_empty() {
        let key = if req.peer_id.is_empty() { req.from_peer.clone() } else { req.peer_id.clone() };
        req.session_id = format!("p2p-{}-{}", key, chrono::Utc::now().timestamp());
    }    // 先按风险规则评估（只对「新建连接」动作评估：action=connect / 空）
    let (mut risk_level, mut risk_reason) = assess_risk(&st, &req).await;

    // 访问控制判定：按「主控设备归属用户」查权限；无权限 → 拒绝并标风险
    if risk_level == 0 {
        let from_user_id: i64 = sqlx::query_scalar(
            "SELECT user_id FROM peers WHERE id = $1 LIMIT 1",
        )
        .bind(&req.from_peer)
        .fetch_optional(&st.pool)
        .await
        .ok()
        .flatten()
        .unwrap_or(0);
        if from_user_id > 0 {
            let perm = crate::routes::admin::check_peer_access(&st, &req.peer_id, from_user_id).await;
            if perm == 0 {
                risk_level = 2;
                risk_reason = "access_denied".to_string();
            }
        }
    }

    let _ = sqlx::query(
        "INSERT INTO audit_conns (action, conn_id, peer_id, from_peer, from_name, ip, session_id, type, uuid, close_time, risk_level, risk_reason) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12)",
    )
    .bind(&req.action)
    .bind(req.conn_id)
    .bind(&req.peer_id)
    .bind(&req.from_peer)
    .bind(&req.from_name)
    .bind(&req.ip)
    .bind(&req.session_id)
    .bind(req.conn_type)
    .bind(&req.uuid)
    .bind(req.close_time)
    .bind(risk_level)
    .bind(&risk_reason)
    .execute(&st.pool)
    .await;
    Json(json!({}))
}

/// 风险评估：读 risk_rules 里启用的规则，逐条判定
/// 规则类型：
/// - conn_from_ip：同一 IP 在 window_sec 内连接次数 >= threshold
/// - conn_rate：同一 peer 在 window_sec 内连接次数 >= threshold
/// - ip_not_whitelist：非白名单 IP（规则 threshold 存的是允许前缀列表的 hash 不可行，简化为「白名单外 IP」规则单独配置）
async fn assess_risk(st: &AppState, req: &AuditConnReq) -> (i16, String) {
    let rules = sqlx::query_as::<_, crate::models::RiskRule>(
        "SELECT * FROM risk_rules WHERE enabled = true",
    )
    .fetch_all(&st.pool)
    .await
    .unwrap_or_default();

    if rules.is_empty() {
        return (0, String::new());
    }

    let now = chrono::Utc::now().timestamp();

    for r in rules {
        let hit = match r.rule_type.as_str() {
            "conn_from_ip" => {
                let cnt: i64 = sqlx::query_scalar(
                    "SELECT count(*) FROM audit_conns WHERE ip = $1 AND created_at > to_timestamp($2)",
                )
                .bind(&req.ip)
                .bind(now - r.window_sec)
                .fetch_one(&st.pool)
                .await
                .unwrap_or(0);
                cnt >= r.threshold
            }
            "conn_rate" => {
                let cnt: i64 = sqlx::query_scalar(
                    "SELECT count(*) FROM audit_conns WHERE peer_id = $1 AND created_at > to_timestamp($2)",
                )
                .bind(&req.peer_id)
                .bind(now - r.window_sec)
                .fetch_one(&st.pool)
                .await
                .unwrap_or(0);
                cnt >= r.threshold
            }
            _ => false,
        };
        if hit {
            let level: i16 = if r.threshold > 0 && r.rule_type.starts_with("conn_") { 1 } else { 2 };
            let reason = format!("{} (threshold={} window={}s)", r.rule_type, r.threshold, r.window_sec);
            return (level, reason);
        }
    }
    (0, String::new())
}

#[derive(Debug, Deserialize)]
pub struct AuditFileReq {
    #[serde(default)]
    pub from_peer: String,
    #[serde(default)]
    pub info: String,
    #[serde(default)]
    pub is_file: bool,
    // 客户端 body 顶层字段（RustDesk 协议全量）——落库时 merge 进 info JSON
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub uuid: String,
    #[serde(default)]
    pub peer_id: String,
    #[serde(default)]
    pub conn_id: i64,
    #[serde(default, rename = "type")]
    pub typ: i32,
    #[serde(default)]
    pub path: String,
}

async fn audit_file(State(st): State<AppState>, Json(req): Json<AuditFileReq>) -> Json<Value> {
    // info JSON merge 顶层字段（info 内已有同名键时以 info 为准）
    let mut info_v: serde_json::Value = serde_json::from_str(&req.info).unwrap_or(serde_json::json!({}));
    if let Some(obj) = info_v.as_object_mut() {
        if !req.id.is_empty() { obj.entry("id").or_insert(json!(req.id)); }
        if !req.uuid.is_empty() { obj.entry("uuid").or_insert(json!(req.uuid)); }
        if !req.peer_id.is_empty() { obj.entry("peer_id").or_insert(json!(req.peer_id)); }
        if req.conn_id > 0 { obj.entry("conn_id").or_insert(json!(req.conn_id)); }
        if req.typ >= 0 { obj.entry("type").or_insert(json!(req.typ)); }
        if !req.path.is_empty() { obj.entry("path").or_insert(json!(req.path)); }
    }
    let _ = sqlx::query("INSERT INTO audit_files (from_peer, info, is_file) VALUES ($1,$2,$3)")
        .bind(&req.from_peer)
        .bind(info_v.to_string())
        .bind(req.is_file)
        .execute(&st.pool)
        .await;
    Json(json!({}))
}

async fn require_user(st: &AppState, headers: &HeaderMap) -> Result<User, AppError> {
    match current_user(st, headers).await? {
        Some(u) => Ok(u),
        None => Err(AppError::unauthorized("Please login first")),
    }
}


// ================= P4-3 OIDC 登录流 =================

#[derive(Debug, Deserialize)]
pub struct OidcCallbackQuery {
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub error: String,
    #[serde(default)]
    pub error_description: String,
}

/// GET /api/auth/oidc/login → 302 到 IdP 授权页
async fn oidc_login(State(st): State<AppState>) -> axum::response::Response {
    use axum::response::IntoResponse;
    let cfg = sqlx::query_as::<_, (String, String, String, String, String, bool)>(
        "SELECT issuer, client_id, client_secret, redirect_uri, scopes, enabled FROM oidc_config ORDER BY id LIMIT 1",
    )
    .fetch_optional(&st.pool)
    .await
    .ok()
    .flatten();
    let (issuer, client_id, _secret, redirect_uri, scopes, enabled) = match cfg {
        Some(c) => c,
        None => return AppError::bad("OidcNotConfigured").into_response(),
    };
    if !enabled {
        return AppError::bad("OidcDisabled").into_response();
    }
    let d = match crate::oidc::discover(&issuer).await {
        Ok(d) => d,
        Err(e) => return AppError::bad(format!("OidcDiscoveryFailed: {e}")).into_response(),
    };
    let state = crate::oidc::rand_token();
    let nonce = crate::oidc::rand_token();
    // 顺手清理过期 state（>10 分钟）
    let _ = sqlx::query(
        "DELETE FROM sso_states WHERE created_at < now() - interval '10 minutes'",
    )
    .execute(&st.pool)
    .await;
    // 存 state/nonce（sso_states 表）
    let _ = sqlx::query(
        "INSERT INTO sso_states (state, nonce, created_at) VALUES ($1,$2,now())",
    )
    .bind(&state).bind(&nonce)
    .execute(&st.pool)
    .await;
    let url = crate::oidc::auth_url(&d, &client_id, &redirect_uri, &scopes, &state, &nonce);
    axum::response::Redirect::temporary(&url).into_response()
}

/// GET /api/auth/oidc/callback?code=...&state=... → 换 token → 建/找用户 → 发 JWT
async fn oidc_callback(
    State(st): State<AppState>,
    Query(q): Query<OidcCallbackQuery>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    if !q.error.is_empty() {
        return AppError::bad(format!("OidcError: {} {}", q.error, q.error_description)).into_response();
    }
    if q.code.trim().is_empty() || q.state.trim().is_empty() {
        return AppError::bad("CodeOrStateRequired").into_response();
    }
    // 校验 state 存在且未过期（10 分钟）
    let row = sqlx::query_as::<_, (String, chrono::DateTime<chrono::Utc>)>(
        "SELECT nonce, created_at FROM sso_states WHERE state = $1 LIMIT 1",
    )
    .bind(&q.state)
    .fetch_optional(&st.pool)
    .await
    .ok()
    .flatten();
    let (_nonce, created_at) = match row {
        Some(r) => r,
        None => return AppError::bad("StateInvalid").into_response(),
    };
    if chrono::Utc::now().signed_duration_since(created_at).num_minutes() > 10 {
        return AppError::bad("StateExpired").into_response();
    }
    let _ = sqlx::query("DELETE FROM sso_states WHERE state = $1").bind(&q.state).execute(&st.pool).await;

    let cfg = sqlx::query_as::<_, (String, String, String, String, bool, String)>(
        "SELECT issuer, client_id, client_secret, redirect_uri, auto_create, default_group FROM oidc_config ORDER BY id LIMIT 1",
    )
    .fetch_optional(&st.pool)
    .await
    .ok()
    .flatten();
    let (issuer, client_id, client_secret, redirect_uri, auto_create, default_group) = match cfg {
        Some(c) => c,
        None => return AppError::bad("OidcNotConfigured").into_response(),
    };
    let d = match crate::oidc::discover(&issuer).await {
        Ok(d) => d,
        Err(e) => return AppError::bad(format!("OidcDiscoveryFailed: {e}")).into_response(),
    };
    let tok = match crate::oidc::exchange_code(&d, &client_id, &client_secret, &q.code, &redirect_uri).await {
        Ok(t) => t,
        Err(e) => return AppError::bad(format!("CodeExchangeFailed: {e}")).into_response(),
    };
    let access = tok.get("access_token").and_then(|x| x.as_str()).unwrap_or("");
    if access.is_empty() {
        return AppError::bad("NoAccessToken").into_response();
    }
    let ui = match crate::oidc::userinfo(&d, access).await {
        Ok(u) => u,
        Err(e) => return AppError::bad(format!("UserinfoFailed: {e}")).into_response(),
    };
    let sub = ui.get("sub").and_then(|x| x.as_str()).unwrap_or("");
    let email = ui.get("email").and_then(|x| x.as_str()).unwrap_or("");
    let preferred = ui.get("preferred_username").and_then(|x| x.as_str()).unwrap_or("");
    let name = ui.get("name").and_then(|x| x.as_str()).unwrap_or("");
    if sub.is_empty() {
        return AppError::bad("NoSubject").into_response();
    }
    // 找用户：优先按 email 匹配，其次按 username=(email|preferred|sub)
    let username = if !preferred.is_empty() { preferred.to_string() } else if !email.is_empty() { email.to_string() } else { sub.to_string() };
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE username = $1 LIMIT 1")
        .bind(&username)
        .fetch_optional(&st.pool)
        .await
        .ok()
        .flatten();
    let user = match user {
        Some(u) => u,
        None => {
            if !auto_create {
                return AppError::bad("OidcUserNotProvisioned").into_response();
            }
            // 自动建用户（无密码登录，随机密码占位）
            let pwd = uuid::Uuid::new_v4().to_string();
            let r = sqlx::query_as::<_, User>(
                "INSERT INTO users (username, password, name, is_admin, status, email) VALUES ($1,$2,$3,false,1,$4) RETURNING *",
            )
            .bind(&username).bind(&pwd).bind(&name).bind(&email)
            .fetch_one(&st.pool)
            .await;
            match r {
                Ok(u) => {
                    // 若配置了默认组（组名），把新用户归到该组
                    if !default_group.trim().is_empty() {
                        if let Ok(Some(gid)) = sqlx::query_scalar::<_, i64>(
                            "SELECT id FROM groups WHERE name = $1 LIMIT 1",
                        )
                        .bind(&default_group)
                        .fetch_optional(&st.pool)
                        .await
                        {
                            let _ = sqlx::query("UPDATE users SET group_id = $1 WHERE id = $2")
                                .bind(gid).bind(u.id)
                                .execute(&st.pool)
                                .await;
                        }
                    }
                    u
                }
                Err(e) => return AppError::bad(format!("OidcCreateUserFailed: {e}")).into_response(),
            }
        }
    };
    if user.status != 1 {
        return AppError::bad("UserDisabled").into_response();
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
    // 302 到前端并把 token 放到 query（管理端会读）
    let redirect = format!("/admin/?oidc_token={token}");
    axum::response::Redirect::temporary(&redirect).into_response()
}


/// RustDesk WebClient 客户端会查询这个接口拿「授权许可」。
/// 我们自建环境没有官方 Pro 许可 → 返回空对象即可（WebClient 会以此视为非 Pro）。
async fn lic_wc() -> Json<Value> {
    Json(json!({}))
}


/// 公开的品牌配置（登录页/控制台从此读）
async fn branding_get(State(st): State<AppState>) -> Json<Value> {
    let row: Option<(String, String, String, String, String, bool, String)> = sqlx::query_as(
        "SELECT site_name, logo_data, favicon_data, primary_color, login_subtitle, show_subtitle, footer_text FROM branding_config ORDER BY id LIMIT 1",
    )
    .fetch_optional(&st.pool)
    .await
    .ok()
    .flatten();
    match row {
        Some((site_name, logo_data, favicon_data, primary_color, login_subtitle, show_subtitle, footer_text)) => {
            Json(json!({
                "code": 0, "message": "success",
                "data": {
                    "site_name": site_name,
                    "logo_data": logo_data,
                    "favicon_data": favicon_data,
                    "primary_color": primary_color,
                    "login_subtitle": login_subtitle,
                    "show_subtitle": show_subtitle,
                    "footer_text": footer_text,
                }
            }))
        }
        None => Json(json!({"code": 0, "message": "success", "data": null})),
    }
}
