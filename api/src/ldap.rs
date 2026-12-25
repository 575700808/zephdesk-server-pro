//! P4-4 LDAP 认证：用户口令校验（bind 测试）
use ldap3::{LdapConn, Scope, SearchEntry};

/// LDAP 配置（供认证使用）
pub struct LdapSettings {
    pub host: String,
    pub port: i32,
    pub base_dn: String,
    pub bind_dn: String,
    pub bind_password: String,
    pub user_filter: String,
    pub tls: bool,
}

/// 转义 LDAP filter 中的特殊字符（防 LDAP 注入：)( 等）
pub fn escape_filter(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '\\' => out.push_str("\\5c"),
            '*' => out.push_str("\\2a"),
            '(' => out.push_str("\\28"),
            ')' => out.push_str("\\29"),
            '\0' => out.push_str("\\00"),
            _ => out.push(c),
        }
    }
    out
}

/// 校验用户名/密码：先 bind 服务账号 → 搜索用户 DN → 再用该 DN + 密码 bind
/// 成功返回用户的显示名/邮箱等（这里返回 uid 字符串）；失败返回 Err
pub fn verify(
    cfg: &LdapSettings,
    username: &str,
    password: &str,
) -> Result<String, String> {
    if username.trim().is_empty() || password.is_empty() {
        return Err("empty username or password".into());
    }
    // 拒绝含控制字符 / 明显注入的用户名
    if username.contains('(') || username.contains(')') || username.contains('*') {
        return Err("invalid username".into());
    }
    let url = if cfg.tls {
        format!("ldaps://{}:{}", cfg.host, cfg.port)
    } else {
        format!("ldap://{}:{}", cfg.host, cfg.port)
    };
    let mut conn = LdapConn::new(&url).map_err(|e| format!("connect: {e}"))?;
    // 1) 用服务账号 bind（bind_dn 为空则匿名）
    if !cfg.bind_dn.is_empty() {
        conn.simple_bind(&cfg.bind_dn, &cfg.bind_password)
            .map_err(|e| format!("service bind: {e}"))?
            .success()
            .map_err(|e| format!("service bind reject: {e}"))?;
    }
    // 2) 搜索用户
    let escaped = escape_filter(username);
    let filter = cfg.user_filter.replace("{username}", &escaped);
    let (rs, _res) = conn
        .search(
            &cfg.base_dn,
            Scope::Subtree,
            &filter,
            vec!["dn", "uid", "cn", "mail"],
        )
        .map_err(|e| format!("search: {e}"))?
        .success()
        .map_err(|e| format!("search reject: {e}"))?;
    let entry = rs.into_iter().next().map(SearchEntry::construct);
    let entry = match entry {
        Some(e) => e,
        None => return Err("user not found".into()),
    };
    let user_dn = entry.dn.clone();
    // 3) 用用户 DN + 密码 bind 验证口令
    let mut uconn = LdapConn::new(&url).map_err(|e| format!("connect2: {e}"))?;
    match uconn.simple_bind(&user_dn, password) {
        Ok(res) => {
            let _ = res.success().map_err(|e| format!("user bind reject: {e}"))?;
        }
        Err(e) => return Err(format!("user bind: {e}")),
    }
    // 4) 取显示名（uid/cn/mail）
    let label = entry.attrs.get("uid").and_then(|v| v.first()).cloned()
        .or_else(|| entry.attrs.get("cn").and_then(|v| v.first()).cloned())
        .unwrap_or_else(|| username.to_string());
    Ok(label)
}
