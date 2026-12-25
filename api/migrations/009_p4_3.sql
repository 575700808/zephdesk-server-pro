-- P4-3: OIDC 单点登录配置

CREATE TABLE IF NOT EXISTS oidc_config (
    id BIGSERIAL PRIMARY KEY,
    issuer VARCHAR(512) NOT NULL DEFAULT '',
    client_id VARCHAR(256) NOT NULL DEFAULT '',
    client_secret VARCHAR(512) NOT NULL DEFAULT '',
    redirect_uri VARCHAR(512) NOT NULL DEFAULT '',
    scopes VARCHAR(256) NOT NULL DEFAULT 'openid email profile',
    enabled BOOLEAN NOT NULL DEFAULT FALSE,
    auto_create BOOLEAN NOT NULL DEFAULT TRUE,
    default_group VARCHAR(128) NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- OIDC 登录流程中间态（state/nonce，10 分钟有效）
CREATE TABLE IF NOT EXISTS sso_states (
    state VARCHAR(128) PRIMARY KEY,
    nonce VARCHAR(128) NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
