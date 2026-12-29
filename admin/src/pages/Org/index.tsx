import React, { useEffect, useState, useCallback } from "react";
import { Card, Table, Button, Space, message, Popconfirm, Modal, Form, Input, Select, Tag, Tabs } from "antd";
import { PlusOutlined, ReloadOutlined } from "@ant-design/icons";

const __S = (k: string) => (a: any, b: any) => String(a[k] ?? "").localeCompare(String(b[k] ?? ""));
const __N = (k: string) => (a: any, b: any) => (Number(a[k] || 0)) - (Number(b[k] || 0));
const __B = (k: string) => (a: any, b: any) => (a[k] ? 1 : 0) - (b[k] ? 1 : 0);
const authHeaders = () => ({ Authorization: `Bearer ${localStorage.getItem("rd-token") || ""}` });
const apiCall = (path: string, opts: any = {}) =>
  fetch(path, { method: opts.method || "GET", headers: { "Content-Type": "application/json", ...authHeaders() }, body: opts.body ? JSON.stringify(opts.body) : undefined }).then(r => r.json());

type TabKey = "company" | "department" | "location";

export default function OrgPage() {
  const [tab, setTab] = useState<TabKey>("company");
  const [list, setList] = useState<any[]>([]);
  const [loading, setLoading] = useState(false);
  const [open, setOpen] = useState(false);
  const [editing, setEditing] = useState<any>(null);
  const [companies, setCompanies] = useState<any[]>([]);
  const [form] = Form.useForm();

  const pathMap: Record<TabKey, string> = { company: "company", department: "department", location: "location" };

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const res = await apiCall(`/api/admin/${pathMap[tab]}/list?page=1&page_size=100`);
      if (res.code === 0) setList(res.data.list || []);
    } catch (e: any) { message.error(e.message); }
    finally { setLoading(false); }
  }, [tab]);

  useEffect(() => { load(); }, [load]);
  useEffect(() => {
    apiCall("/api/admin/company/list?page=1&page_size=100").then(r => { if (r.code === 0) setCompanies(r.data.list || []); }).catch(() => {});
  }, []);

  const openCreate = () => { setEditing(null); form.resetFields(); setOpen(true); };
  const openEdit = (r: any) => { setEditing(r); form.setFieldsValue(r); setOpen(true); };

  const submit = async () => {
    try {
      const v = await form.validateFields();
      const res = editing
        ? await apiCall(`/api/admin/${pathMap[tab]}/update`, { method: "POST", body: { ...v, id: editing.id } })
        : await apiCall(`/api/admin/${pathMap[tab]}/create`, { method: "POST", body: v });
      if (res.code === 0) { message.success("已保存"); setOpen(false); load(); }
      else message.error(res.message || "保存失败");
    } catch (e: any) { message.error(e.message); }
  };

  const columns: any[] = [
    { title: "ID", dataIndex: "id", sorter: __N("id"), width: 70 },
    { title: "名称", dataIndex: "name", sorter: __S("name") },
    ...(tab !== "location" ? [{ title: "上级", dataIndex: "parent_id", sorter: __N("parent_id"), width: 100, render: (v: number) => v ? <Tag>#{v}</Tag> : "-" }] : []),
    ...(tab !== "company" ? [{ title: "公司", dataIndex: "company_id", sorter: __N("company_id"), width: 100, render: (v: number) => v ? <Tag>#{v}</Tag> : "-" }] : []),
    { title: "操作", key: "action", width: 150, render: (_: any, r: any) => (
      <Space size={8}>
        <a onClick={() => openEdit(r)}>编辑</a>
        <Popconfirm title="确认删除？" onConfirm={async () => {
          const res = await apiCall(`/api/admin/${pathMap[tab]}/delete`, { method: "POST", body: { id: r.id } });
          if (res.code === 0) { message.success("已删除"); load(); } else message.error(res.message || "删除失败");
        }}>
          <a style={{ color: "#ff4d4f" }}>删除</a>
        </Popconfirm>
      </Space>
    )},
  ];

  return (
    <div>
      <Card size="small" title="组织架构（公司 / 部门 / 位置）"
        extra={<Space><Button icon={<ReloadOutlined />} onClick={load} /><Button type="primary" icon={<PlusOutlined />} onClick={openCreate}>新增</Button></Space>}>
        <Tabs activeKey={tab} onChange={(k) => setTab(k as TabKey)} items={[
          { key: "company", label: "公司/分公司" },
          { key: "department", label: "部门" },
          { key: "location", label: "位置" },
        ]} />
        <Table columns={columns} dataSource={list} rowKey="id" size="small" loading={loading} pagination={false} />
      </Card>

      <Modal title={`${editing ? "编辑" : "新增"}${tab === "company" ? "公司" : tab === "department" ? "部门" : "位置"}`} open={open} onCancel={() => setOpen(false)} onOk={submit}>
        <Form form={form} layout="vertical">
          <Form.Item name="name" label="名称" rules={[{ required: true, message: "请输入名称" }]}><Input /></Form.Item>
          {tab !== "company" && (
            <Form.Item name="company_id" label="所属公司">
              <Select allowClear placeholder="选择公司" options={companies.map((c: any) => ({ value: c.id, label: c.name }))} />
            </Form.Item>
          )}
          {tab === "department" && (
            <Form.Item name="parent_id" label="上级部门">
              <Select allowClear placeholder="无（顶级）" options={list.filter((d: any) => d.id !== editing?.id).map((d: any) => ({ value: d.id, label: d.name }))} />
            </Form.Item>
          )}
          {tab === "company" && (
            <Form.Item name="parent_id" label="上级公司（分公司时填）">
              <Select allowClear placeholder="无（总公司）" options={list.filter((c: any) => c.id !== editing?.id).map((c: any) => ({ value: c.id, label: c.name }))} />
            </Form.Item>
          )}
        </Form>
      </Modal>
    </div>
  );
}
