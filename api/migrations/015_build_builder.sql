-- P5-1 构建执行方式：local(138 自建构建机) | github(Actions)
ALTER TABLE build_jobs ADD COLUMN IF NOT EXISTS builder VARCHAR(16) NOT NULL DEFAULT 'local';
CREATE INDEX IF NOT EXISTS idx_build_jobs_builder ON build_jobs(builder);
