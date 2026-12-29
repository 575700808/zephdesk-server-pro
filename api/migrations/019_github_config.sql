-- GitHub 账号配置（仓库 / PAT / 代理 / SSH 密钥）
CREATE TABLE IF NOT EXISTS github_config (
    id BIGSERIAL PRIMARY KEY,
    repo VARCHAR(255) NOT NULL DEFAULT '575700808/zephdesk',
    token VARCHAR(512) NOT NULL DEFAULT '',            -- PAT（加密存）
    workflow VARCHAR(255) NOT NULL DEFAULT '',         -- 默认工作流文件（可选）
    proxy_enabled BOOLEAN NOT NULL DEFAULT FALSE,
    proxy_scheme VARCHAR(16) NOT NULL DEFAULT 'http',  -- http | https | socks5
    proxy_host VARCHAR(255) NOT NULL DEFAULT '',
    proxy_port INT NOT NULL DEFAULT 0,
    proxy_user VARCHAR(128) NOT NULL DEFAULT '',
    proxy_pass VARCHAR(256) NOT NULL DEFAULT '',       -- 加密存
    ssh_private_key TEXT NOT NULL DEFAULT '',          -- 加密存
    ssh_public_key TEXT NOT NULL DEFAULT '',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
