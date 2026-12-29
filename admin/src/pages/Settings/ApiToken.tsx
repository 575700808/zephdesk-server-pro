import React, { useEffect, useState } from "react";
import {
  Card, Table, Button, Space, Typography, Modal, Form, Input, InputNumber,
  Tag, message, Popconfirm, Alert, Typography as T,
} from "antd";
import { PlusOutlined, ReloadOutlined, CopyOutlined } from "@ant-design/icons";
import { api } from "@/services/api";
import { useI18n } from "@/i18n";

const __S = (k: string) => (a: any, b: any) => String(a[k] ?? "").localeCompare(String(b[k] ?? ""));
const __N = (k: string) => (a: any, b: any) => (Number(a[k] || 0)) - (Number(b[k] || 0));
const __B = (k: string) => (a: any, b: any) => (a[k] ? 1 : 0) - (b[k] ? 1 : 0);
const { Title, Text } = Typography;

export default function ApiToken() {
  const { t } = useI18n();
  const [rows, setRows] = useState<any[]>([]);
  const [total, setTotal] = useState(0);
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(10);
  const [loading, setLoading] = useState(false);
  const [open, setOpen] = useState(false);
  const [form] = Form.useForm();
  const [created, setCreated] = useState<string>("");

  const load = async (p = page, s = pageSize) => {
    setLoading(true);
    try {
      const data = await api.apiTokens({ page: 1, page_size: 1000 });
      setRows(data.list || []);
      setTotal((data.list || []).length);
    } catch (e: any) { message.error(e.message); }
    finally { setLoading(false); }
  };

  useEffect(() => { load(1, pageSize); }, []);

  const onCreate = async () => {
    const v = await form.validateFields();
    try {
      const d = await api.apiTokenCreate({
        name: v.name,
        expires_days: v.expires_days || 0,
        scopes: ["admin"],
      });
      setCreated(d.token || "");
      setOpen(false);
      form.resetFields();
      message.success(t("apitoken.created"));
      load(1, pageSize);
    } catch (e: any) { message.error(e.message); }
  };

  const onDelete = async (id: number) => {
    try {
      await api.apiTokenDelete(id);
      message.success(t("apitoken.deleted"));
      load();
    } catch (e: any) { message.error(e.message); }
  };

  const onToggle = async (id: number) => {
    try {
      await api.apiTokenToggle(id);
      message.success(t("common.success"));
      load();
    } catch (e: any) { message.error(e.message); }
  };

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(created);
      message.success(t("apitoken.copied"));
    } catch { message.warning(t("apitoken.copyFailed")); }
  };

  const columns = [
    { title: t("apitoken.name"), dataIndex: "name", sorter: __S("name") },
    { title: t("apitoken.prefix"), dataIndex: "token_prefix", sorter: __S("token_prefix"), render: (v: string) => <code>{v}…</code> },
    {
      title: t("apitoken.enabled"), dataIndex: "enabled", sorter: __B("enabled"),
      render: (v: boolean) => <Tag color={v ? "success" : "default"}>{v ? t("settings.enabled") : t("common.disabled")}</Tag>,
    },
    {
      title: t("apitoken.expires"), dataIndex: "expires_at", sorter: __N("expires_at"),
      render: (v: number) => (v > 0 ? new Date(v * 1000).toLocaleString() : t("apitoken.never")),
    },
    {
      title: t("apitoken.lastUsed"), dataIndex: "last_used_at", sorter: __N("last_used_at"),
      render: (v: number) => (v > 0 ? new Date(v * 1000).toLocaleString() : "-"),
    },
    {
      title: t("common.action"),
      render: (_: any, r: any) => (
        <Space>
          <Button size="small" onClick={() => onToggle(r.id)}>
            {r.enabled ? t("common.disabled") : t("settings.enabled")}
          </Button>
          <Popconfirm title={t("apitoken.deleteConfirm")} onConfirm={() => onDelete(r.id)}>
            <Button size="small" danger>{t("common.delete")}</Button>
          </Popconfirm>
        </Space>
      ),
    },
  ];

  return (
    <div>
      <Title level={4} style={{ margin: "0 0 16px" }}>{t("apitoken.title")}</Title>
      <Card
        size="small"
        extra={
          <Space>
            <Button icon={<ReloadOutlined />} onClick={() => load()} loading={loading}>{t("common.refresh")}</Button>
            <Button type="primary" icon={<PlusOutlined />} onClick={() => { setOpen(true); form.resetFields(); }}>
              {t("apitoken.create")}
            </Button>
          </Space>
        }
      >
        <Table
          rowKey="id"
          size="small"
          loading={loading}
          columns={columns}
          dataSource={rows}
          pagination={{
            current: page, pageSize, total,
            showSizeChanger: true,
            onChange: (p, s) => { setPage(p); setPageSize(s); load(p, s); },
          }}
        />
      </Card>

      <Modal
        title={t("apitoken.create")}
        open={open}
        onOk={onCreate}
        onCancel={() => setOpen(false)}
        okText={t("common.confirm")}
        cancelText={t("common.cancel")}
        destroyOnHidden
      >
        <Form form={form} layout="vertical">
          <Form.Item name="name" label={t("apitoken.name")} rules={[{ required: true, message: t("apitoken.nameRequired") }]}>
            <Input placeholder="ci-deploy" maxLength={128} />
          </Form.Item>
          <Form.Item name="expires_days" label={t("apitoken.expiresDays")} initialValue={0}>
            <InputNumber min={0} max={3650} style={{ width: "100%" }} />
          </Form.Item>
          <Text type="secondary">{t("apitoken.expiresHint")}</Text>
        </Form>
      </Modal>

      <Modal
        title={t("apitoken.createdTitle")}
        open={!!created}
        onCancel={() => setCreated("")}
        onOk={() => setCreated("")}
        okText={t("common.confirm")}
        cancelText={t("common.cancel")}
      >
        <Alert type="warning" showIcon message={t("apitoken.onlyOnce")} style={{ marginBottom: 12 }} />
        <Space direction="vertical" style={{ width: "100%" }}>
          <Input.TextArea value={created} readOnly rows={3} />
          <Button icon={<CopyOutlined />} onClick={copy}>{t("apitoken.copy")}</Button>
        </Space>
      </Modal>
    </div>
  );
}
