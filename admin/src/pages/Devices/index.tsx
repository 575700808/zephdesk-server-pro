import React, { useEffect, useState, useCallback } from "react";
import {
  Card, Table, Tag, Button, Space, Input, Breadcrumb, Typography, message, Popconfirm, Modal, Form, Select, Dropdown, Drawer, Descriptions,
} from "antd";
import {
  PlusOutlined, ImportOutlined, DeleteOutlined, ReloadOutlined,
  SettingOutlined, ColumnHeightOutlined,
} from "@ant-design/icons";
import { useNavigate, Link } from "@umijs/max";
import { api } from "@/services/api";
import { useI18n } from "@/i18n";

const { Title } = Typography;

const fmtTime = (v: any) => {
  const n = Number(v);
  if (!n) return "-";
  const d = new Date(n * 1000);
  const p = (x: number) => String(x).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`;
};

const PENDING = "__pending__"; // 阶段 2：待客户端上报

export default function Devices() {
  const { t } = useI18n();
  const [data, setData] = useState<any[]>([]);
  const [total, setTotal] = useState(0);
  const [loading, setLoading] = useState(false);
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(20);
  const [keyword, setKeyword] = useState("");
  const [modalOpen, setModalOpen] = useState(false);
  const [permOpen, setPermOpen] = useState(false);
  const [permPeer, setPermPeer] = useState<any>(null);
  const [permList, setPermList] = useState<any[]>([]);
  const [users, setUsers] = useState<any[]>([]);
  const [abOpen, setAbOpen] = useState(false);
  const [abPeer, setAbPeer] = useState<any>(null);
  const [abUid, setAbUid] = useState<number | undefined>(undefined);
  const [groups, setGroups] = useState<any[]>([]);
  const [permTarget, setPermTarget] = useState<string>("");
  const [permLevel, setPermLevel] = useState<number>(1);
  const [tblSize, setTblSize] = useState<"small" | "middle" | "large">("small");
  const [hiddenCols, setHiddenCols] = useState<string[]>([]);
  const [editOpen, setEditOpen] = useState(false);
  const [editPeer, setEditPeer] = useState<any>(null);
  const [editGroups, setEditGroups] = useState<any[]>([]);
  const [dgMap, setDgMap] = useState<Record<number, string>>({});
  const [detailOpen, setDetailOpen] = useState(false);
  const [detailPeer, setDetailPeer] = useState<any>(null);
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

  useEffect(() => {
    load();
    // 设备组名映射（组列显示组名而不是数字）
    api.deviceGroups({ page: 1, page_size: 100 }).then((res: any) => {
      const m: Record<number, string> = {};
      (res.list || []).forEach((g: any) => { m[g.id] = g.name; });
      setDgMap(m);
    }).catch(() => {});
  }, []);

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

  const openDetail = (peer: any) => {
    setDetailPeer(peer);
    setDetailOpen(true);
  };

  // 添加到地址簿：弹窗选择目标用户（默认当前登录者；users 列表为空时只能加自己）
  const addToAb = async (peer: any) => {
    setAbPeer(peer);
    setAbUid(undefined);
    try {
      const me = await api.current();
      setAbUid(me?.id ?? me?.user?.id ?? undefined);
    } catch { /* 保持 undefined，确认时拦截 */ }
    if (!users.length) {
      try {
        const us = await api.users({ page: 1, page_size: 100 });
        setUsers(us.list || []);
      } catch { /* 拿不到用户列表（非管理员）：只能加自己 */ }
    }
    setAbOpen(true);
  };
  const doAddAb = async () => {
    if (!abPeer || abUid === undefined || abUid === null) return;
    try {
      const ab = await api.addressBooks({ page: 1, page_size: 5000 });
      if ((ab.list || []).some((x: any) => String(x.id) === String(abPeer.id) && Number(x.user_id) === Number(abUid))) {
        message.info(t("devices.abExists"));
        return;
      }
      await api.abCreate({
        id: abPeer.id,
        username: abPeer.username || "",
        hostname: abPeer.hostname || "",
        alias: abPeer.alias || abPeer.hostname || "",
        user_id: abUid,
        collection_id: 0,
      });
      const un = (users.find((u: any) => Number(u.id) === Number(abUid)) || {}).username || "";
      message.success(t("devices.abAdded") + (un ? ` · ${un}` : ""));
      setAbOpen(false);
    } catch (e: any) { message.error(e.message); }
  };

  const filtered = data.filter((d) => {
    if (keyword && !(d.id || "").includes(keyword) && !(d.hostname || "").toLowerCase().includes(keyword.toLowerCase())) return false;
    return true;
  });

  const isOnline = (r: any) => !!(r.last_online_time && (Date.now() / 1000 - Number(r.last_online_time)) < 120);

  // 行首状态方块（🟩 在线 / 🟥 离线）
  const statusSq = (r: any) => (
    <span
      title={`${isOnline(r) ? t("common.online") : t("common.offline")} · ${t("devices.lastOnline")} ${fmtTime(r.last_online_time)}`}
      style={{
        display: "inline-block", width: 10, height: 10, borderRadius: 3,
        background: isOnline(r) ? "#52c41a" : "#d9534f", marginRight: 8, verticalAlign: "-1px",
      }}
    />
  );

  // 待客户端上报（阶段 2）占位样式
  const pend = () => <span style={{ color: "#bfbfbf" }}>{t("devices.pendingUpload")}</span>;

  const sec = (title: string, rows: [string, any][]) => (
    <div key={title} style={{ background: "#f8fafc", borderRadius: 8, padding: "10px 14px", marginBottom: 10 }}>
      <div style={{ fontSize: 13, fontWeight: 600, color: "#33415c", marginBottom: 6 }}>{title}</div>
      {rows.map(([k, v]) => (
        <div key={k} style={{ display: "flex", padding: "3px 0", fontSize: 13.5, lineHeight: 1.5 }}>
          <div style={{ width: 96, color: "#8a94a6", flexShrink: 0 }}>{k}</div>
          <div style={{ flex: 1, wordBreak: "break-all" }}>{v}</div>
        </div>
      ))}
    </div>
  );

  const columns = [
    {
      title: t("ab.hostname"),
      dataIndex: "hostname",
      width: 170,
      sorter: (a: any, b: any) => String(a.hostname || "").localeCompare(String(b.hostname || "")),
      render: (v: string, r: any) => (
        <span style={{ fontWeight: 500 }} title={`${t("devices.lastOnline")} ${fmtTime(r.last_online_time)}`}>
          {statusSq(r)}
          {v || <span style={{ color: "#bfbfbf" }}>-</span>}
        </span>
      ),
    },
    { title: t("devices.alias"), dataIndex: "alias", width: 120, sorter: (a: any, b: any) => String(a.alias || "").localeCompare(String(b.alias || "")), render: (v: string) => v || "-" },
    {
      title: t("access.user"),
      dataIndex: "username",
      width: 110,
      sorter: (a: any, b: any) => String(a.username || "").localeCompare(String(b.username || "")),
      render: (v: string) => v || "-",
    },
    {
      title: t("access.deviceGroupId"),
      dataIndex: "group_id",
      width: 100,
      sorter: (a: any, b: any) => (a.group_id || 0) - (b.group_id || 0),
      render: (v: number) => (v ? <Tag color="blue">{dgMap[v] || `#${v}`}</Tag> : "-"),
    },
    {
      title: t("devices.version"),
      key: "version",
      dataIndex: "version",
      sorter: (a: any, b: any) => String(a.version || "").localeCompare(String(b.version || "")),
      width: 80,
      render: (v: string) => v || "-",
    },
    {
      title: t("common.actions"),
      key: "action",
      width: 330,
      render: (_: any, r: any) => (
        <Space size={6} wrap>
          <Button size="small" style={{ background: "#52c41a", borderColor: "#52c41a", color: "#fff" }}
            title={t("devices.connectTip")}
            href={`rustdesk://connection/new/${r.id}`} target="_blank">{t("devices.connect")}</Button>
          <Button size="small" type="primary" title={t("devices.webClientTip")}
            href={`/console/web/?peer=${r.id}`} target="_blank">{t("devices.webClient")}</Button>
          <Button size="small" type="primary" ghost onClick={() => addToAb(r)}>{t("devices.addToAb")}</Button>
          <Button size="small" onClick={() => openDetail(r)}>{t("devices.detail")}</Button>
          <Button size="small" onClick={() => openEdit(r)}>{t("common.edit")}</Button>
          <Button size="small" onClick={() => openPerm(r)}>{t("access.perm")}</Button>
          <Popconfirm title={t("common.deleteConfirm")} onConfirm={async () => {
            await api.peerDelete(r.row_id);
            message.success(t("common.deleted"));
            load();
          }}>
            <Button size="small" danger>{t("common.delete")}</Button>
          </Popconfirm>
        </Space>
      ),
    },
  ];

  const colOpts = [
    { key: "alias", label: t("devices.alias") },
    { key: "username", label: t("access.user") },
    { key: "group_id", label: t("access.deviceGroupId") },
    { key: "version", label: t("devices.version") },
  ];
  const visibleColumns = columns.filter((c: any) => !c.dataIndex || !hiddenCols.includes(String(c.dataIndex)) || String(c.dataIndex) === "hostname");

  // 详情抽屉
  const d = detailPeer;
  const detailBody = d ? (() => {
    // 安卓模板：硬件段只显示处理器/内存（无主板/硬盘/显卡/网卡组；MAC/网卡IP/网关 在系统段照常显示）
    const isAndroid = (d.os || "").toLowerCase().includes("android");
    // 网卡列表解析：[{name, model, ip, mac, gateway}]
    let nicsArr: any[] = [];
    let macAddr = d.mac || "";
    let nicName = "";
    try {
      const arr = JSON.parse(d.nics || "[]");
      if (Array.isArray(arr) && arr.length) {
        nicsArr = arr;
        macAddr = arr[0]?.mac || d.mac || "";
        nicName = arr[0]?.name || "";
      }
    } catch (e) {}
    // 兼容旧客户端：mac 字段为 "接口名=MAC" 形式
    if (!nicName && macAddr.includes("=")) {
      const i = macAddr.indexOf("=");
      nicName = macAddr.slice(0, i);
      macAddr = macAddr.slice(i + 1);
    }
    // 每张网卡一组：型号 / 网卡IP(带掩码) / 网关 / MAC；多网卡时标签带序号
    let nicRows: [string, any][] = [];
    nicsArr.forEach((n: any, i: number) => {
      const multi = nicsArr.length > 1;
      const tag = multi ? ` ${i + 1}` : "";
      nicRows.push([`网卡${tag}`, n.model || "-"]);
      nicRows.push([`网卡IP${tag}`, n.ip || "-"]);
      nicRows.push([`网关${tag}`, n.gateway || "-"]);
      nicRows.push([`MAC${tag}`, n.mac || "-"]);
    });
    if (!nicRows.length) {
      nicRows = [["网卡", nicName || pend()]];
    }
    const macRows: [string, any][] = macAddr
      ? macAddr.split(",").map((m: string) => ["MAC 地址", m.trim()])
      : [["MAC 地址", pend()]];
    return (
      <div>
        {sec(t("devices.secSys"), [
          [t("common.id"), <span key="id" style={{ fontFamily: "Consolas, monospace" }}>{d.id}</span>],
          [t("ab.hostname"), d.hostname || "-"],
          [t("devices.alias"), d.alias || "-"],
          [t("devices.os"), d.os || "-"],
          [t("devices.version"), d.version || "-"],
          ["UUID", <span key="u" style={{ fontFamily: "Consolas, monospace", wordBreak: "break-all" }}>{d.uuid || "-"}</span>],
          ...macRows,
          ["网卡IP", nicsArr[0]?.ip || (nicsArr.length ? "-" : pend())],
          ["网关", nicsArr[0]?.gateway || (nicsArr.length ? "-" : pend())],
          [t("devices.lastLoginIp"), d.last_online_ip || "-"],
          [t("devices.lastOnline"), fmtTime(d.last_online_time)],
          [t("devices.curStatus"), isOnline(d) ? "🟩 " + t("common.online") : "🟥 " + t("common.offline")],
        ])}
        {sec(t("devices.secHw"), [
          [t("devices.cpu"), d.cpu || pend()],
          [t("devices.memory"), d.memory || pend()],
          ...((isAndroid ? [] : [
            ["主板", d.board || pend()],
            ["主硬盘", d.disks || pend()],
            ["显卡", d.gpu || pend()],
            ...nicRows,
          ]) as [string, any][]),
        ])}
      </div>
    );
  })() : null;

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
            <Button onClick={() => { setKeyword(""); load(); }}>{t("common.reset")}</Button>
            <Button type="primary" onClick={() => load()}>{t("common.search")}</Button>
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

      {/* 详情抽屉 */}
      <Drawer
        title={(detailPeer?.alias || detailPeer?.hostname || detailPeer?.id || "") + (detailPeer?.id ? ` · ${detailPeer.id}` : "")}
        open={detailOpen}
        onClose={() => setDetailOpen(false)}
        width={420}
      >
        <div style={{ color: "#8a94a6", fontSize: 12.5, marginBottom: 12 }}>{t("devices.detailSub")}</div>
        {detailBody}
      </Drawer>

      <Modal title={t("devices.add")} open={modalOpen} onCancel={() => setModalOpen(false)}
        onOk={async () => {
          try {
            const v = await form.validateFields();
            await api.peerCreate(v);
            message.success(t("devices.addSuccess"));
            setModalOpen(false);
            form.resetFields();
            load();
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
        title={`${t("devices.addToAb")} - ${abPeer?.id || ""}`}
        open={abOpen}
        onCancel={() => setAbOpen(false)}
        onOk={doAddAb}
        okText={t("common.confirm")}
        width={420}
      >
        <Typography.Text type="secondary" style={{ display: "block", marginBottom: 8 }}>{t("devices.abTarget")}</Typography.Text>
        <Select
          style={{ width: "100%" }}
          value={abUid}
          onChange={(v: any) => setAbUid(v)}
          options={(users.length
            ? users.map((u: any) => ({ value: u.id, label: u.username }))
            : (abUid !== undefined ? [{ value: abUid, label: t("devices.abMe") }] : []))}
        />
      </Modal>

      <Modal
        title={`${t("common.edit")} - ${editPeer?.id || ""}`}
        open={editOpen}
        onCancel={() => setEditOpen(false)}
        onOk={onEditSubmit}
        width={480}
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
        {editPeer && (
          <div style={{ marginTop: 4 }}>
            <div style={{ fontSize: 12, color: "#98a2b3", marginBottom: 6 }}>— {t("devices.reportedReadOnly")} —</div>
            <Descriptions size="small" column={1} bordered>
              <Descriptions.Item label={t("common.id")}>{editPeer.id}</Descriptions.Item>
              <Descriptions.Item label={t("ab.hostname")}>{editPeer.hostname || "-"}</Descriptions.Item>
              <Descriptions.Item label={t("devices.os")}>{editPeer.os || "-"}</Descriptions.Item>
              <Descriptions.Item label={t("devices.version")}>{editPeer.version || "-"}</Descriptions.Item>
              <Descriptions.Item label="UUID" ><span style={{ fontFamily: "Consolas, monospace", wordBreak: "break-all" }}>{editPeer.uuid || "-"}</span></Descriptions.Item>
              <Descriptions.Item label={t("devices.lastLoginIp")}>{editPeer.last_online_ip || "-"}</Descriptions.Item>
            </Descriptions>
          </div>
        )}
      </Modal>
    </div>
  );
}
