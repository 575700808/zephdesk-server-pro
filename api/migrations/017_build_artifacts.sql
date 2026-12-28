-- P5-1 多产物支持：build_jobs 增加 artifacts_json（array of {name,size,path}）
ALTER TABLE build_jobs ADD COLUMN IF NOT EXISTS artifacts_json TEXT NOT NULL DEFAULT '';
