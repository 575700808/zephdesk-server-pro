-- P2 白盒遗留修复：peer_permissions 唯一约束（先清理重复行）

-- 1) 删除重复行（同 peer_id + user_id + group_id + device_group_id 只保留 id 最大的那行）
DELETE FROM peer_permissions p
USING peer_permissions q
WHERE p.peer_id = q.peer_id
  AND p.user_id = q.user_id
  AND p.group_id = q.group_id
  AND p.device_group_id = q.device_group_id
  AND p.id < q.id;

-- 2) 唯一约束（索引保证可重复执行）
CREATE UNIQUE INDEX IF NOT EXISTS uniq_peer_permissions_target
  ON peer_permissions (peer_id, user_id, group_id, device_group_id);
