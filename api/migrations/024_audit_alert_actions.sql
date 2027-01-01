-- 024：告警处置独立表（审计严格：谁处置、何时、动作、备注，只追加）
CREATE TABLE IF NOT EXISTS audit_alert_actions (
    id BIGSERIAL PRIMARY KEY,
    audit_conn_id BIGINT NOT NULL,
    action VARCHAR(32) NOT NULL,          -- ack / reopen / escalate
    note TEXT NOT NULL DEFAULT '',
    operator_id BIGINT NOT NULL,
    operator_name VARCHAR(64) NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_aaa_conn ON audit_alert_actions(audit_conn_id);

-- 登录日志删除端点下线后，历史误删保护：login_logs 也加防删触发器（与审计表同款）
CREATE OR REPLACE FUNCTION login_no_delete() RETURNS trigger AS $$
BEGIN
  RAISE EXCEPTION 'login_logs is append-only (delete denied)';
END $$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_login_logs_nd ON login_logs;
CREATE TRIGGER trg_login_logs_nd BEFORE DELETE ON login_logs FOR EACH ROW EXECUTE FUNCTION login_no_delete();
