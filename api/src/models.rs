use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password: String,
    pub nickname: String,
    pub avatar: String,
    pub group_id: i64,
    pub is_admin: bool,
    pub status: i32,
    pub remark: String,
    pub must_change_pwd: bool,
    pub role_id: i64,
    pub company_id: i64,
    pub department_id: i64,
    pub location_id: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Peer {
    pub row_id: i64,
    pub id: String,
    pub cpu: String,
    pub hostname: String,
    pub memory: String,
    pub os: String,
    pub username: String,
    pub uuid: String,
    pub version: String,
    pub user_id: i64,
    pub last_online_time: i64,
    pub last_online_ip: String,
    pub group_id: i64,
    pub alias: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub user_id: i64,
    pub color: i64,
    pub collection_id: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AddressBook {
    pub row_id: i64,
    pub id: String,
    pub username: String,
    pub password: String,
    pub hostname: String,
    pub alias: String,
    pub platform: String,
    pub tags: String,
    pub hash: String,
    pub user_id: i64,
    pub force_always_relay: bool,
    pub rdp_port: String,
    pub rdp_username: String,
    pub online: bool,
    pub login_name: String,
    pub same_server: bool,
    pub collection_id: i64,
    pub deleted_at: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Group {
    pub id: i64,
    pub name: String,
    #[sqlx(rename = "type")]
    pub group_type: i32,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DeviceGroup {
    pub id: i64,
    pub name: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UserToken {
    pub id: i64,
    pub user_id: i64,
    pub device_uuid: String,
    pub device_id: String,
    pub token: String,
    pub expired_at: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct LoginLog {
    pub id: i64,
    pub user_id: i64,
    pub client: String,
    pub device_id: String,
    pub uuid: String,
    pub ip: String,
    #[sqlx(rename = "type")]
    pub log_type: String,
    pub platform: String,
    pub user_token_id: i64,
    pub is_deleted: i16,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AuditConn {
    pub id: i64,
    pub action: String,
    pub conn_id: i64,
    pub peer_id: String,
    pub from_peer: String,
    pub from_name: String,
    pub ip: String,
    pub session_id: String,
    #[sqlx(rename = "type")]
    pub conn_type: i32,
    pub uuid: String,
    pub close_time: i64,
    pub remark: String,
    pub risk_level: i16,
    pub risk_reason: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AuditFile {
    pub id: i64,
    pub from_peer: String,
    pub info: String,
    pub is_file: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ShareRecord {
    pub id: i64,
    pub user_id: i64,
    pub peer_id: String,
    pub share_token: String,
    pub password_type: String,
    pub password: String,
    pub expire: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AddressBookCollection {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub is_shared: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AddressBookCollectionRule {
    pub id: i64,
    pub user_id: i64,
    pub collection_id: i64,
    pub rule: i32,
    #[sqlx(rename = "type")]
    pub rule_type: i32,
    pub to_id: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// 通用列表响应（分页）
#[derive(Debug, Serialize)]
pub struct PageResp<T> {
    pub list: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
}


#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ApiToken {
    pub id: i64,
    pub name: String,
    pub token_prefix: String,
    #[serde(skip_serializing)]
    pub token_hash: String,
    pub user_id: i64,
    pub scopes: String,
    pub expires_at: i64,
    pub last_used_at: i64,
    pub last_used_ip: String,
    pub enabled: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}


#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AuditConsole {
    pub id: i64,
    pub user_id: i64,
    pub action: String,
    pub detail: String,
    pub ip: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct RiskRule {
    pub id: i64,
    pub rule_type: String,
    pub threshold: i64,
    pub window_sec: i64,
    pub enabled: bool,
    pub remark: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}


#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PeerPermission {
    pub id: i64,
    pub peer_id: String,
    pub user_id: i64,
    pub group_id: i64,
    pub device_group_id: i64,
    pub permission: i16,
    pub remark: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AccessControlRule {
    pub id: i64,
    pub rule_key: String,
    pub rule_value: String,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}


#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Strategy {
    pub id: i64,
    pub name: String,
    pub content: String,
    pub remark: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct StrategyBinding {
    pub id: i64,
    pub strategy_id: i64,
    pub peer_id: String,
    pub user_id: i64,
    pub device_group_id: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}


#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Role {
    pub id: i64,
    pub name: String,
    pub permissions: serde_json::Value,
    pub is_system: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Company {
    pub id: i64,
    pub name: String,
    pub parent_id: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Department {
    pub id: i64,
    pub name: String,
    pub company_id: i64,
    pub parent_id: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Location {
    pub id: i64,
    pub name: String,
    pub company_id: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}
