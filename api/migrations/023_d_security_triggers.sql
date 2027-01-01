-- D4 审计防篡改：三张审计表只允许追加
-- remark 字段是 console 的备注功能（合法 UPDATE），单独放行
-- close_time 是连接关闭回填（合法 UPDATE），单独放行

CREATE OR REPLACE FUNCTION audit_no_delete() RETURNS trigger AS $$
BEGIN
  RAISE EXCEPTION 'audit table is append-only (delete denied)';
END $$ LANGUAGE plpgsql;

CREATE OR REPLACE FUNCTION audit_no_update() RETURNS trigger AS $$
BEGIN
  -- 白名单列更新放行：remark（备注）、close_time（连接关闭回填）
  IF TG_ARGV[0] = 'conns' THEN
    IF TG_TABLE_NAME = 'audit_conns' AND (NEW.remark IS DISTINCT FROM OLD.remark OR NEW.close_time IS DISTINCT FROM OLD.close_time OR NEW.updated_at IS DISTINCT FROM OLD.updated_at) THEN
      -- 只允许 remark/close_time/updated_at 变化，其余列必须原值
      IF NEW.id = OLD.id AND NEW.action = OLD.action AND NEW.conn_id = OLD.conn_id AND NEW.peer_id = OLD.peer_id AND NEW.ip = OLD.ip AND NEW.session_id = OLD.session_id AND NEW.risk_level = OLD.risk_level AND NEW.risk_reason = OLD.risk_reason THEN
        RETURN NEW;
      END IF;
    END IF;
  END IF;
  RAISE EXCEPTION 'audit table is append-only (update denied)';
END $$ LANGUAGE plpgsql;

-- DELETE 拦截
DROP TRIGGER IF EXISTS trg_audit_conns_nd ON audit_conns;
CREATE TRIGGER trg_audit_conns_nd BEFORE DELETE ON audit_conns FOR EACH ROW EXECUTE FUNCTION audit_no_delete();
DROP TRIGGER IF EXISTS trg_audit_files_nd ON audit_files;
CREATE TRIGGER trg_audit_files_nd BEFORE DELETE ON audit_files FOR EACH ROW EXECUTE FUNCTION audit_no_delete();
DROP TRIGGER IF EXISTS trg_audit_consoles_nd ON audit_consoles;
CREATE TRIGGER trg_audit_consoles_nd BEFORE DELETE ON audit_consoles FOR EACH ROW EXECUTE FUNCTION audit_no_delete();

-- UPDATE 拦截（conns 走白名单列放行逻辑，files/consoles 全禁）
DROP TRIGGER IF EXISTS trg_audit_conns_nu ON audit_conns;
CREATE TRIGGER trg_audit_conns_nu BEFORE UPDATE ON audit_conns FOR EACH ROW EXECUTE FUNCTION audit_no_update('conns');
DROP TRIGGER IF EXISTS trg_audit_files_nu ON audit_files;
CREATE TRIGGER trg_audit_files_nu BEFORE UPDATE ON audit_files FOR EACH ROW EXECUTE FUNCTION audit_no_update('files');
DROP TRIGGER IF EXISTS trg_audit_consoles_nu ON audit_consoles;
CREATE TRIGGER trg_audit_consoles_nu BEFORE UPDATE ON audit_consoles FOR EACH ROW EXECUTE FUNCTION audit_no_update('consoles');
