-- P5-2 多中继 + GeoIP
CREATE TABLE IF NOT EXISTS relay_servers (
    id BIGSERIAL PRIMARY KEY,
    host VARCHAR(255) NOT NULL DEFAULT '',
    port INT NOT NULL DEFAULT 21117,
    region VARCHAR(64) NOT NULL DEFAULT '',
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    weight INT NOT NULL DEFAULT 100,
    remark VARCHAR(255) NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_relay_servers_enabled ON relay_servers(enabled);
