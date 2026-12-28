-- P5-1 构建机配置（本地自建 / 外部 SSH 构建机）
CREATE TABLE IF NOT EXISTS build_machines (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(128) NOT NULL DEFAULT '',
    kind VARCHAR(32) NOT NULL DEFAULT 'windows',   -- windows | linux
    host VARCHAR(255) NOT NULL DEFAULT '',
    port INT NOT NULL DEFAULT 22,
    username VARCHAR(128) NOT NULL DEFAULT '',
    password VARCHAR(512) NOT NULL DEFAULT '',
    private_key TEXT NOT NULL DEFAULT '',
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    is_active BOOLEAN NOT NULL DEFAULT FALSE,
    last_check TEXT NOT NULL DEFAULT '',
    last_check_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_build_machines_kind ON build_machines(kind);
