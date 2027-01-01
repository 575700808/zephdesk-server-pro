//! 首次启动：空库自动创建 admin 账号。
//!
//! 行为：
//! - 若 users 表为空 → 用环境变量 ADMIN_INIT_PWD 指定的密码，或随机生成 16 位密码
//! - 密码写进日志（stderr，一次）并标记 must_change_pwd = TRUE
//! - 已有任何用户 → 什么都不做（幂等）
//!
//! 注意：仅当 users 表里 **完全没有** 用户时才触发，避免覆盖已有部署。

use anyhow::Result;
use sqlx::PgPool;

/// 生成随机密码（16 位，去掉了容易混淆的字符 0/O/1/l/I）
pub fn gen_password(len: usize) -> String {
    const CHARS: &[u8] = b"abcdefghjkmnpqrstuvwxyzABCDEFGHJKMNPQRSTUVWXYZ23456789";
    let mut out = String::with_capacity(len);
    // 用系统随机源（getrandom via std::collections::hash_map::RandomState 种子不够强），
    // 这里用 uuid v4 的随机字节拼接，足够（uuid crate 用 OS 随机源）
    while out.len() < len {
        let u = uuid::Uuid::new_v4();
        for b in u.as_bytes() {
            if out.len() >= len {
                break;
            }
            let idx = (*b as usize) % CHARS.len();
            out.push(CHARS[idx] as char);
        }
    }
    out
}

/// 若库为空则创建 admin，返回是否创建了。
pub async fn ensure_admin(pool: &PgPool) -> Result<bool> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;
    if count > 0 {
        return Ok(false);
    }

    let username = std::env::var("ADMIN_INIT_USER")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "admin".to_string());
    let from_env = std::env::var("ADMIN_INIT_PWD")
        .ok()
        .filter(|s| !s.trim().is_empty());
    let generated = from_env.is_none();
    let password = match from_env {
        Some(p) => p,
        None => gen_password(16),
    };

    sqlx::query(
        "INSERT INTO users (username, password, email, nickname, group_id, is_admin, status, must_change_pwd)
         VALUES ($1, $2, '', '', 0, TRUE, 1, TRUE)",
    )
    .bind(&username)
    .bind(&password)
    .execute(pool)
    .await?;

    // 关键：把初始密码打在日志里（只此一次，后续不会再出现）
    eprintln!("============================================================");
    eprintln!("  [FreedomDesk] first-run admin account created");
    eprintln!("  username: {}", username);
    if generated {
        eprintln!("  password: {}   <-- 随机生成，请立刻登录后修改", password);
    } else {
        eprintln!("  password: (来自 ADMIN_INIT_PWD 环境变量)");
    }
    eprintln!("  首次登录会被强制要求修改密码。");
    eprintln!("============================================================");

    Ok(true)
}
