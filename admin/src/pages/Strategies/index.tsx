import React, { useEffect, useState } from "react";
import {
  Card, Table, Button, Space, Typography, Modal, Form, Input, message, Popconfirm,
} from "antd";
import { PlusOutlined, ReloadOutlined } from "@ant-design/icons";
import { api } from "@/services/api";
import { useI18n } from "@/i18n";

const __S = (k: string) => (a: any, b: any) => String(a[k] ?? "").localeCompare(String(b[k] ?? ""));
const __N = (k: string) => (a: any, b: any) => (Number(a[k] || 0)) - (Number(b[k] || 0));
const __B = (k: string) => (a: any, b: any) => (a[k] ? 1 : 0) - (b[k] ? 1 : 0);
const { Title } = Typography;

export default function Strategies() {
  const { t } = useI18n();
  const [rows, setRows] = useState<any[]>([]);
  const [loading, setLoading] = useState(false);
  const [open, setOpen] = useState(false);
  const [form] = Form.useForm();
  const [editing, setEditing] = useState<any>(null);
  const [bindOpen, setBindOpen] = useState(false);
  const [bindStrategy, setBindStrategy] = useState<any>(null);
  const [bindings, setBindings] = useState<any[]>([]);
  const [bindForm] = Form.useForm();

  const load = async () => {
    setLoading(true);
    try {
      const d = await api.strategies({ page: 1, page_size: 100 });
      setRows(d.list || []);
    } catch (e: any) { message.error(e.message); }
    finally { setLoading(false); }
  };
  useEffect(() => { load(); }, []);

  const openEdit = (r?: any) => {
    setEditing(r || null);
    form.setFieldsValue(r ? { name: r.name, content: r.content, remark: r.remark } : { name: "", content: "{}", remark: "" });
    setOpen(true);
  };

  const onSave = async () => {
    const v = await form.validateFields();
    try {
      if (editing) await api.strategyUpdate({ id: editing.id, ...v });
      else await api.strategyCreate(v);
      message.success(t("common.success"));
      setOpen(false);
      load();
    } catch (e: any) { message.error(e.message); }
  };

  const onDelete = async (id: number) => {
    try { await api.strategyDelete(id); message.success(t("common.success")); load(); }
    catch (e: any) { message.error(e.message); }
  };

  const openBind = async (r: any) => {
    setBindStrategy(r);
    setBindOpen(true);
    try {
      const d = await api.strategyBindings({ strategy_id: r.id });
      setBindings(d || []);
    } catch (e: any) { message.error(e.message); }
  };

  const onBind = async () => {
    const v = await bindForm.validateFields();
    try {
      await api.strategyBind({
        strategy_id: bindStrategy.id,
        peer_id: v.peer_id || "",
        user_id: Number(v.user_id || 0),
        device_group_id: Number(v.device_group_id || 0),
      });
      message.success(t("common.success"));
      bindForm.resetFields();
      const d = await api.strategyBindings({ strategy_id: bindStrategy.id });
      setBindings(d || []);
    } catch (e: any) { message.error(e.message); }
  };

  const onUnbind = async (id: number) => {
    try {
      await api.strategyUnbind(id);
      message.success(t("common.success"));
      const d = await api.strategyBindings({ strategy_id: bindStrategy.id });
      setBindings(d || []);
    } catch (e: any) { message.error(e.message); }
  };

  const columns = [
    { title: "ID", dataIndex: "id", sorter: __N("id"), width: 60 },
    { title: t("strategy.name"), dataIndex: "name", sorter: __S("name") },
    { title: t("strategy.content"), dataIndex: "content", sorter: __S("content"), ellipsis: true, render: (v: string) => <code style={{ fontSize: 12 }}>{v}</code> },
    { title: t("strategy.remark"), dataIndex: "remark", sorter: __S("remark"), width: 140 },
    {
      title: t("common.action"), width: 200,
      render: (_: any, r: any) => (
        <Space>
          <Button size="small" onClick={() => openEdit(r)}>{t("common.edit")}</Button>
          <Button size="small" onClick={() => openBind(r)}>{t("strategy.bind")}</Button>
          <Popconfirm title={t("common.deleteConfirm")} onConfirm={() => onDelete(r.id)}>
            <Button size="small" danger>{t("common.delete")}</Button>
          </Popconfirm>
        </Space>
      ),
    },
  ];

  return (
    <div>
      <Title level={4} style={{ margin: "0 0 16px" }}>{t("strategy.title")}</Title>
      <Card
        size="small"
        extra={
          <Space>
            <Button icon={<ReloadOutlined />} onClick={load} loading={loading}>{t("common.refresh")}</Button>
            <Button type="primary" icon={<PlusOutlined />} onClick={() => openEdit()}>{t("strategy.create")}</Button>
          </Space>
        }
      >
        <Table rowKey="id" size="small" loading={loading} columns={columns} dataSource={rows} pagination={{ pageSize: 20 }} />
      </Card>

      <Modal
        title={editing ? t("strategy.editTitle") : t("strategy.create")}
        open={open} onOk={onSave} onCancel={() => setOpen(false)}
        okText={t("common.confirm")} cancelText={t("common.cancel")}
        width={640} destroyOnHidden
      >
        <Form form={form} layout="vertical">
          <Form.Item name="name" label={t("strategy.name")} rules={[{ required: true, message: t("strategy.nameRequired") }]}>
            <Input maxLength={128} />
          </Form.Item>
          <Form.Item name="content" label={t("strategy.content")}>
            <Input.TextArea rows={8} placeholder='{"enable-audio": true, "approve-mode": "password"}' />
          </Form.Item>
          <Form.Item name="remark" label={t("strategy.remark")}>
            <Input maxLength={256} />
          </Form.Item>
        </Form>
      </Modal>

      <Modal
        title={`${t("strategy.bind")} - ${bindStrategy?.name || ""}`}
        open={bindOpen} onCancel={() => setBindOpen(false)} footer={null} width={640}
      >
        <Form form={bindForm} layout="inline" style={{ marginBottom: 12 }}>
          <Form.Item name="peer_id"><Input placeholder="peer_id" style={{ width: 150 }} /></Form.Item>
          <Form.Item name="user_id"><Input placeholder="user_id" style={{ width: 110 }} /></Form.Item>
          <Form.Item name="device_group_id"><Input placeholder="device_group_id" style={{ width: 150 }} /></Form.Item>
          <Form.Item><Button type="primary" onClick={onBind}>{t("strategy.bind")}</Button></Form.Item>
        </Form>
        <Table
          rowKey="id" size="small" pagination={false} dataSource={bindings}
          columns={[
            { title: "ID", dataIndex: "id", sorter: __N("id"), width: 60 },
            { title: "peer_id", dataIndex: "peer_id", sorter: __S("peer_id") },
            { title: "user_id", dataIndex: "user_id", sorter: __S("user_id"), width: 80 },
            { title: "device_group_id", dataIndex: "device_group_id", sorter: __S("device_group_id"), width: 110 },
            {
              title: t("common.action"),
              render: (_: any, r: any) => (
                <Popconfirm title={t("strategy.unbindConfirm")} onConfirm={() => onUnbind(r.id)}>
                  <Button size="small" danger>{t("strategy.unbind")}</Button>
                </Popconfirm>
              ),
            },
          ]}
        />
      </Modal>
    </div>
  );
}
