-- P3-3: 地址簿共享

-- 集合是否共享
ALTER TABLE address_book_collections ADD COLUMN IF NOT EXISTS is_shared BOOLEAN NOT NULL DEFAULT FALSE;

-- 回收站：软删除
ALTER TABLE address_books ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMPTZ;

CREATE INDEX IF NOT EXISTS idx_ab_collection_rules_collection ON address_book_collection_rules (collection_id);
