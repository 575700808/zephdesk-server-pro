use std::collections::HashMap;

use axum::{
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
        .route("/version", get(version))
        .route("/heartbeat", post(heartbeat))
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
        .route("/ab/personal", post(ab_personal))
        .route("/ab/settings", post(ab_settings))
        .route("/ab/shared/profiles", post(ab_shared_profiles))
        .route("/ab/peers", post(ab_peers))
        .route("/ab/tags/{guid}", post(ab_tags))
        .route("/ab/peer/add/{guid}", post(ab_peer_add))
        .route("/ab/peer/{guid}", axum::routing::delete(ab_peer_del))
        .route("/ab/peer/update/{guid}", axum::routing::put(ab_peer_update))
        .route("/ab/tag/add/{guid}", post(ab_tag_add))
        .route("/ab/tag/rename/{guid}", axum::routing::put(ab_tag_rename))
        .route("/ab/tag/update/{guid}", axum::routing::put(ab_tag_update))
        .route("/ab/tag/{guid}", axum::routing::delete(ab_tag_del))
        .route("/shared-peer", post(shared_peer))
        .route("/lic/wc", get(lic_wc))
        .route("/lic", get(lic_wc))
        .route("/server-config", post(server_config))
        .route("/server-config-v2", post(server_config))
        .route("/sysinfo", post(sysinfo))
        .route("/sysinfo_ver", post(sysinfo_ver))
        .route("/audit/conn", post(audit_conn))
        .route("/audit/file", post(audit_file))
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
    #[serde(default)]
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

async fn login(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(f): Json<LoginForm>,
) -> Result<Json<Value>, AppError> {
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE username = $1 LIMIT 1",
    )
    .bind(&f.username)
    .fetch_optional(&st.pool)
    .await?;

    let user = match user {
        Some(u) if !u.password.is_empty() && u.password == f.password => u,
        _ => return Err(AppError::bad("UsernameOrPasswordError")),
    };

    if user.status != 1 {
        return Err(AppError::bad("UserDisabled"));
    }

    let client = headers
        .get("referer")
        .map(|_| "webclient".to_string())
        .unwrap_or_else(|| {
            if f.device_info.client_type.is_empty() {
                "app".to_string()
            } else {
                f.device_info.client_type.clone()
            }
        });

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
    .bind("127.0.0.1")
    .bind("account")
    .bind(&f.device_info.os)
    .execute(&st.pool)
    .await;

    Ok(Json(json!({
        "access_token": token,
        "type": "access_token",
        "user": user_payload(&user),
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
        Some(u) => Ok(ok(user_payload(&u))),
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
    let _u = require_user(&st, &headers).await?;
    let (page_no, page_size) = pagination(&q);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM peers")
        .fetch_one(&st.pool)
        .await?;
    let rows = sqlx::query_as::<_, Peer>(
        "SELECT * FROM peers ORDER BY row_id LIMIT $1 OFFSET $2",
    )
    .bind(page_size)
    .bind((page_no - 1) * page_size)
    .fetch_all(&st.pool)
    .await?;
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

async fn ab_get(State(st): State<AppState>, headers: HeaderMap) -> Result<Json<Value>, AppError> {
    let u = require_user(&st, &headers).await?;
    let rows = sqlx::query_as::<_, AddressBook>(
        "SELECT * FROM address_books WHERE user_id = $1 ORDER BY row_id",
    )
    .bind(u.id)
    .fetch_all(&st.pool)
    .await?;
    Ok(ok(json!({"list": rows, "total": rows.len()})))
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
    .bind(&item.password)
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
    ab_get(State(st), headers).await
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
    let list: Vec<Value> = rows
        .iter()
        .map(|c| {
            json!({
                "id": c.id, "name": c.name, "user_id": c.user_id,
                "is_shared": c.is_shared,
            })
        })
        .collect();
    let total = list.len() as i64;
    Ok(ok(page(list, total, 1, 100)))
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
) -> Result<Json<Value>, AppError> {
    let u = require_user(&st, &headers).await?;
    // 个人地址簿（未删除）
    let rows = sqlx::query_as::<_, AddressBook>(
        "SELECT * FROM address_books WHERE user_id = $1 AND deleted_at IS NULL ORDER BY row_id",
    )
    .bind(u.id)
    .fetch_all(&st.pool)
    .await?;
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

    let total = list.len() as i64;
    Ok(ok(page(list, total, 1, 100)))
}

async fn ab_tags(Path(guid): Path<String>) -> Json<Value> {
    ok(json!({"guid": guid, "list": []}))
}

async fn ab_peer_add(
    State(st): State<AppState>,
    Path(guid): Path<String>,
    headers: HeaderMap,
    Json(item): Json<AddressBookInput>,
) -> Result<Json<Value>, AppError> {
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
    .bind(&item.password)
    .bind(&item.hostname)
    .bind(&item.alias)
    .bind(&item.platform)
    .bind(&tags)
    .bind(&item.hash)
    .bind(u.id)
    .bind(item.collection_id)
    .execute(&st.pool)
    .await?;
    Ok(ok(json!("success")))
}

async fn ab_peer_del(
    State(st): State<AppState>,
    Path(guid): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let u = require_user(&st, &headers).await?;
    let _ = sqlx::query("DELETE FROM address_books WHERE user_id = $1 AND id = $2")
        .bind(u.id)
        .bind(&guid)
        .execute(&st.pool)
        .await;
    Ok(ok(json!("success")))
}

async fn ab_peer_update(
    State(st): State<AppState>,
    Path(guid): Path<String>,
    headers: HeaderMap,
    Json(item): Json<AddressBookInput>,
) -> Result<Json<Value>, AppError> {
    let u = require_user(&st, &headers).await?;
    let _ = sqlx::query("UPDATE address_books SET alias = $1, hostname = $2 WHERE user_id = $3 AND id = $4")
        .bind(&item.alias)
        .bind(&item.hostname)
        .bind(u.id)
        .bind(&guid)
        .execute(&st.pool)
        .await;
    Ok(ok(json!("success")))
}

async fn ab_tag_add(Path(_guid): Path<String>) -> Json<Value> {
    ok(json!("success"))
}

async fn ab_tag_rename(Path(_guid): Path<String>) -> Json<Value> {
    ok(json!("success"))
}

async fn ab_tag_update(Path(_guid): Path<String>) -> Json<Value> {
    ok(json!("success"))
}

async fn ab_tag_del(Path(_guid): Path<String>) -> Json<Value> {
    ok(json!("success"))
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
}

async fn sysinfo(State(st): State<AppState>, Json(req): Json<SysInfoReq>) -> Json<Value> {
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
            "UPDATE peers SET cpu=$1, hostname=$2, memory=$3, os=$4, username=$5, version=$6, uuid=$7, last_online_time=$8 WHERE id=$9",
        )
        .bind(&req.cpu)
        .bind(&req.hostname)
        .bind(&req.memory)
        .bind(&req.os)
        .bind(&req.username)
        .bind(&req.version)
        .bind(&req.uuid)
        .bind(chrono::Utc::now().timestamp())
        .bind(&req.id)
        .execute(&st.pool)
        .await;
    } else {
        let _ = sqlx::query(
            "INSERT INTO peers (id, cpu, hostname, memory, os, username, uuid, version, last_online_time) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)",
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
    // 先按风险规则评估（只对「新建连接」动作评估：action=connect / 空）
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
}

async fn audit_file(State(st): State<AppState>, Json(req): Json<AuditFileReq>) -> Json<Value> {
    let _ = sqlx::query("INSERT INTO audit_files (from_peer, info, is_file) VALUES ($1,$2,$3)")
        .bind(&req.from_peer)
        .bind(&req.info)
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
