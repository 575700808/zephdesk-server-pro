-- 020: 位置功能下线（2026-12-29）——幂等清理
DROP TABLE IF EXISTS locations;
ALTER TABLE users DROP COLUMN IF EXISTS location_id;
