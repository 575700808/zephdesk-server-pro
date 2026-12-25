-- 首次启动自动创建的 admin 需强制改密：标记位
ALTER TABLE users ADD COLUMN IF NOT EXISTS must_change_pwd BOOLEAN NOT NULL DEFAULT FALSE;
