-- P2-2: 审计增强（备注 / 风险标记 / 控制台日志 / 风险规则）

-- audit_conns 扩展列
ALTER TABLE audit_conns ADD COLUMN IF NOT EXISTS remark TEXT NOT NULL DEFAULT '';
ALTER TABLE audit_conns ADD COLUMN IF NOT EXISTS risk_level SMALLINT NOT NULL DEFAULT 0;
ALTER TABLE audit_conns ADD COLUMN IF NOT EXISTS risk_reason TEXT NOT NULL DEFAULT '';

-- 控制台操作日志
CREATE TABLE IF NOT EXISTS audit_consoles (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL DEFAULT 0,
    action VARCHAR(64) NOT NULL DEFAULT '',
    detail TEXT NOT NULL DEFAULT '',
    ip VARCHAR(64) NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_audit_consoles_created ON audit_consoles (created_at DESC);

-- 风险规则（轻量：类型 + 阈值 + 时间窗 + 启用）
CREATE TABLE IF NOT EXISTS risk_rules (
    id BIGSERIAL PRIMARY KEY,
    rule_type VARCHAR(64) NOT NULL DEFAULT '',
    threshold BIGINT NOT NULL DEFAULT 0,
    window_sec BIGINT NOT NULL DEFAULT 60,
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    remark VARCHAR(256) NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX IF NOT EXISTS idx_risk_rules_type ON risk_rules (rule_type);
