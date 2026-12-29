import React, { useEffect, useState, useCallback } from "react";
import {
  Card, Table, Tag, Button, Space, Input, Breadcrumb, Typography, message, Popconfirm, Modal, Form, Select, Dropdown,
} from "antd";
import {
  PlusOutlined, ImportOutlined, DeleteOutlined, ReloadOutlined,
  SettingOutlined, ColumnHeightOutlined, EyeInvisibleOutlined,
} from "@ant-design/icons";
import { useNavigate, Link } from "@umijs/max";
import { api } from "@/services/api";
import { useI18n } from "@/i18n";

const __S = (k: string) => (a: any, b: any) => String(a[k] ?? "").localeCompare(String(b[k] ?? ""));
const __N = (k: string) => (a: any, b: any) => (Number(a[k] || 0)) - (Number(b[k] || 0));
const __B = (k: string) => (a: any, b: any) => (a[k] ? 1 : 0) - (b[k] ? 1 : 0);
const { Title } = Typography;

export default function Devices() {
  const { t } = useI18n();
  const [data, setData] = useState<any[]>([]);
  const [total, setTotal] = useState(0);
  const [loading, setLoading] = useState(false);
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(20);
  const [keyword, setKeyword] = useState("");
  const [selectedTags, setSelectedTags] = useState<string[]>([]);
  const [modalOpen, setModalOpen] = useState(false);
  const [permOpen, setPermOpen] = useState(false);
  const [permPeer, setPermPeer] = useState<any>(null);
  const [permList, setPermList] = useState<any[]>([]);
  const [users, setUsers] = useState<any[]>([]);
  const [groups, setGroups] = useState<any[]>([]);
  const [permTarget, setPermTarget] = useState<string>("");
  const [permLevel, setPermLevel] = useState<number>(1);
  const [tblSize, setTblSize] = useState<"small" | "middle" | "large">("small");
  const [hiddenCols, setHiddenCols] = useState<string[]>([]);
  const [editOpen, setEditOpen] = useState(false);
  const [editPeer, setEditPeer] = useState<any>(null);
  const [editGroups, setEditGroups] = useState<any[]>([]);
  const [eform] = Form.useForm();
  const [form] = Form.useForm();
  const navigate = useNavigate();

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const res = await api.peers({ page: 1, page_size: 5000 });
      setData(res.list || []);
      setTotal((res.list || []).length);
    } catch (e: any) {
      message.error(e.message || t("devices.loadFailed"));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { load(); }, []);

  const openEdit = async (peer: any) => {
    setEditPeer(peer);
    setEditOpen(true);
    eform.setFieldsValue({ alias: peer.alias || "", user_id: peer.user_id || 0, group_id: peer.group_id || 0 });
    try {
      const dg = await api.deviceGroups({ page: 1, page_size: 100 });
      setEditGroups(dg.list || []);
    } catch (e: any) { setEditGroups([]); }
  };

  const onEditSubmit = async () => {
    try {
      const v = await eform.validateFields();
      await api.peerUpdate({
        row_id: editPeer.row_id,
        id: editPeer.id,
        alias: v.alias || "",
        user_id: v.user_id ?? 0,
        group_id: v.group_id ?? 0,
      });
      message.success(t("common.success"));
      setEditOpen(false);
      load();
    } catch (e: any) { if (e?.message) message.error(e.message); }
  };

  const openPerm = async (peer: any) => {
    setPermPeer(peer);
    setPermOpen(true);
    try {
      const [pl, us, gs] = await Promise.all([
        api.peerPermissionList({ peer_id: peer.id }),
        api.users({ page: 1, page_size: 100 }),
        api.groups({ page: 1, page_size: 100 }),
      ]);
      setPermList(pl.list || []);
      setUsers(us.list || []);
      setGroups(gs.list || []);
    } catch (e: any) { message.error(e.message); }
  };

  const onAssign = async () => {
    if (!permTarget) { message.warning(t("access.targetRequired")); return; }
    const [kind, id] = permTarget.split(":");
    try {
      await api.peerPermissionAssign({
        peer_id: permPeer?.id,
        user_id: kind === "u" ? Number(id) : 0,
        group_id: kind === "g" ? Number(id) : 0,
        permission: permLevel,
      });
      message.success(t("common.success"));
      const pl = await api.peerPermissionList({ peer_id: permPeer?.id });
      setPermList(pl.list || []);
    } catch (e: any) { message.error(e.message); }
  };

  const onRevokePerm = async (id: number) => {
    try {
      await api.peerPermissionRevoke(id);
      message.success(t("common.success"));
      const pl = await api.peerPermissionList({ peer_id: permPeer?.id });
      setPermList(pl.list || []);
    } catch (e: any) { message.error(e.message); }
  };

  const filtered = data.filter((d) => {
    if (keyword && !(d.id || "").includes(keyword) && !(d.hostname || "").toLowerCase().includes(keyword.toLowerCase())) return false;
    return true;
  });

  const isOnline = (r: any) => !!(r.last_online_time && (Date.now() / 1000 - Number(r.last_online_time)) < 120);

  const columns = [
    {
      title: "ID",
      dataIndex: "id",
      sorter: (a: any, b: any) => String(a.id).localeCompare(String(b.id)),
      render: (v: string) => <Space size={6}><span style={{ opacity: .5 }}>◉</span>{v}</Space>,
    },
    { title: t("devices.device"), dataIndex: "hostname", width: 150, sorter: (a: any, b: any) => String(a.hostname || "").localeCompare(String(b.hostname || "")) },
    { title: t("devices.alias"), dataIndex: "alias", width: 130, sorter: (a: any, b: any) => String(a.alias || "").localeCompare(String(b.alias || "")) },
    {
      title: "OS",
      key: "os",
      dataIndex: "os",
      sorter: (a: any, b: any) => String(a.os || "").localeCompare(String(b.os || "")),
      width: 110,
      render: (v: string) => v || "-",
    },
    {
      title: t("devices.version"),
      key: "version",
      dataIndex: "version",
      sorter: (a: any, b: any) => String(a.version || "").localeCompare(String(b.version || "")),
      width: 90,
      render: (v: string) => v || "-",
    },
    {
      title: t("devices.status"),
      key: "online",
      sorter: (a: any, b: any) => (isOnline(a) ? 1 : 0) - (isOnline(b) ? 1 : 0),
      dataIndex: "online",
      width: 90,
      render: (_: any, r: any) => {
        const online = isOnline(r);
        return <Tag color={online ? "success" : "default"}>{online ? t("common.online") : t("common.offline")}</Tag>;
      },
    },
    { title: t("devices.note"), key: "note", width: 100, dataIndex: "note", sorter: (a: any, b: any) => String(a.note || "").localeCompare(String(b.note || "")), render: (v: string) => v || "-" },
    {
      title: t("common.actions"),
      key: "action",
      width: 130,
      render: (_: any, r: any) => (
        <Space size={8}>
          <Link to="#" onClick={(e) => { e.preventDefault(); openPerm(r); }}>{t("access.perm")}</Link>
          <a onClick={() => openEdit(r)}>{t("common.edit")}</a>
          <Popconfirm title={t("common.deleteConfirm")} onConfirm={async () => {
            await api.peerDelete(r.row_id);
            message.success(t("common.deleted"));
            load();
          }}>
            <Link to="#" style={{ color: "#ff4d4f" }}>{t("common.delete")}</Link>
          </Popconfirm>
        </Space>
      ),
    },
  ];

  const colOpts = [
    { key: "os", label: "OS" },
    { key: "version", label: t("devices.version") },
    { key: "online", label: t("devices.status") },
    { key: "note", label: t("devices.note") },
  ];
  const visibleColumns = columns.filter((c: any) => !c.key || !hiddenCols.includes(String(c.key)));
  return (
    <div>
      <Breadcrumb items={[{ title: t("menu.devices") }]} />
      <Title level={4} style={{ margin: "8px 0 16px" }}>{t("devices.title")}</Title>

      <Card size="small" style={{ marginBottom: 16 }}>
        <Space size={24} wrap>
          <Space>
            <span style={{ opacity: .75 }}>{t("devices.idDevice")}:</span>
            <Input placeholder={t("common.pleaseEnter")} style={{ width: 240 }} value={keyword}
              onChange={(e) => setKeyword(e.target.value)} allowClear />
          </Space>
          <Space>
            <Button onClick={() => { setKeyword(""); load(1, pageSize); }}>{t("common.reset")}</Button>
            <Button type="primary" onClick={() => load(1, pageSize)}>{t("common.search")}</Button>
          </Space>
        </Space>
      </Card>

      <Card
        size="small"
        title={t("devices.title")}
        extra={
          <Space>
            <Button type="primary" icon={<PlusOutlined />} onClick={() => setModalOpen(true)}>{t("common.add")}</Button>
            <Button icon={<ImportOutlined />}>{t("devices.import")}</Button>
            <Button icon={<DeleteOutlined />}>{t("devices.recycleBin")}</Button>
            <Button type="text" icon={<ReloadOutlined />} onClick={() => load()} />
            <Dropdown trigger={["click"]} menu={{
              selectable: true,
              selectedKeys: [tblSize],
              items: [
                { key: "large", label: t("table.relaxed") },
                { key: "middle", label: t("table.middle") },
                { key: "small", label: t("table.compact") },
              ],
              onClick: ({ key }) => setTblSize(key as any),
            }}><Button type="text" icon={<ColumnHeightOutlined />} /></Dropdown>
            <Dropdown trigger={["click"]} menu={{
              selectable: true,
              multiple: true,
              selectedKeys: colOpts.map((c) => c.key).filter((k) => !hiddenCols.includes(k)),
              items: colOpts.map((c) => ({ key: c.key, label: c.label })),
              onClick: ({ key }) => setHiddenCols((h) => h.includes(key) ? h.filter((x) => x !== key) : [...h, key]),
            }}><Button type="text" icon={<SettingOutlined />} /></Dropdown>
          </Space>
        }
      >
        <Table
          columns={visibleColumns}
          dataSource={filtered}
          rowKey="row_id"
          size={tblSize}
          loading={loading}
          pagination={{
            current: page,
            pageSize,
            total,
            showTotal: (_t, range) => `${range[0]}-${range[1]} ${t("common.pagerTotal", { n: total })}`,
            showSizeChanger: true,
            pageSizeOptions: ["10", "20", "50"],
            onChange: (p, ps) => { setPage(p); setPageSize(ps); },
          }}
        />
      </Card>

      <Modal title={t("devices.add")} open={modalOpen} onCancel={() => setModalOpen(false)}
        onOk={async () => {
          try {
            const v = await form.validateFields();
            await api.peerCreate(v);
            message.success(t("devices.addSuccess"));
            setModalOpen(false);
            form.resetFields();
            load(1, pageSize);
          } catch (e: any) { message.error(e.message); }
        }}>
        <Form form={form} layout="vertical">
          <Form.Item name="id" label={t("common.id")} rules={[{ required: true }]}><Input /></Form.Item>
          <Form.Item name="alias" label={t("devices.alias")}><Input /></Form.Item>
          <Form.Item name="hostname" label={t("ab.hostname")}><Input /></Form.Item>
          <Form.Item name="os" label={t("devices.os")}><Input /></Form.Item>
        </Form>
      </Modal>
      <Modal
        title={`${t("access.permTitle")} - ${permPeer?.id || ""}`}
        open={permOpen}
        onCancel={() => setPermOpen(false)}
        footer={null}
        width={640}
      >
        <Space style={{ marginBottom: 12 }} wrap>
          <Select
            style={{ width: 220 }}
            placeholder={t("access.selectTarget")}
            value={permTarget || undefined}
            onChange={setPermTarget}
            options={[
              ...users.map((u: any) => ({ value: `u:${u.id}`, label: `${t("access.user")}: ${u.username}` })),
              ...groups.map((g: any) => ({ value: `g:${g.id}`, label: `${t("access.group")}: ${g.name}` })),
            ]}
          />
          <Select
            style={{ width: 140 }}
            value={permLevel}
            onChange={setPermLevel}
            options={[
              { value: 1, label: t("access.readonly") },
              { value: 2, label: t("access.readwrite") },
              { value: 3, label: t("access.full") },
            ]}
          />
          <Button type="primary" onClick={onAssign}>{t("access.assign")}</Button>
        </Space>
        <Table
          rowKey="id"
          size="small"
          pagination={false}
          dataSource={permList}
          columns={[
            { title: t("common.id"), dataIndex: "id", width: 60 },
            { title: t("access.userId"), dataIndex: "user_id", width: 70 },
            { title: t("access.groupId"), dataIndex: "group_id", width: 70 },
            { title: t("access.deviceGroupId"), dataIndex: "device_group_id", width: 90 },
            { title: t("access.permission"), dataIndex: "permission", width: 90 },
            {
              title: t("common.action"),
              render: (_: any, r: any) => (
                <Popconfirm title={t("access.revokeConfirm")} onConfirm={() => onRevokePerm(r.id)}>
                  <Button size="small" danger>{t("access.revoke")}</Button>
                </Popconfirm>
              ),
            },
          ]}
        />
      </Modal>

      <Modal
        title={`${t("common.edit")} - ${editPeer?.id || ""}`}
        open={editOpen}
        onCancel={() => setEditOpen(false)}
        onOk={onEditSubmit}
      >
        <Form form={eform} layout="vertical">
          <Form.Item name="alias" label={t("devices.alias")}>
            <Input placeholder={t("devices.alias")} />
          </Form.Item>
          <Form.Item name="user_id" label={t("access.user")}>
            <Select allowClear placeholder={t("access.user")} options={[{ value: 0, label: "未分配" }, ...users.map((u: any) => ({ value: u.id, label: u.username }))]} />
          </Form.Item>
          <Form.Item name="group_id" label={t("access.deviceGroupId")}>
            <Select allowClear placeholder={t("access.deviceGroupId")} options={editGroups.map((g: any) => ({ value: g.id, label: g.name }))} />
          </Form.Item>
        </Form>
      </Modal>
    </div>
  );
}
