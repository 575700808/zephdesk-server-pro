import React, { useEffect, useState, useCallback } from "react";
import { Card, Table, Tag, Button, Space, message, Popconfirm, Modal, Form, Input, Checkbox, Divider, Typography } from "antd";
import { PlusOutlined, ReloadOutlined } from "@ant-design/icons";

const __S = (k: string) => (a: any, b: any) => String(a[k] ?? "").localeCompare(String(b[k] ?? ""));
const __N = (k: string) => (a: any, b: any) => (Number(a[k] || 0)) - (Number(b[k] || 0));
const __B = (k: string) => (a: any, b: any) => (a[k] ? 1 : 0) - (b[k] ? 1 : 0);
const { Text } = Typography;
const authHeaders = () => ({ Authorization: `Bearer ${localStorage.getItem("rd-token") || ""}` });
const apiCall = (path: string, opts: any = {}) =>
  fetch(path, { method: opts.method || "GET", headers: { "Content-Type": "application/json", ...authHeaders() }, body: opts.body ? JSON.stringify(opts.body) : undefined }).then(r => r.json());

const PERM_GROUPS: { title: string; keys: { key: string; label: string }[] }[] = [
  { title: "设备", keys: [
    { key: "devices.view", label: "查看全部设备" },
    { key: "devices.view.self", label: "查看自己的设备" },
    { key: "devices.create", label: "创建设备" },
    { key: "devices.edit", label: "编辑设备" },
    { key: "devices.delete", label: "删除设备" },
  ]},
  { title: "用户", keys: [
    { key: "users.view", label: "查看用户" },
    { key: "users.create", label: "创建用户" },
    { key: "users.edit", label: "编辑用户" },
    { key: "users.delete", label: "删除用户" },
  ]},
  { title: "分组", keys: [
    { key: "groups.view", label: "查看分组" },
    { key: "groups.manage", label: "管理分组" },
    { key: "device_groups.view", label: "查看设备分组" },
    { key: "device_groups.manage", label: "管理设备分组" },
  ]},
  { title: "系统", keys: [
    { key: "settings.manage", label: "设置管理（SMTP/OIDC/LDAP/策略/安全）" },
    { key: "logs.view", label: "查看日志" },
    { key: "apikey.manage", label: "管理 API Token" },
  ]},
  { title: "自助", keys: [
    { key: "self.password", label: "修改自己的密码" },
    { key: "self.2fa", label: "管理自己的 2FA" },
    { key: "self.profile", label: "修改自己的资料" },
  ]},
];

export default function RolesPage() {
  const [list, setList] = useState<any[]>([]);
  const [loading, setLoading] = useState(false);
  const [open, setOpen] = useState(false);
  const [editing, setEditing] = useState<any>(null);
  const [form] = Form.useForm();

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const res = await apiCall("/api/admin/role/list?page=1&page_size=100");
      if (res.code === 0) setList(res.data.list || []);
    } catch (e: any) { message.error(e.message); }
    finally { setLoading(false); }
  }, []);

  useEffect(() => { load(); }, [load]);

  const openCreate = () => { setEditing(null); form.resetFields(); setOpen(true); };
  const openEdit = (r: any) => {
    setEditing(r);
    const perms: string[] = [];
    Object.entries(r.permissions || {}).forEach(([k, v]) => { if (v) perms.push(k); });
    form.setFieldsValue({ name: r.name, perms });
    setOpen(true);
  };

  const submit = async () => {
    try {
      const v = await form.validateFields();
      const permsObj: Record<string, boolean> = {};
      (v.perms || []).forEach((k: string) => { permsObj[k] = true; });
      const res = editing
        ? await apiCall("/api/admin/role/update", { method: "POST", body: { id: editing.id, name: v.name, permissions: permsObj } })
        : await apiCall("/api/admin/role/create", { method: "POST", body: { name: v.name, permissions: permsObj } });
      if (res.code === 0) { message.success("已保存"); setOpen(false); load(); }
      else message.error(res.message || "保存失败");
    } catch (e: any) { message.error(e.message); }
  };

  const columns = [
    { title: "ID", dataIndex: "id", sorter: __N("id"), width: 70 },
    { title: "角色名", dataIndex: "name", sorter: __S("name") },
    { title: "类型", dataIndex: "is_system", sorter: __B("is_system"), width: 100, render: (v: boolean) => <Tag color={v ? "blue" : "default"}>{v ? "内置" : "自定义"}</Tag> },
    { title: "权限位", dataIndex: "permissions", render: (p: any) => {
      const keys = Object.entries(p || {}).filter(([, v]) => v).map(([k]) => k);
      return <Space wrap>{keys.slice(0, 6).map(k => <Tag key={k}>{k}</Tag>)}{keys.length > 6 && <Tag>+{keys.length - 6}</Tag>}</Space>;
    }},
    { title: "操作", key: "action", width: 150, render: (_: any, r: any) => (
      <Space size={8}>
        <a onClick={() => openEdit(r)}>编辑</a>
        {!r.is_system && (
          <Popconfirm title="确认删除？" onConfirm={async () => {
            const res = await apiCall("/api/admin/role/delete", { method: "POST", body: { id: r.id } });
            if (res.code === 0) { message.success("已删除"); load(); } else message.error(res.message || "删除失败");
          }}>
            <a style={{ color: "#ff4d4f" }}>删除</a>
          </Popconfirm>
        )}
      </Space>
    )},
  ];

  return (
    <div>
      <Card size="small" title="角色与权限"
        extra={<Space><Button icon={<ReloadOutlined />} onClick={load} /><Button type="primary" icon={<PlusOutlined />} onClick={openCreate}>新建角色</Button></Space>}>
        <Table columns={columns as any} dataSource={list} rowKey="id" size="small" loading={loading} pagination={false} />
        <div style={{ marginTop: 10, color: "#888", fontSize: 12 }}>
          权限位是「资源.动作」形式；超级管理员角色（含 super_admin 权限位）拥有全部权限且不可删除。
        </div>
      </Card>

      <Modal title={editing ? "编辑角色" : "新建角色"} open={open} onCancel={() => setOpen(false)} onOk={submit} width={680}>
        <Form form={form} layout="vertical">
          <Form.Item name="name" label="角色名" rules={[{ required: true, message: "请输入角色名" }]}>
            <Input placeholder="例如：运维管理员" />
          </Form.Item>
          <Text type="secondary">勾选权限位（权限位是「资源.动作」；可后续随时调整）</Text>
          {/* 部门管理员预设：有 devices.view（全局查看）但无 super_admin → 自动按部门范围过滤地址簿 */}
          <Button size="small" style={{ marginTop: 8 }}
            onClick={() => form.setFieldsValue({ perms: [
              "devices.view", "devices.view.self", "users.view", "groups.view",
              "logs.view", "self.password", "self.2fa", "self.profile", "apikey.manage",
            ] })}
          >一键填入「部门管理员」权限</Button>
          {/* 必须只用一个 Form.Item 包全部 checkbox（多个同名 Form.Item 会互相覆盖） */}
          <Form.Item name="perms" style={{ marginBottom: 0 }}>
            <Checkbox.Group>
              {PERM_GROUPS.map(g => (
                <div key={g.title} style={{ marginTop: 12 }}>
                  <Divider style={{ margin: "8px 0" }} orientation="left" plain>{g.title}</Divider>
                  <Space direction="vertical" size={4}>
                    {g.keys.map(k => (
                      <Checkbox key={k.key} value={k.key}>{k.label} <Text type="secondary" style={{ fontSize: 11 }}>({k.key})</Text></Checkbox>
                    ))}
                  </Space>
                </div>
              ))}
            </Checkbox.Group>
          </Form.Item>
        </Form>
      </Modal>
    </div>
  );
}
