-- ============ P5-1 自定义客户端生成器 ============

-- 源码包（客户端 / server 官方源码包，用户上传）
CREATE TABLE IF NOT EXISTS source_packages (
    id BIGSERIAL PRIMARY KEY,
    kind VARCHAR(16) NOT NULL DEFAULT 'client',   -- 'client' | 'server'
    version VARCHAR(64) NOT NULL DEFAULT '',
    filename VARCHAR(255) NOT NULL DEFAULT '',
    sha256 VARCHAR(128) NOT NULL DEFAULT '',
    size_bytes BIGINT NOT NULL DEFAULT 0,
    path VARCHAR(512) NOT NULL DEFAULT '',
    is_active BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_source_packages_kind ON source_packages(kind);

-- 自定义品牌（构建时的品牌信息）
CREATE TABLE IF NOT EXISTS client_brands (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(128) NOT NULL DEFAULT '',
    icon_data TEXT NOT NULL DEFAULT '',
    platform VARCHAR(32) NOT NULL DEFAULT 'windows',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- 构建任务
CREATE TABLE IF NOT EXISTS build_jobs (
    id BIGSERIAL PRIMARY KEY,
    brand_name VARCHAR(128) NOT NULL DEFAULT '',
    brand_icon VARCHAR(512) NOT NULL DEFAULT '',
    platform VARCHAR(32) NOT NULL DEFAULT 'windows',
    host VARCHAR(255) NOT NULL DEFAULT '',
    key VARCHAR(255) NOT NULL DEFAULT '',
    api_server VARCHAR(255) NOT NULL DEFAULT '',
    relay_server VARCHAR(255) NOT NULL DEFAULT '',
    source_pkg_id BIGINT NOT NULL DEFAULT 0,
    status VARCHAR(32) NOT NULL DEFAULT 'queued',   -- queued | running | success | failed
    progress INT NOT NULL DEFAULT 0,
    message TEXT NOT NULL DEFAULT '',
    log TEXT NOT NULL DEFAULT '',
    artifact_path VARCHAR(512) NOT NULL DEFAULT '',
    artifact_name VARCHAR(255) NOT NULL DEFAULT '',
    artifact_size BIGINT NOT NULL DEFAULT 0,
    created_by BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_build_jobs_status ON build_jobs(status);
