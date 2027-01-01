//! P5-1 GitHub Actions 构建执行器
//! workflow_dispatch → 轮询 run 状态 → 下载 artifact → 存 artifacts 表

use serde_json::Value;

pub struct GhCfg {
    pub repo: String,
    pub token: String,
    pub workflow: String,
}

pub struct GhClient {
    pub http: reqwest::Client,
    pub api: String,
    pub cfg: GhCfg,
}

/// 从 github_config 表读配置（token 解密）；无配置返回 Err
pub async fn load_cfg(pool: &sqlx::PgPool) -> Result<GhCfg, String> {
    use sqlx::Row;
    let row = sqlx::query(
        "SELECT repo, token, workflow FROM github_config ORDER BY id LIMIT 1",
    ).fetch_optional(pool).await.map_err(|e| e.to_string())?;
    let Some(r) = row else { return Err("未配置 GitHub（请先在自定义客户端页填写仓库与 PAT）".to_string()) };
    let repo: String = r.try_get("repo").unwrap_or_default();
    let token_enc: String = r.try_get("token").unwrap_or_default();
    let workflow: String = r.try_get("workflow").unwrap_or_default();
    if repo.trim().is_empty() { return Err("GitHub 配置缺少仓库（如 575700808/zephdesk）".to_string()); }
    if token_enc.is_empty() { return Err("GitHub 配置缺少 API Token (PAT)".to_string()); }
    let token = crate::crypto::decrypt_password(&token_enc);
    Ok(GhCfg { repo: repo.trim().to_string(), token, workflow: workflow.trim().to_string() })
}

pub fn build_http(cfg: &GhCfg, proxy: Option<&str>) -> Result<reqwest::Client, String> {
    let mut b = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .user_agent("zephdesk-api/0.1");
    if let Some(p) = proxy {
        let px = reqwest::Proxy::all(p).map_err(|e| format!("proxy: {e}"))?;
        b = b.proxy(px);
    }
    b.build().map_err(|e| format!("client: {e}"))
}

impl GhClient {
    pub fn new(cfg: GhCfg, proxy: Option<&str>) -> Result<Self, String> {
        let http = build_http(&cfg, proxy)?;
        let api = std::env::var("GITHUB_API").unwrap_or_else(|_| "https://api.github.com".to_string());
        Ok(Self { http, api, cfg })
    }

    fn auth(&self) -> String { format!("Bearer {}", self.cfg.token) }

    /// 触发 workflow_dispatch，返回
    pub async fn dispatch(&self, workflow: &str, inputs: &Value) -> Result<(), String> {
        let url = format!("{}/repos/{}/actions/workflows/{}/dispatches", self.api, self.cfg.repo, workflow);
        let body = serde_json::json!({ "ref": "main", "inputs": inputs });
        let r = self.http.post(&url).header("Authorization", self.auth())
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .json(&body).send().await.map_err(|e| format!("dispatch req: {e}"))?;
        let st = r.status();
        if !st.is_success() {
            let t = r.text().await.unwrap_or_default();
            return Err(format!("dispatch {st}: {}", t.chars().take(300).collect::<String>()));
        }
        Ok(())
    }

    /// 查该 workflow 最近一次 run（用于拿到 run id）
    pub async fn latest_run(&self, workflow: &str) -> Result<Option<(i64, String)>, String> {
        let url = format!("{}/repos/{}/actions/workflows/{}/runs?per_page=1",
            self.api, self.cfg.repo, workflow);
        let r = self.http.get(&url).header("Authorization", self.auth())
            .header("Accept", "application/vnd.github+json").send().await.map_err(|e| format!("runs req: {e}"))?;
        let st = r.status();
        if !st.is_success() {
            let t = r.text().await.unwrap_or_default();
            return Err(format!("runs {}: {}", st, t.chars().take(200).collect::<String>()));
        }
        let v: Value = r.json().await.map_err(|e| format!("runs parse: {e}"))?;
        let wf = v.get("workflow_runs").and_then(|x| x.as_array()).and_then(|a| a.first());
        Ok(wf.map(|w| (
            w.get("id").and_then(|x| x.as_i64()).unwrap_or(0),
            w.get("status").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        )))
    }

    pub async fn run_status(&self, run_id: i64) -> Result<(String, Option<String>), String> {
        let url = format!("{}/repos/{}/actions/runs/{}", self.api, self.cfg.repo, run_id);
        let r = self.http.get(&url).header("Authorization", self.auth())
            .header("Accept", "application/vnd.github+json").send().await.map_err(|e| format!("run req: {e}"))?;
        if !r.status().is_success() {
            return Err(format!("run status {}", r.status()));
        }
        let v: Value = r.json().await.map_err(|e| format!("run parse: {e}"))?;
        let st = v.get("status").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let conc = v.get("conclusion").and_then(|x| x.as_str()).map(|s| s.to_string());
        Ok((st, conc))
    }

    pub async fn list_artifacts(&self, run_id: i64) -> Result<Vec<(i64, String, u64)>, String> {
        let url = format!("{}/repos/{}/actions/runs/{}/artifacts?per_page=50", self.api, self.cfg.repo, run_id);
        let r = self.http.get(&url).header("Authorization", self.auth())
            .header("Accept", "application/vnd.github+json").send().await.map_err(|e| format!("arts req: {e}"))?;
        if !r.status().is_success() { return Err(format!("artifacts {}", r.status())); }
        let v: Value = r.json().await.map_err(|e| format!("arts parse: {e}"))?;
        Ok(v.get("artifacts").and_then(|x| x.as_array()).map(|a| a.iter().map(|x| (
            x.get("id").and_then(|i| i.as_i64()).unwrap_or(0),
            x.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string(),
            x.get("size_in_bytes").and_then(|s| s.as_u64()).unwrap_or(0),
        )).collect()).unwrap_or_default())
    }

    /// 下载 artifact（返回原始字节）
    pub async fn download_artifact(&self, artifact_id: i64) -> Result<Vec<u8>, String> {
        let url = format!("{}/repos/{}/actions/artifacts/{}/zip", self.api, self.cfg.repo, artifact_id);
        let r = self.http.get(&url).header("Authorization", self.auth())
            .header("Accept", "application/vnd.github+json")
            .send().await.map_err(|e| format!("dl req: {e}"))?;
        if !r.status().is_success() { return Err(format!("download {}", r.status())); }
        let b = r.bytes().await.map_err(|e| format!("dl bytes: {e}"))?;
        Ok(b.to_vec())
    }
}
