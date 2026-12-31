import React, { useEffect, useState, useCallback } from "react";
import { Card, Table, Tag, Button, Space, Tabs, message, Popconfirm, Input, Modal, Select } from "antd";
import { ReloadOutlined } from "@ant-design/icons";
import { api } from "@/services/api";
import { useLocation, useNavigate } from "@umijs/max";
import { useI18n } from "@/i18n";

const ACT_RES: Record<string, string> = {
  "2fa": "两步验证", user: "用户", role: "角色", company: "公司", department: "部门",
  device_group: "设备分组", group: "分组", peer: "设备", strategy: "策略", tag: "标签",
  ab_collection: "地址簿收藏集", ab_peers: "地址簿", address_book: "地址簿",
  api_token: "API 令牌", user_token: "用户令牌", login_log: "登录日志",
  audit_conn: "连接审计", audit_file: "文件审计", audit_console: "控制台审计",
  branding: "品牌设置", smtp: "SMTP 设置", oidc: "OIDC 设置", ldap: "LDAP 设置",
  github: "GitHub 设置", security: "安全设置", server_upgrade: "服务端升级",
  source_pkg: "源码包", build_job: "构建任务", custom_client: "自定义客户端",
  share_record: "分享记录", risk_rule: "风险规则", access_control: "访问控制",
};
const ACT_VERB: Record<string, string> = {
  create: "创建", update: "更新", delete: "删除", save: "保存", test: "测试",
  enable: "启用", disable: "禁用", setup: "配置", share: "共享", unshare: "取消共享",
  restore: "恢复", toggle: "启停", close: "断开", remark: "备注", add: "添加",
  upload: "上传", activate: "设为当前", gen_ssh_key: "生成 SSH 密钥",
  bind: "绑定", unbind: "解绑", assign: "分配", revoke: "收回",
  report: "上报", generate: "生成",
};
const ACT_FULL: Record<string, string> = {
  "peer/permission/assign": "分配设备权限",
  "peer/permission/revoke": "收回设备权限",
  "server_upgrade/report": "上报升级结果",
  "2fa/setup": "配置两步验证",
  "source_pkg/activate": "启用源码包",
  "github/gen_ssh_key": "生成 SSH 密钥",
  disconnect: "断开连接",
};
function localizeAction(v: string): string {
  if (!v) return v;
  if (ACT_FULL[v]) return ACT_FULL[v];
  if (v === "登录") return v;
  const i = v.indexOf("/");
  if (i < 0) return ACT_RES[v] || ACT_VERB[v] || v;
  const r = ACT_RES[v.slice(0, i)] || v.slice(0, i);
  const b = ACT_VERB[v.slice(i + 1)] || v.slice(i + 1);
  return `${b}${r}`;
}

const __S = (k: string) => (a: any, b: any) => String(a[k] ?? "").localeCompare(String(b[k] ?? ""));
const __N = (k: string) => (a: any, b: any) => (Number(a[k] || 0)) - (Number(b[k] || 0));
const __B = (k: string) => (a: any, b: any) => (a[k] ? 1 : 0) - (b[k] ? 1 : 0);
export default function Logs() {
  const { t } = useI18n();
  const location = useLocation();
  const navigate = useNavigate();
  // 菜单是 4 条独立路由（/admin/logs/connection|file|alarm|console），组件共用，
  // 所以 tab 必须从 URL 推出来，否则点「文件」也会显示「连接」的表。
  const tabFromPath = () => {
    const p = location.pathname || "";
    if (p.endsWith("/file")) return "file";
    if (p.endsWith("/alarm")) return "alarm";
    if (p.endsWith("/console")) return "console";
    if (p.endsWith("/login")) return "login";
    return "conn";
  };
  const [tab, setTab] = useState(tabFromPath());
  const [list, setList] = useState<any[]>([]);
  const [total, setTotal] = useState(0);
  const [loading, setLoading] = useState(false);
  const [riskFilter, setRiskFilter] = useState<string>("");
  const [remarkOpen, setRemarkOpen] = useState(false);
  const [remarkVal, setRemarkVal] = useState("");
  const [remarkId, setRemarkId] = useState(0);

  const load = useCallback(async (which = tab) => {
    setLoading(true);
    try {
      let res: any;
      if (which === "conn") res = await api.auditConn({ page: 1, page_size: 500, risk_level: riskFilter === "" ? undefined : riskFilter });
      else if (which === "file") res = await api.auditFile({ page: 1, page_size: 500 });
      else if (which === "alarm") res = await api.auditConn({ page: 1, page_size: 500, risk_level: 1 });
      else if (which === "console") res = await api.consoleActivity({ page: 1, page_size: 500 });
      else res = await api.loginLogs({ page: 1, page_size: 500, exclude_client: "web-console" });
      setList(res.list || []);
      setTotal(res.total || 0);
    } catch (e: any) { message.error(e.message); }
    finally { setLoading(false); }
  }, [tab]);

  useEffect(() => { setTab(tabFromPath()); }, [location.pathname]);
  useEffect(() => { load(tab); }, [tab, load]);

  const connColumns: any[] = [
    { title: t("common.id"), dataIndex: "id", sorter: __N("id"), width: 70 },
    { title: t("logs.action"), dataIndex: "action", sorter: __S("action"), width: 80 },
    { title: t("logs.peer"), dataIndex: "peer_id", sorter: __N("peer_id") },
    { title: t("logs.fromPeer"), dataIndex: "from_peer", sorter: __S("from_peer") },
    { title: t("logs.fromName"), dataIndex: "from_name", sorter: __S("from_name") },
    { title: t("logs.ip"), dataIndex: "ip", sorter: __S("ip") },
    { title: t("common.type"), dataIndex: "type", sorter: __S("type"), width: 70 },
    { title: t("logs.session"), dataIndex: "session_id", sorter: __S("session_id") },
    {
      title: t("logs.risk"), dataIndex: "risk_level", sorter: __N("risk_level"), width: 90,
      render: (v: number) => (v ? <Tag color={v >= 2 ? "red" : "orange"}>{v >= 2 ? t("logs.riskHigh") : t("logs.riskSuspect")}</Tag> : <Tag color="green">{t("logs.riskNormal")}</Tag>),
    },
    { title: t("logs.remark"), dataIndex: "remark", sorter: __S("remark"), ellipsis: true },
    { title: t("common.time"), dataIndex: "created_at", sorter: __S("created_at"), render: (v: string) => v?.replace("T", " ").slice(0, 19) },
    {
      title: t("common.action"), width: 170,
      render: (_: any, r: any) => (
        <Space>
          <Button size="small" onClick={() => { setRemarkId(r.id); setRemarkVal(r.remark || ""); setRemarkOpen(true); }}>{t("logs.remarkBtn")}</Button>
          <Popconfirm title={t("logs.closeConfirm")} onConfirm={() => onCloseConn(r.id)}>
            <Button size="small" danger>{t("logs.closeBtn")}</Button>
          </Popconfirm>
        </Space>
      ),
    },
  ];

  const consoleColumns = [
    { title: t("common.id"), dataIndex: "id", width: 70 },
    { title: t("common.user"), dataIndex: "username", width: 100, render: (v: string, r: any) => v || (r.log_type === "fail" ? (r.uuid || "-") : `#${r.user_id}`) },
    { title: t("logs.action"), dataIndex: "action", width: 160, render: (v: string) => localizeAction(v) },
    { title: t("logs.detail"), dataIndex: "detail", ellipsis: true },
    { title: t("logs.ip"), dataIndex: "ip", width: 120 },
    { title: t("common.time"), dataIndex: "created_at", width: 150, render: (v: string) => v?.replace("T", " ").slice(0, 19) },
  ];

  const onCloseConn = async (id: number) => {
    try { await api.auditConnClose(id); message.success(t("common.success")); load(tab); }
    catch (e: any) { message.error(e.message); }
  };

  const onSaveRemark = async () => {
    try { await api.auditConnRemark(remarkId, remarkVal); setRemarkOpen(false); message.success(t("common.success")); load(tab); }
    catch (e: any) { message.error(e.message); }
  };

  const fileColumns = [
    { title: t("common.id"), dataIndex: "id", sorter: __N("id"), width: 70 },
    { title: t("logs.fromPeer"), dataIndex: "from_peer", sorter: __S("from_peer") },
    { title: "Info", dataIndex: "info", sorter: __S("info"), ellipsis: true },
    { title: "文件", dataIndex: "is_file", sorter: __S("is_file"), width: 70, render: (v: boolean) => v ? "是" : "否" },
    { title: t("common.time"), dataIndex: "created_at", sorter: __S("created_at"), render: (v: string) => v?.replace("T", " ").slice(0, 19) },
  ];

  const logColumns = [
    { title: t("common.id"), dataIndex: "id", sorter: __N("id"), width: 70 },
    { title: t("common.user"), dataIndex: "username", width: 110, render: (v: string, r: any) => v || (r.log_type === "fail" ? (r.uuid || "-") : `#${r.user_id}`) },
    {
      title: t("logs.source"), dataIndex: "client", width: 110,
      render: (v: string) => {
        const m: Record<string, [string, string]> = {
          "web-console": ["网页控制台", "blue"], webadmin: ["网页管理", "geekblue"],
          webclient: ["网页连接", "cyan"], app: ["客户端", "green"],
        };
        const [label, color] = m[v] || [v || "-", "default"];
        return <Tag color={color}>{label}</Tag>;
      },
    },
    { title: t("logs.deviceId"), dataIndex: "device_id", width: 110, render: (v: string) => v || <span style={{ color: "#999" }}>-</span> },
    {
      title: "UUID", dataIndex: "uuid", width: 150, ellipsis: true,
      render: (v: string) => {
        if (!v) return <span style={{ color: "#999" }}>-</span>;
        let s = v;
        try { const d = atob(v); if (d && /^[0-9a-f][0-9a-f-]{28,}$/i.test(d)) s = d; } catch {}
        return <span title={v}>{s}</span>;
      },
    },
    { title: t("logs.ip"), dataIndex: "ip", sorter: __S("ip"), width: 130 },
    {
      title: t("logs.type"), dataIndex: "log_type", width: 100,
      render: (v: string) => v === "fail" ? <Tag color="red">登录失败</Tag> : v === "account" ? "账号登录" : v === "oauth" ? "OAuth" : v || "-",
    },
    { title: t("common.platform"), dataIndex: "platform", width: 100, render: (v: string) => ({ windows: "Windows", macos: "macOS", linux: "Linux", android: "Android", ios: "iPhone/iPad", web: "Web 浏览器", unknown: "未知" } as any)[v] || v || "-" },
    { title: t("common.time"), dataIndex: "created_at", sorter: __S("created_at"), width: 160, render: (v: string) => v?.replace("T", " ").slice(0, 19) },
    {
      title: t("common.actions"), width: 80,
      render: (_: any, r: any) => (
        <Popconfirm title={t("common.deleteConfirm")} onConfirm={async () => {
          try { await api.loginLogDelete(r.id); message.success(t("common.deleted")); load(tab); }
          catch (e: any) { message.error(e.message); }
        }}>
          <Button size="small" danger>{t("common.delete")}</Button>
        </Popconfirm>
      ),
    },
  ];

  return (
    <div>
      <Card size="small" title={t("logs.title")} extra={<Button icon={<ReloadOutlined />} onClick={() => load()} />}>
        <Tabs activeKey={tab} onChange={(k) => { setTab(k); const url = `/admin/logs/${k === "conn" ? "connection" : k}`; navigate(url); }}
          items={[
            { key: "conn", label: t("logs.connection") },
            { key: "file", label: t("logs.file") },
            { key: "alarm", label: t("logs.alarm") },
            { key: "console", label: t("logs.console") },
            { key: "login", label: t("logs.login") },
          ]} />
        {tab === "conn" && (
          <Space style={{ marginBottom: 8 }}>
            <Select
              style={{ width: 140 }}
              value={riskFilter}
              onChange={(v) => { setRiskFilter(v); }}
              options={[
                { value: "", label: t("logs.riskAll") },
                { value: "0", label: t("logs.riskNormal") },
                { value: "1", label: t("logs.riskSuspect") },
                { value: "2", label: t("logs.riskHigh") },
              ]}
            />
          </Space>
        )}
        {tab === "conn" && <Table columns={connColumns as any} dataSource={list} rowKey="id" size="small" loading={loading} pagination={{ pageSize: 20, showTotal: (t) => `共 ${t} 条` }} />}
        {tab === "file" && <Table columns={fileColumns as any} dataSource={list} rowKey="id" size="small" loading={loading} pagination={{ pageSize: 20, showTotal: (t) => `共 ${t} 条` }} />}
        {tab === "alarm" && <Table columns={connColumns as any} dataSource={list} rowKey="id" size="small" loading={loading} pagination={{ pageSize: 20, showTotal: (t) => `共 ${t} 条` }} />}
        {tab === "console" && <Table columns={consoleColumns as any} dataSource={list} rowKey={(r: any) => `${r.src}-${r.id}`} size="small" loading={loading} pagination={{ pageSize: 20, showTotal: (t) => `共 ${t} 条` }} />}
        {tab === "login" && <Table columns={logColumns as any} dataSource={list} rowKey="id" size="small" loading={loading} pagination={{ pageSize: 20, showTotal: (t) => `共 ${t} 条` }} />}
      </Card>

      <Modal
        title={t("logs.remarkBtn")}
        open={remarkOpen}
        onOk={onSaveRemark}
        onCancel={() => setRemarkOpen(false)}
        okText={t("common.confirm")}
        cancelText={t("common.cancel")}
      >
        <Input.TextArea rows={3} value={remarkVal} onChange={(e) => setRemarkVal(e.target.value)} />
      </Modal>
    </div>
  );
}
