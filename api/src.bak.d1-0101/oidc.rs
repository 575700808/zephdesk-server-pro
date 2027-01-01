//! P4-3 OIDC（OpenID Connect）单点登录：discovery / 授权 URL / token 交换 / userinfo
use serde_json::Value;

#[derive(Clone, Debug)]
pub struct Discovery {
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub userinfo_endpoint: String,
    pub issuer: String,
}

/// 拉取 /.well-known/openid-configuration
pub async fn discover(issuer: &str) -> Result<Discovery, String> {
    let base = issuer.trim_end_matches('/');
    let url = format!("{base}/.well-known/openid-configuration");
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("client: {e}"))?;
    let v: Value = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("discover request: {e}"))?
        .json()
        .await
        .map_err(|e| format!("discover parse: {e}"))?;
    let g = |k: &str| -> Result<String, String> {
        v.get(k)
            .and_then(|x| x.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| format!("discovery missing {k}"))
    };
    Ok(Discovery {
        authorization_endpoint: g("authorization_endpoint")?,
        token_endpoint: g("token_endpoint")?,
        userinfo_endpoint: g("userinfo_endpoint")?,
        issuer: g("issuer")?,
    })
}

/// 构造授权 URL（含 state / nonce）
pub fn auth_url(
    d: &Discovery,
    client_id: &str,
    redirect_uri: &str,
    scopes: &str,
    state: &str,
    nonce: &str,
) -> String {
    let enc = urlencode;
    format!(
        "{}?response_type=code&client_id={}&redirect_uri={}&scope={}&state={}&nonce={}",
        d.authorization_endpoint,
        enc(client_id),
        enc(redirect_uri),
        enc(scopes),
        enc(state),
        enc(nonce)
    )
}

/// 用授权码换 token
pub async fn exchange_code(
    d: &Discovery,
    client_id: &str,
    client_secret: &str,
    code: &str,
    redirect_uri: &str,
) -> Result<Value, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("client: {e}"))?;
    let resp = client
        .post(&d.token_endpoint)
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", redirect_uri),
            ("client_id", client_id),
            ("client_secret", client_secret),
        ])
        .send()
        .await
        .map_err(|e| format!("token request: {e}"))?;
    let status = resp.status();
    let v: Value = resp.json().await.map_err(|e| format!("token parse: {e}"))?;
    if !status.is_success() {
        return Err(format!("token exchange failed: {status} {v}"));
    }
    Ok(v)
}

/// 用 access_token 取 userinfo
pub async fn userinfo(d: &Discovery, access_token: &str) -> Result<Value, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("client: {e}"))?;
    let resp = client
        .get(&d.userinfo_endpoint)
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|e| format!("userinfo request: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("userinfo failed: {}", resp.status()));
    }
    resp.json().await.map_err(|e| format!("userinfo parse: {e}"))
}

/// 极简 urlencode（RFC 3986 unreserved 保留）
pub fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

/// 生成随机 state / nonce
pub fn rand_token() -> String {
    let u = uuid::Uuid::new_v4();
    u.simple().to_string()
}
