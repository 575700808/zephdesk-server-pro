//! 密码哈希（argon2id）
//! 兼容历史明文：verify() 同时支持 argon2 哈希与旧明文比对；登录成功后调用方应触发升级。
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};

pub fn is_hashed(stored: &str) -> bool {
    stored.starts_with("$argon2")
}

pub fn hash(plain: &str) -> String {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(plain.as_bytes(), &salt)
        .map(|h| h.to_string())
        .unwrap_or_default()
}

/// 校验：支持 argon2 哈希与历史明文。返回 (是否有效, 是否需要升级为哈希)。
pub fn verify(stored: &str, plain: &str) -> (bool, bool) {
    if plain.is_empty() {
        return (false, false);
    }
    if is_hashed(stored) {
        let ok = PasswordHash::new(stored)
            .map(|h| Argon2::default().verify_password(plain.as_bytes(), &h).is_ok())
            .unwrap_or(false);
        (ok, false)
    } else {
        (stored == plain, true)
    }
}

/// 登录成功后把明文升级为哈希（幂等，失败不影响登录）
pub async fn upgrade(pool: &sqlx::PgPool, user_id: i64, plain: &str) {
    let h = hash(plain);
    if h.is_empty() {
        return;
    }
    let _ = sqlx::query("UPDATE users SET password = $1, updated_at = now() WHERE id = $2")
        .bind(&h)
        .bind(user_id)
        .execute(pool)
        .await;
}
