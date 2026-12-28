-- ============ P5 品牌化（白标）配置 ============
CREATE TABLE IF NOT EXISTS branding_config (
    id BIGSERIAL PRIMARY KEY,
    site_name VARCHAR(128) NOT NULL DEFAULT '',
    logo_data TEXT NOT NULL DEFAULT '',
    favicon_data TEXT NOT NULL DEFAULT '',
    primary_color VARCHAR(32) NOT NULL DEFAULT '',
    login_subtitle VARCHAR(256) NOT NULL DEFAULT '',
    show_subtitle BOOLEAN NOT NULL DEFAULT TRUE,
    footer_text VARCHAR(256) NOT NULL DEFAULT '',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
