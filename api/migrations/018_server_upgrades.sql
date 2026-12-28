-- P5-1 服务端升级（主程序 hbbs/hbbr 源码包 → 编镜像 → 推 Harbor → 重启）
-- 以及 API 自身升级（zephdesk-api-rs，构建 + 推镜像）
CREATE TABLE IF NOT EXISTS server_upgrades (
    id BIGSERIAL PRIMARY KEY,
    kind VARCHAR(16) NOT NULL DEFAULT 'hbbs',   -- hbbs | api
    source_pkg_id BIGINT NOT NULL DEFAULT 0,
    version VARCHAR(64) NOT NULL DEFAULT '',
    image_tag VARCHAR(255) NOT NULL DEFAULT '',
    status VARCHAR(32) NOT NULL DEFAULT 'queued',  -- queued | running | success | failed
    progress INT NOT NULL DEFAULT 0,
    message TEXT NOT NULL DEFAULT '',
    log TEXT NOT NULL DEFAULT '',
    created_by BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_server_upgrades_kind ON server_upgrades(kind);
CREATE INDEX IF NOT EXISTS idx_server_upgrades_status ON server_upgrades(status);

-- 记录当前已部署的镜像版本（用于页面显示「可升级到」）
CREATE TABLE IF NOT EXISTS deployed_versions (
    kind VARCHAR(32) PRIMARY KEY,     -- hbbs | api
    version VARCHAR(64) NOT NULL DEFAULT '',
    image VARCHAR(255) NOT NULL DEFAULT '',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
