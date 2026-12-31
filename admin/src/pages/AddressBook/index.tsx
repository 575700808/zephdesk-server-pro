import React, { useEffect, useState, useCallback } from "react";
import { Card, Table, Tag, Button, Space, message, Popconfirm, Modal, Form, Input, Tabs, Switch, Select } from "antd";
import { PlusOutlined, ReloadOutlined } from "@ant-design/icons";
import { api } from "@/services/api";
import { useI18n } from "@/i18n";

const __S = (k: string) => (a: any, b: any) => String(a[k] ?? "").localeCompare(String(b[k] ?? ""));
const __N = (k: string) => (a: any, b: any) => (Number(a[k] || 0)) - (Number(b[k] || 0));
const __B = (k: string) => (a: any, b: any) => (a[k] ? 1 : 0) - (b[k] ? 1 : 0);
export default function AddressBook() {
  const { t } = useI18n();
  const [tab, setTab] = useState("entries");

  // ---- 条目 ----
  const [list, setList] = useState<any[]>([]);
  const [total, setTotal] = useState(0);
  const [loading, setLoading] = useState(false);
  const [open, setOpen] = useState(false);
  const [editing, setEditing] = useState<any>(null);
  const [form] = Form.useForm();

  // ---- 集合 ----
  const [collections, setCollections] = useState<any[]>([]);
  const [colLoading, setColLoading] = useState(false);
  const [colOpen, setColOpen] = useState(false);
  const [colEditing, setColEditing] = useState<any>(null);
  const [colForm] = Form.useForm();
  const [shareOpen, setShareOpen] = useState(false);
  const [shareCol, setShareCol] = useState<any>(null);
  const [shareRules, setShareRules] = useState<any[]>([]);
  const [shareForm] = Form.useForm();

  // ---- 回收站 ----
  const [trash, setTrash] = useState<any[]>([]);

  // ---- 用户筛选（admin 可按用户查看地址簿）----
  const [abUsers, setAbUsers] = useState<any[]>([]);
  const [userFilter, setUserFilter] = useState<number | "all">("all");
  useEffect(() => {
    (async () => {
      try {
        const us = await api.users({ page: 1, page_size: 100 });
        setAbUsers(us.list || []);
      } catch { /* 非管理员拿不到用户列表：筛选器隐藏 */ }
    })();
  }, []);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const res = await api.addressBooks({ page: 1, page_size: 100 });
      setList(res.list || []);
      setTotal(res.total || 0);
    } catch (e: any) { message.error(e.message); }
    finally { setLoading(false); }
  }, []);

  const loadCollections = useCallback(async () => {
    setColLoading(true);
    try {
      const res = await api.abCollections({ page: 1, page_size: 100 });
      setCollections(res.list || []);
    } catch (e: any) { message.error(e.message); }
    finally { setColLoading(false); }
  }, []);

  const loadTrash = useCallback(async () => {
    try {
      const res = await api.abTrash({ page: 1, page_size: 100 });
      setTrash(res.list || []);
    } catch (e: any) { message.error(e.message); }
  }, []);

  useEffect(() => { load(); }, [load]);
  useEffect(() => { loadCollections(); }, [loadCollections]);
  useEffect(() => { if (tab === "trash") loadTrash(); }, [tab, loadTrash]);

  // ---------------- 条目 ----------------
  const columns = [
    { title: t("common.id"), dataIndex: "id", sorter: __N("id"), width: 120 },
    { title: t("ab.hostname"), dataIndex: "hostname", sorter: __S("hostname") },
    { title: t("ab.alias"), dataIndex: "alias", sorter: __S("alias") },
    { title: t("ab.username"), dataIndex: "username", sorter: __S("username") },
    {
      title: t("ab.tags"), dataIndex: "tags", width: 160,
      render: (v: any) => {
        let arr: string[] = [];
        if (Array.isArray(v)) arr = v;
        else if (typeof v === "string" && v.trim()) { try { const j = JSON.parse(v); if (Array.isArray(j)) arr = j; } catch { arr = []; } }
        return arr.length ? <Space size={4} wrap>{arr.map((x: string) => <Tag key={x} color="blue">{x}</Tag>)}</Space> : <span style={{ color: "#999" }}>-</span>;
      },
    },
    { title: t("ab.system"), dataIndex: "platform", sorter: __S("platform") },
    {
      title: t("ab.online"), dataIndex: "online", sorter: __B("online"), width: 80,
      render: (v: boolean) => <Tag color={v ? "success" : "default"}>{v ? t("common.online") : t("common.offline")}</Tag>,
    },
    { title: t("ab.userId"), dataIndex: "user_id", sorter: __N("user_id"), width: 90 },
    {
      title: t("common.actions"), key: "action", width: 130,
      render: (_: any, r: any) => (
        <Space>
          <Button size="small" onClick={() => {
            let tagsArr: string[] = [];
            try { const j = typeof r.tags === "string" ? JSON.parse(r.tags) : r.tags; if (Array.isArray(j)) tagsArr = j; } catch {}
            setEditing(r); form.setFieldsValue({ ...r, tags: tagsArr }); setOpen(true);
          }}>{t("common.edit")}</Button>
          <Popconfirm title={t("common.deleteConfirm")} onConfirm={async () => {
            try { await api.abDelete(r.row_id); message.success(t("common.deleted")); load(); }
            catch (e: any) { message.error(e.message); }
          }}>
            <Button size="small" danger>{t("common.delete")}</Button>
          </Popconfirm>
        </Space>
      ),
    },
  ];

  const onSave = async () => {
    const v = await form.validateFields();
    const payload = { ...v, tags: JSON.stringify(v.tags || []) };
    try {
      if (editing) await api.abUpdate({ row_id: editing.row_id, ...payload });
      else await api.abCreate(payload);
      message.success(t("common.success"));
      setOpen(false); form.resetFields(); setEditing(null); load();
    } catch (e: any) { message.error(e.message); }
  };

  // ---------------- 集合 ----------------
  const colColumns = [
    { title: "ID", dataIndex: "id", sorter: __N("id"), width: 60 },
    { title: t("ab.alt.collectionName"), dataIndex: "name", sorter: __S("name") },
    { title: t("ab.userId"), dataIndex: "user_id", sorter: __N("user_id"), width: 90 },
    {
      title: t("ab.alt.isShared"), dataIndex: "is_shared", sorter: __B("is_shared"), width: 90,
      render: (v: boolean) => <Tag color={v ? "success" : "default"}>{v ? "是" : "否"}</Tag>,
    },
    {
      title: t("common.actions"), width: 240,
      render: (_: any, r: any) => (
        <Space>
          <Button size="small" onClick={() => { setColEditing(r); colForm.setFieldsValue(r); setColOpen(true); }}>{t("common.edit")}</Button>
          <Button size="small" onClick={async () => {
            setShareCol(r); setShareOpen(true);
            try { const d = await api.abCollectionRules({ collection_id: r.id }); setShareRules(d || []); } catch {}
          }}>{t("ab.alt.share")}</Button>
          <Popconfirm title={t("common.deleteConfirm")} onConfirm={async () => {
            try { await api.abCollectionDelete(r.id); message.success(t("common.success")); loadCollections(); }
            catch (e: any) { message.error(e.message); }
          }}>
            <Button size="small" danger>{t("common.delete")}</Button>
          </Popconfirm>
        </Space>
      ),
    },
  ];

  const onSaveCollection = async () => {
    const v = await colForm.validateFields();
    try {
      if (colEditing) await api.abCollectionUpdate({ id: colEditing.id, ...v });
      else await api.abCollectionCreate(v);
      message.success(t("common.success"));
      setColOpen(false); colForm.resetFields(); setColEditing(null); loadCollections();
    } catch (e: any) { message.error(e.message); }
  };

  const onShare = async () => {
    const v = await shareForm.validateFields();
    try {
      await api.abCollectionShare({ collection_id: shareCol.id, ...v });
      message.success(t("common.success"));
      shareForm.resetFields();
      const d = await api.abCollectionRules({ collection_id: shareCol.id });
      setShareRules(d || []);
    } catch (e: any) { message.error(e.message); }
  };

  // ---------------- 回收站 ----------------
  const trashColumns = [
    { title: "ID", dataIndex: "id", sorter: __N("id"), width: 120 },
    { title: t("ab.hostname"), dataIndex: "hostname", sorter: __S("hostname") },
    { title: t("ab.alias"), dataIndex: "alias", sorter: __S("alias") },
    {
      title: t("common.actions"), width: 120,
      render: (_: any, r: any) => (
        <Button size="small" onClick={async () => {
          try { await api.abRestore(r.row_id); message.success(t("ab.alt.restored")); loadTrash(); }
          catch (e: any) { message.error(e.message); }
        }}>{t("ab.alt.restore")}</Button>
      ),
    },
  ];

  return (
    <div>
      <Card
        size="small"
        title={t("ab.alt.title")}
        extra={<Button icon={<ReloadOutlined />} onClick={() => { load(); loadCollections(); if (tab === "trash") loadTrash(); }} />}
      >
        <Tabs activeKey={tab} onChange={setTab}
          items={[
            { key: "entries", label: t("ab.alt.entry") },
            { key: "collections", label: t("ab.alt.collections") },
            { key: "trash", label: t("ab.alt.trash") },
          ]}
        />
        {tab === "entries" && (
          <>
            <Space style={{ marginBottom: 8 }} wrap>
              <Button type="primary" icon={<PlusOutlined />} onClick={() => { setEditing(null); form.resetFields(); setOpen(true); }}>
                {t("common.add")}
              </Button>
              {abUsers.length > 0 && (
                <Select
                  style={{ width: 200 }}
                  value={userFilter}
                  onChange={(v: any) => setUserFilter(v ?? "all")}
                  allowClear
                  placeholder={t("ab.filterUser")}
                  options={[{ value: "all", label: t("ab.allUsers") }, ...abUsers.map((u: any) => ({ value: u.id, label: `${t("ab.filterUser")}: ${u.username}` }))]}
                />
              )}
            </Space>
            <Table rowKey="row_id" size="small" columns={columns as any} dataSource={userFilter === "all" ? list : list.filter((x: any) => Number(x.user_id) === Number(userFilter))}
              loading={loading} pagination={{ pageSize: 20, total, showTotal: (n) => `共 ${n} 条` }} />
          </>
        )}
        {tab === "collections" && (
          <>
            <Space style={{ marginBottom: 8 }}>
              <Button type="primary" icon={<PlusOutlined />} onClick={() => { setColEditing(null); colForm.resetFields(); setColOpen(true); }}>
                {t("common.add")}
              </Button>
            </Space>
            <Table rowKey="id" size="small" columns={colColumns as any} dataSource={collections} loading={colLoading} pagination={{ pageSize: 20 }} />
          </>
        )}
        {tab === "trash" && (
          <Table rowKey="row_id" size="small" columns={trashColumns as any} dataSource={trash} pagination={{ pageSize: 20 }} />
        )}
      </Card>

      <Modal title={editing ? t("common.edit") : t("common.add")} open={open} onOk={onSave} onCancel={() => setOpen(false)}
        okText={t("common.confirm")} cancelText={t("common.cancel")}>
        <Form form={form} layout="vertical">
          <Form.Item name="id" label={t("common.id")}><Input maxLength={128} /></Form.Item>
          <Form.Item name="username" label={t("ab.username")}><Input /></Form.Item>
          <Form.Item name="hostname" label={t("ab.hostname")}><Input /></Form.Item>
          <Form.Item name="alias" label={t("ab.alias")}><Input /></Form.Item>
          <Form.Item name="tags" label={t("ab.tags")}>
            <Select mode="tags" style={{ width: "100%" }} placeholder={t("ab.tagsTip")} open={false} />
          </Form.Item>
          {abUsers.length > 0 && (
            <Form.Item name="user_id" label={t("ab.userId")}>
              <Select
                options={abUsers.map((u: any) => ({ value: u.id, label: `${u.username} (#${u.id})` }))}
                placeholder={t("ab.filterUser")}
                allowClear
              />
            </Form.Item>
          )}
        </Form>
      </Modal>

      <Modal title={t("common.edit")} open={colOpen} onOk={onSaveCollection} onCancel={() => setColOpen(false)}
        okText={t("common.confirm")} cancelText={t("common.cancel")}>
        <Form form={colForm} layout="vertical">
          <Form.Item name="name" label={t("ab.alt.collectionName")} rules={[{ required: true, message: t("common.required") }]}>
            <Input maxLength={128} />
          </Form.Item>
          <Form.Item name="user_id" label={t("ab.userId")}><Input /></Form.Item>
          <Form.Item name="is_shared" label={t("ab.alt.isShared")} valuePropName="checked"><Switch /></Form.Item>
        </Form>
      </Modal>

      <Modal title={`${t("ab.alt.share")} - ${shareCol?.name || ""}`} open={shareOpen} onCancel={() => setShareOpen(false)} footer={null} width={640}>
        <Form form={shareForm} layout="inline" style={{ marginBottom: 12 }}>
          <Form.Item name="rule_type" label="type"><Input placeholder="1用户 2组 3所有人" style={{ width: 150 }} /></Form.Item>
          <Form.Item name="to_id" label="to_id"><Input style={{ width: 100 }} /></Form.Item>
          <Form.Item name="rule" label="rule"><Input placeholder="1只读 2读写 3完全" style={{ width: 140 }} /></Form.Item>
          <Form.Item><Button type="primary" onClick={onShare}>{t("ab.alt.share")}</Button></Form.Item>
        </Form>
        <Table rowKey="id" size="small" pagination={false} dataSource={shareRules}
          columns={[
            { title: "ID", dataIndex: "id", sorter: __N("id"), width: 60 },
            { title: "type", dataIndex: "type", sorter: __S("type"), width: 60 },
            { title: "to_id", dataIndex: "to_id", sorter: __S("to_id"), width: 80 },
            { title: "rule", dataIndex: "rule", sorter: __S("rule"), width: 80 },
            {
              title: t("common.actions"),
              render: (_: any, r: any) => (
                <Popconfirm title={t("common.deleteConfirm")} onConfirm={async () => {
                  try { await api.abCollectionUnshare(r.id); message.success(t("common.success"));
                    const d = await api.abCollectionRules({ collection_id: shareCol.id }); setShareRules(d || []);
                  } catch (e: any) { message.error(e.message); }
                }}>
                  <Button size="small" danger>{t("common.delete")}</Button>
                </Popconfirm>
              ),
            },
          ]}
        />
      </Modal>
    </div>
  );
}
