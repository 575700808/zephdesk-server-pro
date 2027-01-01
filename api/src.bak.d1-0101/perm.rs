//! 权限模型（参考 Snipe-IT 的 access level 权限位）
//!
//! 判定顺序：
//! 1. `roles.permissions.super_admin == true` → 超级管理员，永远放行
//! 2. `roles.permissions.<perm> == true` → 放行
//! 3. `users.is_admin == true` 且没有 role（兼容旧数据）→ 视为管理员（拥有全部 admin 权限）
//!
//! 权限位命名：`{资源}.{动作}`，例如 `devices.view`、`devices.view.self`、`users.create`

use crate::models::User;
use crate::state::AppState;
use serde_json::Value;

/// 权限位常量
pub const DEVICES_VIEW: &str = "devices.view";
pub const DEVICES_VIEW_SELF: &str = "devices.view.self";
pub const DEVICES_CREATE: &str = "devices.create";
pub const DEVICES_EDIT: &str = "devices.edit";
pub const DEVICES_DELETE: &str = "devices.delete";
pub const USERS_VIEW: &str = "users.view";
pub const USERS_CREATE: &str = "users.create";
pub const USERS_EDIT: &str = "users.edit";
pub const USERS_DELETE: &str = "users.delete";
pub const GROUPS_VIEW: &str = "groups.view";
pub const GROUPS_MANAGE: &str = "groups.manage";
pub const DEVICE_GROUPS_VIEW: &str = "device_groups.view";
pub const DEVICE_GROUPS_MANAGE: &str = "device_groups.manage";
pub const SETTINGS_MANAGE: &str = "settings.manage";
pub const LOGS_VIEW: &str = "logs.view";
pub const APIKEY_MANAGE: &str = "apikey.manage";
pub const SELF_PASSWORD: &str = "self.password";
pub const SELF_2FA: &str = "self.2fa";
pub const SELF_PROFILE: &str = "self.profile";

/// 管理员权限位集合（`is_admin=true` 兼容旧数据时默认拥有）
const ADMIN_PERMS: &[&str] = &[
    DEVICES_VIEW, DEVICES_VIEW_SELF, DEVICES_CREATE, DEVICES_EDIT, DEVICES_DELETE,
    USERS_VIEW, USERS_CREATE, USERS_EDIT, USERS_DELETE,
    GROUPS_VIEW, GROUPS_MANAGE, DEVICE_GROUPS_VIEW, DEVICE_GROUPS_MANAGE,
    SETTINGS_MANAGE, LOGS_VIEW, APIKEY_MANAGE,
    SELF_PASSWORD, SELF_2FA, SELF_PROFILE,
];

/// 读用户的权限 JSON
/// 规则：有 role → 用角色的权限位；**is_admin=true 且没 role** → 管理员全开（兼容旧数据）
/// 注意：is_admin=true 且同时有 role → **以 role 为准**（与 Snipe-IT 一致：admin 身份由角色决定）
pub async fn perms_of(st: &AppState, u: &User) -> Value {
    // 有 role → 用 role 的权限位
    if u.role_id > 0 {
        if let Ok(Some(p)) = sqlx::query_scalar::<_, Value>(
            "SELECT permissions FROM roles WHERE id = $1",
        )
        .bind(u.role_id)
        .fetch_optional(&st.pool)
        .await
        {
            if p.is_object() {
                return p;
            }
        }
    }
    // 兼容：is_admin 但没有 role → 全部管理员权限位
    if u.is_admin {
        let mut obj = serde_json::Map::new();
        for k in ADMIN_PERMS {
            obj.insert((*k).to_string(), Value::Bool(true));
        }
        obj.insert("super_admin".into(), Value::Bool(true));
        return Value::Object(obj);
    }
    // 普通用户默认权限
    let mut obj = serde_json::Map::new();
    for k in [DEVICES_VIEW_SELF, APIKEY_MANAGE, SELF_PASSWORD, SELF_2FA, SELF_PROFILE, GROUPS_VIEW] {
        obj.insert(k.to_string(), Value::Bool(true));
    }
    Value::Object(obj)
}

/// 是否拥有某权限位
pub async fn has_perm(st: &AppState, u: &User, perm: &str) -> bool {
    let p = perms_of(st, u).await;
    if p.get("super_admin").and_then(|v| v.as_bool()).unwrap_or(false) {
        return true;
    }
    p.get(perm).and_then(|v| v.as_bool()).unwrap_or(false)
}

/// 是否超级管理员
pub async fn is_super(st: &AppState, u: &User) -> bool {
    let p = perms_of(st, u).await;
    p.get("super_admin").and_then(|v| v.as_bool()).unwrap_or(false)
}
