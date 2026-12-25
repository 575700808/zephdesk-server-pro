-- ============ P5 权限模型（参考 Snipe-IT） ============
-- 角色（权限位模板）
CREATE TABLE IF NOT EXISTS roles (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(128) NOT NULL DEFAULT '',
    permissions JSONB NOT NULL DEFAULT '{}'::jsonb,
    is_system BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- 组织三层：公司/分公司 -> 部门 -> 位置
CREATE TABLE IF NOT EXISTS companies (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(128) NOT NULL DEFAULT '',
    parent_id BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS departments (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(128) NOT NULL DEFAULT '',
    company_id BIGINT NOT NULL DEFAULT 0,
    parent_id BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS locations (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(128) NOT NULL DEFAULT '',
    company_id BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- users 加角色 / 组织列
ALTER TABLE users ADD COLUMN IF NOT EXISTS role_id BIGINT NOT NULL DEFAULT 0;
ALTER TABLE users ADD COLUMN IF NOT EXISTS company_id BIGINT NOT NULL DEFAULT 0;
ALTER TABLE users ADD COLUMN IF NOT EXISTS department_id BIGINT NOT NULL DEFAULT 0;
ALTER TABLE users ADD COLUMN IF NOT EXISTS location_id BIGINT NOT NULL DEFAULT 0;

-- peers 加组织列（数据范围用）
ALTER TABLE peers ADD COLUMN IF NOT EXISTS company_id BIGINT NOT NULL DEFAULT 0;
ALTER TABLE peers ADD COLUMN IF NOT EXISTS department_id BIGINT NOT NULL DEFAULT 0;

-- 初始化内置角色
INSERT INTO roles (name, permissions, is_system)
SELECT '超级管理员', '{"super_admin":true}'::jsonb, TRUE
WHERE NOT EXISTS (SELECT 1 FROM roles WHERE is_system = TRUE AND name = '超级管理员');

INSERT INTO roles (name, permissions, is_system)
SELECT '管理员', '{"devices.view":true,"devices.create":true,"devices.edit":true,"devices.delete":true,"users.view":true,"users.create":true,"users.edit":true,"users.delete":true,"groups.view":true,"groups.manage":true,"settings.manage":true,"logs.view":true,"apikey.manage":true,"self.password":true,"self.2fa":true,"self.profile":true}'::jsonb, TRUE
WHERE NOT EXISTS (SELECT 1 FROM roles WHERE is_system = TRUE AND name = '管理员');

INSERT INTO roles (name, permissions, is_system)
SELECT '普通用户', '{"devices.view.self":true,"apikey.manage":true,"self.password":true,"self.2fa":true,"self.profile":true,"groups.view":true}'::jsonb, TRUE
WHERE NOT EXISTS (SELECT 1 FROM roles WHERE is_system = TRUE AND name = '普通用户');
