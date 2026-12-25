-- P2-3: 设备访问控制

CREATE TABLE IF NOT EXISTS peer_permissions (
    id BIGSERIAL PRIMARY KEY,
    peer_id VARCHAR(64) NOT NULL DEFAULT '',
    user_id BIGINT NOT NULL DEFAULT 0,
    group_id BIGINT NOT NULL DEFAULT 0,
    device_group_id BIGINT NOT NULL DEFAULT 0,
    permission SMALLINT NOT NULL DEFAULT 0, -- 0 无, 1 只读, 2 读写, 3 完全控制
    remark VARCHAR(256) NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_peer_permissions_peer ON peer_permissions (peer_id);

-- 全局访问控制规则（单行 key-value 形式：rule_key / rule_value）
CREATE TABLE IF NOT EXISTS access_control_rules (
    id BIGSERIAL PRIMARY KEY,
    rule_key VARCHAR(64) NOT NULL DEFAULT '' UNIQUE,
    rule_value VARCHAR(256) NOT NULL DEFAULT '',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
