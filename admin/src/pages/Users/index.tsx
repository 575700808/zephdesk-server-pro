import React, { useEffect, useState, useCallback } from "react";
import { Card, Table, Tag, Button, Space, Input, message, Popconfirm, Modal, Form, Switch, Select } from "antd";
import { PlusOutlined, ReloadOutlined } from "@ant-design/icons";
import { api } from "@/services/api";
import { useI18n } from "@/i18n";

const __S = (k: string) => (a: any, b: any) => String(a[k] ?? "").localeCompare(String(b[k] ?? ""));
const __N = (k: string) => (a: any, b: any) => (Number(a[k] || 0)) - (Number(b[k] || 0));
const __B = (k: string) => (a: any, b: any) => (a[k] ? 1 : 0) - (b[k] ? 1 : 0);
export default function Users() {
  const { t } = useI18n();
  const [list, setList] = useState<any[]>([]);
  const [total, setTotal] = useState(0);
  const [loading, setLoading] = useState(false);
  const [open, setOpen] = useState(false);
  const [editing, setEditing] = useState<any>(null);
  const [form] = Form.useForm();

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const res = await api.users({ page: 1, page_size: 100 });
      setList(res.list || []);
      setTotal(res.total || 0);
    } catch (e: any) { message.error(e.message); }
    finally { setLoading(false); }
  }, []);

  useEffect(() => { load(); }, [load]);

  // 角色 / 组织 下拉数据
  const [roles, setRoles] = useState<any[]>([]);
  const [companies, setCompanies] = useState<any[]>([]);
  const [depts, setDepts] = useState<any[]>([]);
  const [locs, setLocs] = useState<any[]>([]);
  useEffect(() => {
    fetch("/api/admin/role/list?page=1&page_size=100", { headers: { Authorization: `Bearer ${localStorage.getItem("rd-token") || ""}` } })
      .then(r => r.json()).then(res => { if (res.code === 0) setRoles(res.data.list || []); }).catch(() => {});
    fetch("/api/admin/company/list?page=1&page_size=100", { headers: { Authorization: `Bearer ${localStorage.getItem("rd-token") || ""}` } })
      .then(r => r.json()).then(res => { if (res.code === 0) setCompanies(res.data.list || []); }).catch(() => {});
    fetch("/api/admin/department/list?page=1&page_size=100", { headers: { Authorization: `Bearer ${localStorage.getItem("rd-token") || ""}` } })
      .then(r => r.json()).then(res => { if (res.code === 0) setDepts(res.data.list || []); }).catch(() => {});
    fetch("/api/admin/location/list?page=1&page_size=100", { headers: { Authorization: `Bearer ${localStorage.getItem("rd-token") || ""}` } })
      .then(r => r.json()).then(res => { if (res.code === 0) setLocs(res.data.list || []); }).catch(() => {});
  }, []);

  const openCreate = () => { setEditing(null); form.resetFields(); setOpen(true); };
  const openEdit = (r: any) => { setEditing(r); form.setFieldsValue({ ...r, password: "" }); setOpen(true); };

  const submit = async () => {
    try {
      const v = await form.validateFields();
      if (editing) await api.userUpdate({ ...v, id: editing.id });
      else await api.userCreate(v);
      message.success(t("common.saved"));
      setOpen(false); load();
    } catch (e: any) { message.error(e.message); }
  };

  const columns = [
    { title: t("common.id"), dataIndex: "id", width: 70, sorter: (a: any, b: any) => a.id - b.id },
    { title: t("users.username"), dataIndex: "username", sorter: (a: any, b: any) => String(a.username || "").localeCompare(String(b.username || "")) },
    { title: t("users.email"), dataIndex: "email", sorter: (a: any, b: any) => String(a.email || "").localeCompare(String(b.email || "")) },
    { title: t("users.nickname"), dataIndex: "nickname", sorter: (a: any, b: any) => String(a.nickname || "").localeCompare(String(b.nickname || "")) },
    {
      title: t("users.isAdmin"), dataIndex: "is_admin", width: 90,
      render: (v: boolean) => <Tag color={v ? "blue" : "default"}>{v ? t("common.yes") : t("common.no")}</Tag>,
    },
    {
      title: t("common.status"), dataIndex: "status", width: 90, sorter: (a: any, b: any) => String(a.status || "").localeCompare(String(b.status || "")),
      render: (v: number) => <Tag color={v === 1 ? "success" : "red"}>{v === 1 ? t("common.enabled") : t("common.disabled")}</Tag>,
    },
    { title: t("common.remark"), dataIndex: "remark", sorter: (a: any, b: any) => String(a.remark || "").localeCompare(String(b.remark || "")) },
    {
      title: t("common.actions"), key: "action", width: 150,
      render: (_: any, r: any) => (
        <Space size={8}>
          <a onClick={() => openEdit(r)}>{t("common.edit")}</a>
          <Popconfirm title={t("common.deleteConfirm")} onConfirm={async () => { await api.userDelete(r.id); message.success(t("common.deleted")); load(); }}>
            <a style={{ color: "#ff4d4f" }}>{t("common.delete")}</a>
          </Popconfirm>
        </Space>
      ),
    },
  ];

  return (
    <div>
      <Card size="small" title={t("users.title")}
        extra={<Space><Button icon={<ReloadOutlined />} onClick={load} /><Button type="primary" icon={<PlusOutlined />} onClick={openCreate}>{t("common.add")}</Button></Space>}>
        <Table columns={columns} dataSource={list} rowKey="id" size="small" loading={loading} pagination={{ pageSize: 20, showTotal: (t) => `共 ${t} 条` }} />
      </Card>

      <Modal title={editing ? t("users.editUser") : t("users.newUser")} open={open} onCancel={() => setOpen(false)} onOk={submit}>
        <Form form={form} layout="vertical">
          <Form.Item name="username" label={t("users.username")} rules={[{ required: true }]}><Input /></Form.Item>
          {!editing && <Form.Item name="password" label={t("users.password")} rules={[{ required: true }]}><Input.Password /></Form.Item>}
          <Form.Item name="nickname" label={t("users.nickname")}><Input /></Form.Item>
          <Form.Item name="email" label={t("users.email")}><Input /></Form.Item>
          <Form.Item name="is_admin" label={t("users.isAdmin")} valuePropName="checked"><Switch /></Form.Item>
          <Form.Item name="role_id" label="角色">
            <Select allowClear placeholder="默认角色" options={roles.map((r: any) => ({ value: r.id, label: r.name }))} />
          </Form.Item>
          <Form.Item name="company_id" label="公司">
            <Select allowClear placeholder="无" options={companies.map((c: any) => ({ value: c.id, label: c.name }))} />
          </Form.Item>
          <Form.Item name="department_id" label="部门">
            <Select allowClear placeholder="无" options={depts.map((d: any) => ({ value: d.id, label: d.name }))} />
          </Form.Item>
          <Form.Item name="location_id" label="位置">
            <Select allowClear placeholder="无" options={locs.map((l: any) => ({ value: l.id, label: l.name }))} />
          </Form.Item>
          <Form.Item name="status" label={t("common.status")} initialValue={1}>
            <Select options={[{ value: 1, label: t("common.enabled") }, { value: 2, label: t("common.disabled") }]} />
          </Form.Item>
          <Form.Item name="remark" label={t("common.remark")}><Input /></Form.Item>
        </Form>
      </Modal>
    </div>
  );
}
