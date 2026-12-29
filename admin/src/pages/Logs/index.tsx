import React, { useEffect, useState, useCallback } from "react";
import { Card, Table, Tag, Button, Space, Tabs, message, Popconfirm, Input, Modal, Select } from "antd";
import { ReloadOutlined } from "@ant-design/icons";
import { api } from "@/services/api";
import { useLocation, useNavigate } from "@umijs/max";
import { useI18n } from "@/i18n";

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
      if (which === "conn") res = await api.auditConn({ page: 1, page_size: 50, risk_level: riskFilter === "" ? undefined : riskFilter });
      else if (which === "file") res = await api.auditFile({ page: 1, page_size: 50 });
      else if (which === "alarm") res = await api.auditConn({ page: 1, page_size: 50, risk_level: 1 });
      else if (which === "console") res = await api.auditConsole({ page: 1, page_size: 50 });
      else res = await api.loginLogs({ page: 1, page_size: 50 });
      setList(res.list || []);
      setTotal(res.total || 0);
    } catch (e: any) { message.error(e.message); }
    finally { setLoading(false); }
  }, [tab]);

  useEffect(() => { setTab(tabFromPath()); }, [location.pathname]);
  useEffect(() => { load(tab); }, [tab, load]);

  const connColumns: any[] = [
    { title: t("common.id"), dataIndex: "id", width: 70 },
    { title: t("logs.action"), dataIndex: "action", width: 80 },
    { title: t("logs.peer"), dataIndex: "peer_id" },
    { title: t("logs.fromPeer"), dataIndex: "from_peer" },
    { title: t("logs.fromName"), dataIndex: "from_name" },
    { title: t("logs.ip"), dataIndex: "ip" },
    { title: t("common.type"), dataIndex: "type", width: 70 },
    { title: t("logs.session"), dataIndex: "session_id" },
    {
      title: t("logs.risk"), dataIndex: "risk_level", width: 90,
      render: (v: number) => (v ? <Tag color={v >= 2 ? "red" : "orange"}>{v >= 2 ? t("logs.riskHigh") : t("logs.riskSuspect")}</Tag> : <Tag color="green">{t("logs.riskNormal")}</Tag>),
    },
    { title: t("logs.remark"), dataIndex: "remark", ellipsis: true },
    { title: t("common.time"), dataIndex: "created_at", render: (v: string) => v?.replace("T", " ").slice(0, 19) },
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
    { title: t("common.user"), dataIndex: "user_id", width: 80 },
    { title: t("logs.action"), dataIndex: "action", width: 110 },
    { title: t("logs.detail"), dataIndex: "detail", ellipsis: true },
    { title: t("logs.ip"), dataIndex: "ip" },
    { title: t("common.time"), dataIndex: "created_at", render: (v: string) => v?.replace("T", " ").slice(0, 19) },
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
    { title: t("common.id"), dataIndex: "id", width: 70 },
    { title: t("logs.fromPeer"), dataIndex: "from_peer" },
    { title: "Info", dataIndex: "info", ellipsis: true },
    { title: "文件", dataIndex: "is_file", width: 70, render: (v: boolean) => v ? "是" : "否" },
    { title: t("common.time"), dataIndex: "created_at", render: (v: string) => v?.replace("T", " ").slice(0, 19) },
  ];

  const logColumns = [
    { title: t("common.id"), dataIndex: "id", width: 70 },
    { title: t("common.user"), dataIndex: "user_id", width: 80 },
    { title: t("logs.client"), dataIndex: "client", width: 100 },
    { title: t("logs.ip"), dataIndex: "ip" },
    { title: t("logs.type"), dataIndex: "log_type", width: 90 },
    { title: t("common.platform"), dataIndex: "platform" },
    { title: t("common.time"), dataIndex: "created_at", render: (v: string) => v?.replace("T", " ").slice(0, 19) },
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
        {tab === "console" && <Table columns={consoleColumns as any} dataSource={list} rowKey="id" size="small" loading={loading} pagination={{ pageSize: 20, showTotal: (t) => `共 ${t} 条` }} />}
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
