import React, { useEffect, useState, useCallback } from "react";
import { Card, Table, Tag, Button, Space, message, Popconfirm, Modal, Form, Input, Segmented, Select } from "antd";
import { PlusOutlined, ReloadOutlined } from "@ant-design/icons";
import { api } from "@/services/api";
import { useI18n } from "@/i18n";

const __S = (k: string) => (a: any, b: any) => String(a[k] ?? "").localeCompare(String(b[k] ?? ""));
const __N = (k: string) => (a: any, b: any) => (Number(a[k] || 0)) - (Number(b[k] || 0));
const __B = (k: string) => (a: any, b: any) => (a[k] ? 1 : 0) - (b[k] ? 1 : 0);
export default function Groups() {
  const { t } = useI18n();
  const [mode, setMode] = useState<"user" | "device">("user");
  const [list, setList] = useState<any[]>([]);
  const [loading, setLoading] = useState(false);
  const [open, setOpen] = useState(false);
  const [editing, setEditing] = useState<any>(null);
  const [form] = Form.useForm();

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const res = mode === "user" ? await api.groups({ page: 1, page_size: 100 }) : await api.deviceGroups({ page: 1, page_size: 100 });
      setList(res.list || []);
    } catch (e: any) { message.error(e.message); }
    finally { setLoading(false); }
  }, [mode]);

  useEffect(() => { load(); }, [load]);

  const submit = async () => {
    try {
      const v = await form.validateFields();
      if (mode === "user") {
        if (editing) await api.groupUpdate({ ...v, id: editing.id });
        else await api.groupCreate(v);
      } else {
        if (editing) await api.deviceGroupUpdate({ ...v, id: editing.id });
        else await api.deviceGroupCreate(v);
      }
      message.success(t("common.saved"));
      setOpen(false); load();
    } catch (e: any) { message.error(e.message); }
  };

  const columns = [
    { title: t("common.id"), dataIndex: "id", width: 70, sorter: (a: any, b: any) => a.id - b.id },
    { title: t("common.name"), dataIndex: "name", sorter: (a: any, b: any) => String(a.name || "").localeCompare(String(b.name || "")) },
    ...(mode === "user" ? [{ title: t("common.type"), dataIndex: "type", width: 100, render: (v: number) => <Tag>{v === 2 ? t("groups.shared") : t("groups.default")}</Tag> }] : []),
    {
      title: t("common.actions"), key: "action", width: 150,
      render: (_: any, r: any) => (
        <Space size={8}>
          <a onClick={() => { setEditing(r); form.setFieldsValue(r); setOpen(true); }}>{t("common.edit")}</a>
          <Popconfirm title={t("common.deleteConfirm")} onConfirm={async () => { mode === "user" ? await api.groupDelete(r.id) : await api.deviceGroupDelete(r.id); message.success(t("common.deleted")); load(); }}>
            <a style={{ color: "#ff4d4f" }}>{t("common.delete")}</a>
          </Popconfirm>
        </Space>
      ),
    },
  ];

  return (
    <div>
      <Card size="small" title={t("groups.title")}
        extra={<Space>
          <Segmented value={mode} onChange={(v) => setMode(v as any)} options={[{ value: "user", label: t("groups.userGroups") }, { value: "device", label: t("groups.deviceGroups") }]} />
          <Button icon={<ReloadOutlined />} onClick={load} />
          <Button type="primary" icon={<PlusOutlined />} onClick={() => { setEditing(null); form.resetFields(); setOpen(true); }}>{t("common.add")}</Button>
        </Space>}>
        <Table columns={columns as any} dataSource={list} rowKey="id" size="small" loading={loading} pagination={{ pageSize: 20 }} />
      </Card>

      <Modal title={editing ? t("common.edit") : t("common.add")} open={open} onCancel={() => setOpen(false)} onOk={submit}>
        <Form form={form} layout="vertical">
          <Form.Item name="name" label={t("common.name")} rules={[{ required: true }]}><Input /></Form.Item>
          {mode === "user" && <Form.Item name="type" label={t("common.type")} initialValue={1}><Select options={[{ value: 1, label: t("groups.default") }, { value: 2, label: t("groups.shared") }]} /></Form.Item>}
        </Form>
      </Modal>
    </div>
  );
}
