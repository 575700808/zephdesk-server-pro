use anyhow::Result;
use sqlx::PgPool;

use crate::config::Config;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub cfg: Config,
    /// 登录失败限速：username -> (失败次数, 窗口起始秒)
    pub login_limits: std::sync::Arc<tokio::sync::Mutex<std::collections::HashMap<String, (u32, i64)>>>,
}

impl AppState {
    /// 记录一次登录失败，返回当前窗口内失败次数
    pub async fn note_login_fail(&self, username: &str) -> u32 {
        let mut m = self.login_limits.lock().await;
        let now = chrono::Utc::now().timestamp();
        let e = m.entry(username.to_string()).or_insert((0, now));
        if now - e.1 > 300 {
            *e = (0, now);
        }
        e.0 += 1;
        e.0
    }
    /// 清除失败计数（登录成功）
    pub async fn clear_login_fail(&self, username: &str) {
        self.login_limits.lock().await.remove(username);
    }
    /// 当前失败次数
    pub async fn login_fail_count(&self, username: &str) -> u32 {
        let m = self.login_limits.lock().await;
        let now = chrono::Utc::now().timestamp();
        m.get(username).map(|(n, t)| if now - *t > 300 { 0 } else { *n }).unwrap_or(0)
    }
}

const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001_init.sql"),
    include_str!("../migrations/002_p2.sql"),
    include_str!("../migrations/003_p2_2.sql"),
    include_str!("../migrations/004_p2_3.sql"),
    include_str!("../migrations/005_p2_fix.sql"),
    include_str!("../migrations/006_p3_1.sql"),
    include_str!("../migrations/007_p3_3.sql"),
    include_str!("../migrations/008_p4.sql"),
    include_str!("../migrations/009_p4_3.sql"),
    include_str!("../migrations/010_p4_4.sql"),
    include_str!("../migrations/011_p4_5.sql"),
    include_str!("../migrations/012_p5_perms.sql"),
    include_str!("../migrations/013_branding.sql"),
    include_str!("../migrations/014_p5_1.sql"),
    include_str!("../migrations/015_build_builder.sql"),
    include_str!("../migrations/017_build_artifacts.sql"),
    include_str!("../migrations/018_server_upgrades.sql"),
    include_str!("../migrations/019_github_config.sql"),
    include_str!("../migrations/020_drop_location.sql"),
    include_str!("../migrations/021_hardware_report.sql"),
    include_str!("../migrations/022_nics.sql"),
];

/// D4 审计防篡改触发器：plpgsql $$块$$ 内含分号，不能走 split(';') 逐句执行，
/// 单独整文件执行（幂等：CREATE OR REPLACE + DROP TRIGGER IF EXISTS）
const RAW_MIGRATIONS: &[&str] = &[
    include_str!("../migrations/023_d_security_triggers.sql"),
    include_str!("../migrations/024_audit_alert_actions.sql"),
];

/// 把含 plpgsql $$...$$ 块的 SQL 文件拆成单语句：$$ 内的分号不切，
/// 语句边界 = 非 $$ 状态下行尾分号
fn split_raw_sql(sql: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_dollar = false;
    for line in sql.lines() {
        let mut s = line;
        loop {
            match s.find("$$") {
                Some(p) => {
                    cur.push_str(&s[..p + 2]);
                    s = &s[p + 2..];
                    in_dollar = !in_dollar;
                }
                None => {
                    cur.push_str(s);
                    break;
                }
            }
        }
        cur.push('\n');
        let trimmed = cur.trim();
        if !in_dollar && trimmed.ends_with(';') {
            let t = trimmed.trim_end_matches(';').trim();
            if !t.is_empty() {
                out.push(t.to_string());
            }
            cur.clear();
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

pub async fn run_migrations(pool: &PgPool) -> Result<()> {
    // 先跑 raw 整文件迁移（触发器等 plpgsql 块）：$$...$$ 块内不分句
    for sql in RAW_MIGRATIONS.iter() {
        for stmt in split_raw_sql(sql) {
            if let Err(e) = sqlx::query(sqlx::AssertSqlSafe(stmt))
                .execute(pool)
                .await
            {
                let msg = e.to_string();
                // CREATE OR REPLACE 幂等；已存在同名且兼容的触发器也算过
                if !msg.contains("already exists") {
                    tracing::warn!("raw migration failed (non-fatal): {}", msg);
                }
            }
        }
    }
    // 逐条执行：按 ; 切分，但先剥掉 -- 注释行（注释可能与语句同一 chunk）
    for sql in MIGRATIONS.iter() {
    for stmt in sql.split(';') {
        let cleaned: String = stmt
            .lines()
            .filter(|l| !l.trim_start().starts_with("--"))
            .collect::<Vec<_>>()
            .join("\n");
        let s = cleaned.trim();
        if s.is_empty() {
            continue;
        }
        if let Err(e) = sqlx::query(sqlx::AssertSqlSafe(s.to_string()))
            .execute(pool)
            .await
        {
            let msg = e.to_string();
            if msg.contains("already exists") || msg.contains("duplicate") {
                continue;
            }
            return Err(e.into());
        }
    }
    }
    Ok(())
}
