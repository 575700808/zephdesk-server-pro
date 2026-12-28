import React, { useEffect, useState, useCallback } from "react";
import {
  Card, Form, Input, Button, message, Upload, Space, Table, Tag, Modal,
  Typography, Popconfirm, Select, Alert, Progress, Row, Col,
} from "antd";
import {
  UploadOutlined, ReloadOutlined, PlusOutlined, DownloadOutlined,
  ThunderboltOutlined, DeleteOutlined, CheckOutlined,
} from "@ant-design/icons";

const { Text, Title } = Typography;

const authHeaders = () => ({ Authorization: `Bearer ${localStorage.getItem("rd-token") || ""}` });

const apiCall = (path: string, opts: any = {}) =>
  fetch(path, {
    method: opts.method || "GET",
    headers: { "Content-Type": "application/json", ...authHeaders() },
    body: opts.body ? JSON.stringify(opts.body) : undefined,
  }).then(r => r.json());

function b64FromFile(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const fr = new FileReader();
    fr.onload = () => {
      const s = String(fr.result || "");
      const i = s.indexOf(",");
      resolve(i >= 0 ? s.slice(i + 1) : s);
    };
    fr.onerror = reject;
    fr.readAsDataURL(file);
  });
}

interface Pkg {
  id: number; kind: string; version: string; filename: string;
  sha256: string; size_bytes: number; is_active: boolean; created_at: string;
}
interface Machine {
  id: number; name: string; kind: string; host: string; port: number;
  username: string; enabled: boolean; is_active: boolean;
  last_check: string; last_check_at: string | null;
}
interface Job {
  id: number; brand_name: string; platform: string; builder: string; status: string;
  progress: number; message: string; artifact_name: string; artifact_size: number; created_at: string;
  artifacts?: { name: string; size: number; path: string }[];
}

const STATUS_COLOR: Record<string, string> = {
  queued: "default", running: "processing", success: "success", failed: "error",
};
const STATUS_LABEL: Record<string, string> = {
  queued: "排队中", running: "构建中", success: "成功", failed: "失败",
};

function fmtSize(n: number) {
  if (!n) return "-";
  const kb = n / 1024;
  if (kb < 1024) return kb.toFixed(1) + " KB";
  return (kb / 1024).toFixed(1) + " MB";
}

export default function CustomClientsPage() {
  const [form] = Form.useForm();
  const [pkgs, setPkgs] = useState<Pkg[]>([]);
  const [jobs, setJobs] = useState<Job[]>([]);
  const [loading, setLoading] = useState(false);
  const [iconData, setIconData] = useState<string>("");
  const [genText, setGenText] = useState<string>("");
  const [uploading, setUploading] = useState(false);
  const [machines, setMachines] = useState<Machine[]>([]);
  const [mform] = Form.useForm();
  const [editingMid, setEditingMid] = useState(0);
  const [checking, setChecking] = useState(false);
  const [envText, setEnvText] = useState("");

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const [p, j, m] = await Promise.all([
        apiCall("/api/admin/source_pkg/list?kind=client"),
        apiCall("/api/admin/build_job/list?current=1&page_size=50"),
        apiCall("/api/admin/build_machine/list"),
      ]);
      if (m.code === 0) setMachines(m.data.list || []);
      if (p.code === 0) setPkgs((p.data.list || []).filter((x: any) => x.kind === "client"));
      if (j.code === 0) setJobs(j.data.list || []);
    } catch (e: any) { message.error(e.message); }
    finally { setLoading(false); }
  }, []);

  useEffect(() => {
    load();
    apiCall("/api/admin/custom_client/template").then(r => {
      if (r.code === 0 && r.data) {
        form.setFieldsValue({
          host: r.data.host || "",
          key: r.data.key || "",
          api_server: r.data.api_server || "",
          relay_server: r.data.relay_server || "",
        });
      }
    }).catch(() => {});
  }, [load]);

  const onUploadPkg = async (file: File, kind: string) => {
    if (file.size > 200 * 1024 * 1024) {
      message.error("文件超过 200MB 限制");
      return false;
    }
    setUploading(true);
    try {
      const b64 = await b64FromFile(file);
      const version = kind === "client" ? "1.5.5" : "1.1.16";
      const r = await apiCall("/api/admin/source_pkg/upload", {
        method: "POST",
        body: { kind, version, filename: file.name, data_base64: b64 },
      });
      if (r.code === 0) { message.success("源码包上传成功"); load(); }
      else message.error(r.message || "上传失败");
    } catch (e: any) { message.error(e.message); }
    finally { setUploading(false); }
    return false;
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

  const doGenerate = async () => {
    const v = await form.validateFields().catch(() => null);
    if (!v) return;
    const r = await apiCall("/api/admin/custom_client/generate", {
      method: "POST",
      body: {
        host: v.host || "", key: v.key || "",
        api_server: v.api_server || "", relay_server: v.relay_server || "",
      },
    });
    if (r.code === 0) setGenText(r.data.config_string || "");
    else message.error(r.message || "生成失败");
  };

  const doCreate = async () => {
    const v = await form.validateFields().catch(() => null);
    if (!v) return;
    if (!v.brand_name) { message.warning("请填写品牌名"); return; }
    const r = await apiCall("/api/admin/build_job/create", {
      method: "POST",
      body: {
        brand_name: v.brand_name,
        brand_icon: iconData,
        platform: v.platform || "windows",
        builder: v.builder || "local",
        host: v.host || "", key: v.key || "",
        api_server: v.api_server || "", relay_server: v.relay_server || "",
      },
    });
    if (r.code === 0) { message.success("构建任务已创建（排队中）"); load(); }
    else message.error(r.message || "创建失败");
  };

  const delJob = async (id: number) => {
    const r = await apiCall("/api/admin/build_job/delete", { method: "POST", body: { id } });
    if (r.code === 0) { message.success("已删除"); load(); }
    else message.error(r.message || "删除失败");
  };

  const saveMachine = async () => {
    const v = await mform.validateFields().catch(() => null);
    if (!v) return;
    const r = await apiCall("/api/admin/build_machine/save", {
      method: "POST",
      body: { id: editingMid, ...v },
    });
    if (r.code === 0) { message.success("构建机已保存"); setEditingMid(0); mform.resetFields(); load(); }
    else message.error(r.message || "保存失败");
  };

  const testMachine = async (id: number) => {
    setChecking(true);
    try {
      const r = await apiCall("/api/admin/build_machine/test", { method: "POST", body: { id } });
      const ok = r?.data?.ok;
      const msg = r?.data?.message || r?.message || "";
      if (ok) message.success("SSH 连通"); else message.error(msg || "连接失败");
      load();
    } catch (e: any) { message.error(e.message); }
    finally { setChecking(false); }
  };

  const checkEnv = async (id: number) => {
    setChecking(true);
    try {
      const r = await apiCall("/api/admin/build_machine/check_env", { method: "POST", body: { id } });
      setEnvText(r?.data?.detail || r?.message || "");
      if (r?.data?.ok) message.success("环境自检完成"); else message.warning("自检有缺失，请看详情");
    } catch (e: any) { message.error(e.message); }
    finally { setChecking(false); }
  };

  const delMachine = async (id: number) => {
    const r = await apiCall("/api/admin/build_machine/delete", { method: "POST", body: { id } });
    if (r.code === 0) { message.success("已删除"); load(); }
    else message.error(r.message || "删除失败");
  };

  const pkgCols: any[] = [
    { title: "ID", dataIndex: "id", width: 60 },
    {
      title: "类型", dataIndex: "kind", width: 100,
      render: (k: string) => <Tag color={k === "client" ? "blue" : "purple"}>{k === "client" ? "客户端" : "server"}</Tag>,
    },
    { title: "版本", dataIndex: "version", width: 90 },
    { title: "文件名", dataIndex: "filename", ellipsis: true },
    { title: "大小", dataIndex: "size_bytes", width: 90, render: (n: number) => fmtSize(n) },
    {
      title: "当前", dataIndex: "is_active", width: 90,
      render: (v: boolean, r: Pkg) => v
        ? <Tag color="green"><CheckOutlined /> 使用中</Tag>
        : <Button size="small" onClick={() => setActive(r.id)}>设为当前</Button>,
    },
    {
      title: "操作", key: "action", width: 100,
      render: (_: any, r: Pkg) => (
        <Popconfirm title="确认删除？" onConfirm={() => delPkg(r.id)}>
          <a style={{ color: "#ff4d4f" }}>删除</a>
        </Popconfirm>
      ),
    },
  ];

  const machineCols: any[] = [
    { title: "名称", dataIndex: "name", ellipsis: true },
    { title: "类型", dataIndex: "kind", width: 90, render: (k: string) => <Tag>{k === "windows" ? "Windows" : "Linux"}</Tag> },
    { title: "地址", key: "addr", width: 170, render: (_: any, r: Machine) => `${r.host}:${r.port}` },
    { title: "用户名", dataIndex: "username", width: 110 },
    {
      title: "上次检查", dataIndex: "last_check", ellipsis: true,
      render: (t: string) => t ? <Text type={t.includes("连") ? undefined : "danger"}>{t}</Text> : <Text type="secondary">未检查</Text>,
    },
    {
      title: "操作", key: "action", width: 220,
      render: (_: any, r: Machine) => (
        <Space size={6}>
          <a onClick={() => testMachine(r.id)}>测试连接</a>
          <a onClick={() => checkEnv(r.id)}>环境自检</a>
          <Popconfirm title="确认删除？" onConfirm={() => delMachine(r.id)}>
            <a style={{ color: "#ff4d4f" }}>删除</a>
          </Popconfirm>
        </Space>
      ),
    },
  ];

  const jobCols: any[] = [
    { title: "ID", dataIndex: "id", width: 60 },
    { title: "品牌名", dataIndex: "brand_name", ellipsis: true },
    { title: "平台", dataIndex: "platform", width: 90 },
    {
      title: "构建方式", dataIndex: "builder", width: 120,
      render: (b: string) => b === "github"
        ? <Tag color="geekblue">GitHub Actions</Tag>
        : <Tag>本地构建机</Tag>,
    },
    {
      title: "状态", dataIndex: "status", width: 140,
      render: (s: string, r: Job) => (
        <span>
          <Tag color={STATUS_COLOR[s] || "default"}>{STATUS_LABEL[s] || s}</Tag>
          {s === "running" && <Progress percent={r.progress || 0} size="small" style={{ width: 60, display: "inline-block" }} />}
        </span>
      ),
    },
    {
      title: "产物", dataIndex: "artifact_name", ellipsis: true,
      render: (v: string, r: Job) => {
        const arts = (r.artifacts && r.artifacts.length) ? r.artifacts : (v ? [{ name: v, size: r.artifact_size, path: "" }] : []);
        if (!arts.length) return "-";
        return (
          <Space wrap size={4}>
            {arts.map((a) => (
              <a key={a.name} href={`/api/admin/build_job/download/${r.id}?name=${encodeURIComponent(a.name)}`} target="_blank" rel="noreferrer">
                <DownloadOutlined /> {a.name}
              </a>
            ))}
          </Space>
        );
      },
    },
    {
      title: "操作", key: "action", width: 180,
      render: (_: any, r: Job) => (
        <Space size={6}>
          {r.status === "success" && (
            <a href={`/api/admin/build_job/download/${r.id}`} target="_blank" rel="noreferrer">
              <DownloadOutlined /> 下载
            </a>
          )}
          <Popconfirm title="确认删除？" onConfirm={() => delJob(r.id)}>
            <a style={{ color: "#ff4d4f" }}>删除</a>
          </Popconfirm>
        </Space>
      ),
    },
  ];

  return (
    <div>
      <Card size="small" title="构建机设置（本地自建）"
        extra={<Button icon={<ReloadOutlined />} onClick={load} loading={loading} />}>
        <Alert type="info" showIcon style={{ marginBottom: 10 }}
          message="所有平台（Windows / Linux / Android）均需外部构建机，不再支持本机构建。"
          description={
            <div style={{ fontSize: 12 }}>
              <div>· <b>Windows 构建机</b>：Windows Server 2022 / 4C8G / 80G 磁盘 / 自行安装 SSH。</div>
              <div>· <b>Linux 构建机</b>：Linux（Ubuntu 建议）/ 装好 flutter + rustc + 依赖，或直接用 RustDesk 官方 Dockerfile 建镜像。</div>
              <div>· <b>Android 构建机</b>：Windows 或 Linux 均可，需装 JDK + Android SDK/NDK + Gradle。</div>
              <div>· 填好点「测试连接」验证 SSH，点「环境自检」看缺哪些工具链。</div>
            </div>
          } />
        <Table columns={machineCols} dataSource={machines} rowKey="id" size="small" pagination={false} loading={loading} />
        <Form form={mform} layout="inline" style={{ marginTop: 12, rowGap: 8 }}>
          <Form.Item name="name" rules={[{ required: true, message: "名称" }]}>
            <Input placeholder="构建机名称" style={{ width: 140 }} />
          </Form.Item>
          <Form.Item name="kind" initialValue="windows">
            <Select style={{ width: 120 }} options={[
              { value: "windows", label: "Windows" },
              { value: "linux", label: "Linux" },
            ]} />
          </Form.Item>
          <Form.Item name="host" rules={[{ required: true, message: "地址" }]}>
            <Input placeholder="10.1.1.138" style={{ width: 150 }} />
          </Form.Item>
          <Form.Item name="port" initialValue={22}>
            <Input placeholder="22" style={{ width: 70 }} />
          </Form.Item>
          <Form.Item name="username" rules={[{ required: true, message: "用户名" }]}>
            <Input placeholder="administrator" style={{ width: 130 }} />
          </Form.Item>
          <Form.Item name="password" rules={[{ required: true, message: "密码" }]}>
            <Input.Password placeholder="密码" style={{ width: 140 }} />
          </Form.Item>
          <Form.Item>
            <Space>
              <Button type="primary" onClick={saveMachine}>保存构建机</Button>
              {editingMid > 0 && <Button onClick={() => { setEditingMid(0); mform.resetFields(); }}>取消</Button>}
            </Space>
          </Form.Item>
        </Form>
        {envText && (
          <div style={{ marginTop: 10 }}>
            <Text type="secondary">环境自检结果：</Text>
            <pre style={{ background: "#f5f5f5", padding: 10, marginTop: 4, whiteSpace: "pre-wrap" }}>{envText}</pre>
          </div>
        )}
      </Card>

      <Card size="small" title="客户端源码包"
        extra={<Button icon={<ReloadOutlined />} onClick={load} loading={loading} />}>
        <Alert type="info" showIcon style={{ marginBottom: 10 }}
          message="上传 rustdesk 客户端源码包 → 选中品牌与配置生成客户端安装包。服务端（hbbs）升级请到「服务端升级」页面。" />
        <Space wrap style={{ marginBottom: 10 }}>
          <Upload beforeUpload={(f) => onUploadPkg(f as File, "client")} showUploadList={false} accept=".zip,.tar.gz,.tgz">
            <Button icon={<UploadOutlined />} loading={uploading}>上传客户端源码包</Button>
          </Upload>
        </Space>
        <Table columns={pkgCols} dataSource={pkgs} rowKey="id" size="small" pagination={false} loading={loading} />
      </Card>

      <Card size="small" title="生成自定义客户端" style={{ marginTop: 16 }}>
        <Form form={form} layout="vertical">
          <Row gutter={16}>
            <Col span={12}>
              <Form.Item name="brand_name" label="品牌名" rules={[{ required: true, message: "请输入品牌名" }]}>
                <Input placeholder="例如：ZephDesk" />
              </Form.Item>
            </Col>
            <Col span={12}>
              <Form.Item name="platform" label="目标系统" initialValue="windows">
                <Select options={[
                  { value: "windows", label: "Windows" },
                  { value: "android", label: "Android" },
                  { value: "linux", label: "Linux" },
                  { value: "macos", label: "macOS" },
                ]} />
              </Form.Item>
            </Col>
            <Col span={12}>
              <Form.Item name="builder" label="构建方式" initialValue="local"
                tooltip="本地自建：走内网 Windows 构建机（10.1.1.138）；GitHub Actions：需在 GitHub 配置仓库与 token">
                <Select options={[
                  { value: "local", label: "本地自建构建机（推荐）" },
                  { value: "github", label: "GitHub Actions" },
                ]} />
              </Form.Item>
            </Col>
          </Row>
          <Form.Item label="图标（可选）">
            <Upload beforeUpload={async (f) => {
              const b64 = await b64FromFile(f as File);
              setIconData(b64);
              message.success("图标已选");
              return false;
            }} showUploadList={false} accept="image/*">
              <Button icon={<UploadOutlined />}>选择图标</Button>
            </Upload>
            {iconData && <Tag color="green" style={{ marginLeft: 8 }}>已选图标</Tag>}
          </Form.Item>
          <Row gutter={16}>
            <Col span={12}>
              <Form.Item name="host" label="ID Server"><Input placeholder="10.1.1.132:21116" /></Form.Item>
            </Col>
            <Col span={12}>
              <Form.Item name="key" label="Key"><Input placeholder="public key" /></Form.Item>
            </Col>
            <Col span={12}>
              <Form.Item name="api_server" label="API Server"><Input placeholder="http://10.1.1.132:21114" /></Form.Item>
            </Col>
            <Col span={12}>
              <Form.Item name="relay_server" label="Relay Server"><Input placeholder="10.1.1.132:21117" /></Form.Item>
            </Col>
          </Row>
          <Space>
            <Button icon={<ThunderboltOutlined />} onClick={doGenerate}>生成配置串</Button>
            <Button type="primary" icon={<PlusOutlined />} onClick={doCreate}>创建构建任务</Button>
          </Space>
        </Form>
        {genText && (
          <div style={{ marginTop: 12 }}>
            <Text type="secondary">配置串（客户端可导入）：</Text>
            <pre style={{ background: "#f5f5f5", padding: 10, marginTop: 4, whiteSpace: "pre-wrap" }}>{genText}</pre>
          </div>
        )}
      </Card>

      <Card size="small" title="构建任务" style={{ marginTop: 16 }}
        extra={<Button icon={<ReloadOutlined />} onClick={load} loading={loading} />}>
        <Table columns={jobCols} dataSource={jobs} rowKey="id" size="small"
          pagination={{ pageSize: 10 }} loading={loading} />
      </Card>
    </div>
  );
}
