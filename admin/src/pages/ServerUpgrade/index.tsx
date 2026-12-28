import React, { useEffect, useState, useCallback } from "react";
import {
  Card, Button, message, Upload, Space, Table, Tag, Typography, Popconfirm,
  Alert, Tabs, Progress, Modal,
} from "antd";
import {
  UploadOutlined, ReloadOutlined, ThunderboltOutlined, DeleteOutlined,
  CloudUploadOutlined, CheckCircleOutlined,
} from "@ant-design/icons";
import UpgradeLockScreen from "./UpgradeLockScreen";

const { Text } = Typography;

const authHeaders = () => ({ Authorization: `Bearer ${localStorage.getItem("rd-token") || ""}` });

const apiCall = (path: string, opts: any = {}) =>
  fetch(path, {
    method: opts.method || "GET",
    headers: { "Content-Type": "application/json", ...authHeaders() },
    body: opts.body ? JSON.stringify(opts.body) : undefined,
  }).then((r) => r.json());

const b64FromFile = (file: File): Promise<string> =>
  new Promise((resolve, reject) => {
    const fr = new FileReader();
    fr.onload = () => {
      const s = String(fr.result || "");
      const i = s.indexOf(",");
      resolve(i >= 0 ? s.slice(i + 1) : s);
    };
    fr.onerror = reject;
    fr.readAsDataURL(file);
  });

/** 带上传进度的 POST（XHR）。onProgress 收到 0..100 */
const apiUploadWithProgress = (path: string, body: any, onProgress: (pct: number) => void): Promise<any> =>
  new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest();
    xhr.open("POST", path, true);
    xhr.setRequestHeader("Content-Type", "application/json");
    xhr.setRequestHeader("Authorization", `Bearer ${localStorage.getItem("rd-token") || ""}`);
    xhr.upload.onprogress = (e) => {
      if (e.lengthComputable) onProgress(Math.round((e.loaded / e.total) * 100));
    };
    xhr.onload = () => {
      try { resolve(JSON.parse(xhr.responseText)); } catch (err) { reject(err); }
    };
    xhr.onerror = () => reject(new Error("network error"));
    xhr.send(JSON.stringify(body));
  });

interface Pkg {
  id: number; kind: string; version: string; filename: string;
  sha256: string; size_bytes: number; is_active: boolean; created_at: string;
}
interface Upgrade {
  id: number; kind: string; source_pkg_id: number; version: string;
  image_tag: string; status: string; progress: number; message: string; created_at: string;
}
interface Deployed {
  kind: string; version: string; image: string; updated_at: string;
}

const ST_COLOR: Record<string, string> = { queued: "default", running: "processing", success: "success", failed: "error" };
const ST_LABEL: Record<string, string> = { queued: "排队中", running: "执行中", success: "成功", failed: "失败" };

function fmtSize(n: number) {
  if (!n) return "-";
  const kb = n / 1024;
  if (kb < 1024) return kb.toFixed(1) + " KB";
  return (kb / 1024).toFixed(1) + " MB";
}

export default function ServerUpgradePage() {
  const [pkgs, setPkgs] = useState<Pkg[]>([]);
  const [ups, setUp] = useState<Upgrade[]>([]);
  const [deployed, setDeployed] = useState<Deployed[]>([]);
  const [loading, setLoading] = useState(false);
  const [uploading, setUploading] = useState(false);
  const [busy, setBusy] = useState(false);
  const [det, setDet] = useState<any>(null);
  const [apiPkgs, setApiPkgs] = useState<Pkg[]>([]);
  const [uploadingApi, setUploadingApi] = useState(false);
  const [upPct, setUpPct] = useState(0);          // 上传进度 0..100
  const [lock, setLock] = useState<{ kind: "hbbs" | "api"; jobId: number; startedAt: number } | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const [p, u, ab] = await Promise.all([
        apiCall("/api/admin/source_pkg/list?kind=server"),
        apiCall("/api/admin/server_upgrade/list"),
        apiCall("/api/admin/source_pkg/list?kind=api_bin"),
      ]);
      if (p.code === 0) setPkgs(p.data.list || []);
      if (ab.code === 0) setApiPkgs(ab.data.list || []);
      if (u.code === 0) {
        setUp(u.data.list || []);
        setDeployed(u.data.deployed || []);
      }
    } catch (e: any) { message.error(e.message); }
    finally { setLoading(false); }
  }, []);

  useEffect(() => { load(); }, [load]);

  const onUpload = async (file: File) => {
    setUploading(true); setUpPct(0);
    try {
      const b64 = await b64FromFile(file);
      const r = await apiUploadWithProgress(
        "/api/admin/source_pkg/upload",
        { kind: "server", version: "1.1.16", filename: file.name, data_base64: b64 },
        setUpPct,
      );
      if (r.code === 0) { message.success("服务端源码包上传成功（校验通过）"); load(); }
      else message.error(r.message || "上传失败");
    } catch (e: any) { message.error(e.message); }
    finally { setUploading(false); setUpPct(0); }
    return false;
  };

  const onUploadApi = async (file: File) => {
    setUploadingApi(true); setUpPct(0);
    try {
      const b64 = await b64FromFile(file);
      const r = await apiUploadWithProgress(
        "/api/admin/source_pkg/upload",
        { kind: "api_bin", version: "", filename: file.name, data_base64: b64 },
        setUpPct,
      );
      if (r.code === 0) { message.success("API 二进制上传成功（已通过 ELF 校验）"); load(); }
      else message.error(r.message || "上传失败");
    } catch (e: any) { message.error(e.message); }
    finally { setUploadingApi(false); setUpPct(0); }
    return false;
  };

  const doUpgradeApi = async (pkgId: number) => {
    setBusy(true);
    try {
      const r = await apiCall("/api/admin/server_upgrade/create", {
        method: "POST",
        body: { kind: "api", source_pkg_id: pkgId },
      });
      if (r.code === 0) { setLock({ kind: "api", jobId: Number(r.data?.id || 0), startedAt: Date.now() }); load(); }
      else message.error(r.message || "创建失败");
    } catch (e: any) { message.error(e.message); }
    finally { setBusy(false); }
  };

  const setActive = async (id: number) => {
    const r = await apiCall("/api/admin/source_pkg/activate", { method: "POST", body: { id } });
    if (r.code === 0) { message.success("已设为当前"); load(); }
    else message.error(r.message || "失败");
  };

  const delPkg = async (id: number) => {
    const r = await apiCall("/api/admin/source_pkg/delete", { method: "POST", body: { id } });
    if (r.code === 0) { message.success("已删除"); load(); }
    else message.error(r.message || "删除失败");
  };

  const doUpgrade = async () => {
    setBusy(true);
    try {
      const r = await apiCall("/api/admin/server_upgrade/create", { method: "POST", body: { kind: "hbbs" } });
      if (r.code === 0) { setLock({ kind: "hbbs", jobId: Number(r.data?.id || 0), startedAt: Date.now() }); load(); }
      else message.error(r.message || "创建失败");
    } catch (e: any) { message.error(e.message); }
    finally { setBusy(false); }
  };

  const delUp = async (id: number) => {
    const r = await apiCall("/api/admin/server_upgrade/delete", { method: "POST", body: { id } });
    if (r.code === 0) { message.success("已删除"); load(); }
    else message.error(r.message || "删除失败");
  };

  const viewDet = async (id: number) => {
    const r = await apiCall(`/api/admin/server_upgrade/detail/${id}`);
    if (r.code === 0) setDet(r.data);
  };

  const pkgCols: any[] = [
    { title: "ID", dataIndex: "id", width: 60 },
    { title: "版本", dataIndex: "version", width: 90 },
    { title: "文件名", dataIndex: "filename", ellipsis: true },
    { title: "大小", dataIndex: "size_bytes", width: 90, render: (n: number) => fmtSize(n) },
    {
      title: "当前", dataIndex: "is_active", width: 120,
      render: (v: boolean, r: Pkg) => v
        ? <Tag color="green"><CheckCircleOutlined /> 使用中</Tag>
        : <Button size="small" onClick={() => setActive(r.id)}>设为当前</Button>,
    },
    {
      title: "操作", key: "action", width: 90,
      render: (_: any, r: Pkg) => (
        <Popconfirm title="确认删除？" onConfirm={() => delPkg(r.id)}>
          <a style={{ color: "#ff4d4f" }}>删除</a>
        </Popconfirm>
      ),
    },
  ];

  const apiPkgCols: any[] = [
    ...pkgCols,
    {
      title: "操作", key: "action", width: 120,
      render: (_: any, r: Pkg) => (
        <Popconfirm title="确认升级 API？会重启 api 容器" onConfirm={() => doUpgradeApi(r.id)}>
          <a>用此二进制升级</a>
        </Popconfirm>
      ),
    },
  ];


  const upCols: any[] = [
    { title: "ID", dataIndex: "id", width: 60 },
    { title: "类型", dataIndex: "kind", width: 90, render: (k: string) => <Tag>{k}</Tag> },
    { title: "版本", dataIndex: "version", width: 90 },
    { title: "镜像", dataIndex: "image_tag", ellipsis: true, render: (v: string) => v ? v.split("/").pop() : "-" },
    {
      title: "状态", dataIndex: "status", width: 150,
      render: (s: string, r: Upgrade) => (
        <span>
          <Tag color={ST_COLOR[s] || "default"}>{ST_LABEL[s] || s}</Tag>
          {s === "running" && <Progress percent={r.progress || 0} size="small" style={{ width: 60, display: "inline-block" }} />}
        </span>
      ),
    },
    { title: "消息", dataIndex: "message", ellipsis: true },
    {
      title: "操作", key: "action", width: 150,
      render: (_: any, r: Upgrade) => (
        <Space size={6}>
          <a onClick={() => viewDet(r.id)}>详情</a>
          <Popconfirm title="确认删除？" onConfirm={() => delUp(r.id)}>
            <a style={{ color: "#ff4d4f" }}>删除</a>
          </Popconfirm>
        </Space>
      ),
    },
  ];

  return (
    <div>
      {lock && (
        <UpgradeLockScreen
          kind={lock.kind}
          jobId={lock.jobId}
          startedAt={lock.startedAt}
          onDone={(ok, msg) => {
            setLock(null);
            if (ok) message.success(msg || "升级成功");
            else message.error(msg || "升级未能确认成功");
            load();
          }}
        />
      )}
      <Card size="small" title="当前部署版本" extra={<Button icon={<ReloadOutlined />} onClick={load} loading={loading} />}>
        <Space size={24} wrap>
          {deployed.length === 0 && <Text type="secondary">暂无记录（升级成功后会写入）</Text>}
          {deployed.map((d) => (
            <span key={d.kind}>
              <Text strong>{d.kind === "hbbs" ? "主程序 hbbs/hbbr" : "API 服务端"}</Text>{" "}
              <Tag color="blue">{d.version || "-"}</Tag>
              <Text type="secondary" style={{ fontSize: 12 }}>{d.image}</Text>
            </span>
          ))}
        </Space>
      </Card>

      <Card size="small" title="服务端源码包（rustdesk-server）" style={{ marginTop: 16 }}>
        <Alert type="info" showIcon style={{ marginBottom: 10 }}
          message="上传 rustdesk-server 官方源码包 → 自动打 MUST_LOGIN 补丁 → 容器内编译 hbbs/hbbr → 构建本地镜像 → 重启本机 hbbs"
          description={
            <div style={{ fontSize: 12 }}>
              <div>· <b>全程在本机 Docker 内执行</b>（升级执行器容器），不依赖外部 Harbor。</div>
              <div>· <b>支持纯离线升级</b>：cargo 依赖走持久化缓存卷，无外网环境也能编译（已用 --network none 实测通过）。</div>
              <div>· 首次部署需预热 cargo 依赖缓存；镜像已内置 hbb_common 源码。</div>
            </div>
          } />
        <Space style={{ marginBottom: 10 }} align="center">
          <Upload beforeUpload={onUpload} showUploadList={false} accept=".zip,.tar.gz,.tgz">
            <Button icon={<UploadOutlined />} loading={uploading}>上传服务端源码包</Button>
          </Upload>
          {uploading && (
            <Progress percent={upPct} size="small" style={{ width: 200, margin: 0 }}
              status={upPct >= 100 ? "active" : "normal"} />
          )}
        </Space>
        <Table columns={pkgCols} dataSource={pkgs} rowKey="id" size="small" pagination={false} loading={loading} />
      </Card>

      <Card size="small" title="API 服务端二进制（zephdesk-server-pro）" style={{ marginTop: 16 }}>
        <Alert type="info" showIcon style={{ marginBottom: 10 }}
          message="上传编译好的 api 可执行文件 → 校验（ELF / x86-64 / --version）→ 构建新 api 镜像 → 重启 api"
          description={
            <div style={{ fontSize: 12 }}>
              <div>· 上传后会校验：ELF 魔数、x86-64 架构、真正跑一次 <code>--version</code>；不通过立即丢弃。</div>
              <div>· 升级时基于当前 api 镜像只替换二进制，保留依赖环境；重启后若未 healthy 会提示。</div>
              <div>· 全程在本机 Docker 内执行，不依赖外部 Harbor。</div>
            </div>
          } />
        <Space style={{ marginBottom: 10 }} align="center">
          <Upload beforeUpload={onUploadApi} showUploadList={false} accept="">
            <Button icon={<UploadOutlined />} loading={uploadingApi}>上传 API 二进制</Button>
          </Upload>
          {uploadingApi && (
            <Progress percent={upPct} size="small" style={{ width: 200, margin: 0 }}
              status={upPct >= 100 ? "active" : "normal"} />
          )}
        </Space>
        <Table columns={apiPkgCols} dataSource={apiPkgs} rowKey="id" size="small" pagination={false} loading={loading} />
      </Card>

      <Card size="small" title="升级任务" style={{ marginTop: 16 }}
        extra={
          <Space>
            <Popconfirm title="确认开始升级 hbbs？会短时断开连接" onConfirm={doUpgrade}>
              <Button type="primary" icon={<CloudUploadOutlined />} loading={busy}>立即升级 hbbs</Button>
            </Popconfirm>
            <Button icon={<ReloadOutlined />} onClick={load} loading={loading} />
          </Space>
        }>
        <Table columns={upCols} dataSource={ups} rowKey="id" size="small" pagination={{ pageSize: 10 }} loading={loading} />
      </Card>

      <Modal open={!!det} title={`升级任务 #${det?.id ?? ""} 日志`} footer={null}
        onCancel={() => setDet(null)} width={800}>
        {det && (
          <div>
            <p>状态：<Tag color={ST_COLOR[det.status] || "default"}>{ST_LABEL[det.status] || det.status}</Tag> {det.message}</p>
            <pre style={{ background: "#f5f5f5", padding: 10, maxHeight: 400, overflow: "auto", whiteSpace: "pre-wrap" }}>
              {det.log || "（无日志）"}
            </pre>
          </div>
        )}
      </Modal>
    </div>
  );
}
