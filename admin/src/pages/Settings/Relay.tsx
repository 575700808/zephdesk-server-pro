// P5-2a 中继管理：relay_servers CRUD
import React, { useEffect, useState, useCallback } from "react";
import { Card, Table, Button, Space, Input, InputNumber, Switch, Modal, Form, message, Popconfirm, Typography } from "antd";
import { PlusOutlined, ReloadOutlined } from "@ant-design/icons";
import { api } from "@/services/api";
import { useI18n } from "@/i18n";

const { Title } = Typography;

interface RelayServer {
  id: number;
  host: string;
  port: number;
  region: string;
  enabled: boolean;
  weight: number;
  remark: string;
  created_at?: string;
  updated_at?: string;
}

export default function RelaySettings() {
  const { t } = useI18n();
  const [rows, setRows] = useState<RelayServer[]>([]);
  const [loading, setLoading] = useState(false);
  const [open, setOpen] = useState(false);
  const [editing, setEditing] = useState<RelayServer | null>(null);
  const [form] = Form.useForm();

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const r: any = await api.relayServers();
      setRows(r?.list || []);
    } catch (e: any) {
      message.error(e.message || "加载失败");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { load(); }, [load]);

  const openCreate = () => {
    setEditing(null);
    form.resetFields();
    form.setFieldsValue({ port: 21117, weight: 100, enabled: true, region: "", remark: "" });
    setOpen(true);
  };

  const openEdit = (r: RelayServer) => {
    setEditing(r);
    form.setFieldsValue({ ...r });
    setOpen(true);
  };

  const submit = async () => {
    try {
      const v = await form.validateFields();
      const body = editing ? { ...v, id: editing.id } : v;
      await api.relayServerSave(body);
      message.success(t("common.saved"));
      setOpen(false);
      load();
    } catch (e: any) {
      if (e?.message && !e?.errorFields) message.error(e.message);
    }
  };

  const doDelete = async (id: number) => {
    try {
      await api.relayServerDelete(id);
      message.success(t("common.deleted"));
      load();
    } catch (e: any) { message.error(e.message); }
  };

  const columns = [
    { title: "ID", dataIndex: "id", width: 60 },
    { title: "Host", dataIndex: "host" },
    { title: "Port", dataIndex: "port", width: 90 },
    { title: "Region", dataIndex: "region", width: 120, render: (v: string) => v || "-" },
    { title: "Weight", dataIndex: "weight", width: 90 },
    {
      title: "Enabled", dataIndex: "enabled", width: 90,
      render: (v: boolean) => <Switch checked={v} disabled size="small" />,
    },
    { title: "Remark", dataIndex: "remark", ellipsis: true },
    {
      title: t("common.actions"), width: 150,
      render: (_: any, r: RelayServer) => (
        <Space size={8}>
          <a onClick={() => openEdit(r)}>{t("common.edit")}</a>
          <Popconfirm title="确认删除该中继？" onConfirm={() => doDelete(r.id)}>
            <a style={{ color: "#ff4d4f" }}>{t("common.delete")}</a>
          </Popconfirm>
        </Space>
      ),
    },
  ];

  return (
    <div>
      <Title level={4} style={{ margin: "0 0 16px" }}>中继管理</Title>
      <Card
        size="small"
        title="中继服务器（P5-2 多中继 + GeoIP）"
        extra={
          <Space>
            <Button icon={<ReloadOutlined />} onClick={load} loading={loading}>{t("common.refresh")}</Button>
            <Button type="primary" icon={<PlusOutlined />} onClick={openCreate}>{t("common.add")}</Button>
          </Space>
        }
      >
        <Table
          rowKey="id"
          size="small"
          loading={loading}
          columns={columns as any}
          dataSource={rows}
          pagination={false}
        />
        <div style={{ marginTop: 12, color: "#888", fontSize: 12 }}>
          说明：多中继用于按 GeoIP 选择最近的 relay（P5-2b/c 实现）。当前仅维护 relay_servers 列表。
        </div>
      </Card>

      <Modal
        title={editing ? "编辑中继" : "新增中继"}
        open={open}
        onCancel={() => setOpen(false)}
        onOk={submit}
        okText={t("common.save")}
        cancelText={t("common.cancel")}
      >
        <Form form={form} layout="vertical">
          <Form.Item name="host" label="Host" rules={[{ required: true, message: "请输入 host" }]}>
            <Input placeholder="relay.example.com" />
          </Form.Item>
          <Form.Item name="port" label="Port">
            <InputNumber min={1} max={65535} style={{ width: "100%" }} />
          </Form.Item>
          <Form.Item name="region" label="Region（GeoIP 区域标注）">
            <Input placeholder="如 cn / us / eu" />
          </Form.Item>
          <Form.Item name="weight" label="Weight">
            <InputNumber min={1} style={{ width: "100%" }} />
          </Form.Item>
          <Form.Item name="enabled" label="Enabled" valuePropName="checked">
            <Switch />
          </Form.Item>
          <Form.Item name="remark" label="备注">
            <Input />
          </Form.Item>
        </Form>
      </Modal>
    </div>
  );
}
