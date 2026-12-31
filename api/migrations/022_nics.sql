-- 阶段2：网卡列表 JSON（[{name, model, ip, mac}]，已过滤主机侧虚拟交换机）
ALTER TABLE peers ADD COLUMN IF NOT EXISTS nics TEXT NOT NULL DEFAULT '';
