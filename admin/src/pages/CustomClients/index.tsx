import React, { useEffect, useState, useCallback } from "react";
import {
  Card, Form, Input, Button, message, Upload, Space, Table, Tag, Modal,
  Typography, Popconfirm, Select, Alert, Progress, Row, Col, Switch,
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

/** 复制到剪贴板：优先 navigator.clipboard，非 https 环境回退 execCommand */
function copyText(text: string): Promise<boolean> {
  return new Promise((resolve) => {
    if (navigator.clipboard && window.isSecureContext) {
      navigator.clipboard.writeText(text).then(() => resolve(true)).catch(() => {
        resolve(legacyCopy(text));
      });
    } else {
      resolve(legacyCopy(text));
    }
  });
}
function legacyCopy(text: string): boolean {
  try {
    const ta = document.createElement("textarea");
    ta.value = text;
    ta.style.position = "fixed";
    ta.style.top = "-9999px";
    document.body.appendChild(ta);
    ta.focus();
    ta.select();
    const ok = document.execCommand("copy");
    document.body.removeChild(ta);
    return ok;
  } catch { return false; }
}

interface Pkg {
  id: number; kind: string; version: string; filename: string;
  sha256: string; size_bytes: number; is_active: boolean; created_at: string;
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
  const [gh, setGh] = useState<any>({});
  const [ghSaving, setGhSaving] = useState(false);
  const [ghGenKey, setGhGenKey] = useState(false);
  const [genText, setGenText] = useState<string>("");
  const [uploading, setUploading] = useState(false);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const [p, j] = await Promise.all([
        apiCall("/api/admin/source_pkg/list?kind=client"),
        apiCall("/api/admin/build_job/list?current=1&page_size=50"),
      ]);
      if (p.code === 0) setPkgs((p.data.list || []).filter((x: any) => x.kind === "client"));
      if (j.code === 0) setJobs(j.data.list || []);
    } catch (e: any) { message.error(e.message); }
    finally { setLoading(false); }
  }, []);

  useEffect(() => {
    load();
    apiCall("/api/admin/github/current").then(r => {
      if (r.code === 0) setGh({ ...(r.data || {}), token_input: "", proxy_pass_input: "" });
    }).catch(() => {});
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
        builder: v.builder || "github",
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


  const jobCols: any[] = [
    { title: "ID", dataIndex: "id", width: 60 },
    { title: "品牌名", dataIndex: "brand_name", ellipsis: true },
    { title: "平台", dataIndex: "platform", width: 90 },
    {
      title: "构建方式", dataIndex: "builder", width: 120,
      render: () => <Tag color="geekblue">GitHub Actions</Tag>,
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
              <Form.Item name="builder" label="构建方式" initialValue="github"
                tooltip="统一走 GitHub Actions：需在下方 GitHub 配置区填仓库与 token">
                <Select options={[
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


      <Card size="small" title="GitHub（构建用）" style={{ marginTop: 16 }}>
        <Space direction="vertical" style={{ width: "100%" }}>
          <Typography.Text type="secondary">
            用于「GitHub Actions」构建方式：触发 workflow、查状态、下载产物。
          </Typography.Text>
          <Space wrap>
            <span>仓库</span>
            <Input style={{ width: 280 }} placeholder="575700808/zephdesk"
              value={gh.repo || ""} onChange={(e) => setGh({ ...gh, repo: e.target.value })} />
          </Space>
          <Space wrap>
            <span>API Token (PAT)</span>
            <Input.Password style={{ width: 280 }}
              placeholder={gh.token_set ? `已设置（${gh.token_mask || "••••"}）` : "ghp_... 或 github_pat_..."}
              value={gh.token_input || ""} onChange={(e) => setGh({ ...gh, token_input: e.target.value })} />
          </Space>
          <Typography.Text type="secondary">
            ⓘ GitHub → Settings → Developer settings → Personal access tokens → Fine-grained：
            勾选 Actions（读+写）；仓库授权到上面的仓库。粘贴到这里，仅存你服务器。
          </Typography.Text>
          <Typography.Text type="secondary">
            ⓘ 源码默认取 releases/latest 页的 Source code (tar.gz)，无需手动上传源码包。
          </Typography.Text>
          <Space wrap>
            <span>默认工作流</span>
            <Input style={{ width: 280 }} placeholder="如 zephdesk-linux.yml"
              value={gh.workflow || ""} onChange={(e) => setGh({ ...gh, workflow: e.target.value })} />
          </Space>

          <div style={{ marginTop: 8 }}>
            <Space>
              <Switch checked={!!gh.proxy_enabled} onChange={(v) => setGh({ ...gh, proxy_enabled: v })} />
              <span>启用代理</span>
              <Typography.Text type="secondary">（不启用 = 直连）</Typography.Text>
            </Space>
          </div>
          <Space wrap>
            <Select style={{ width: 110 }} value={gh.proxy_scheme || "http"}
              onChange={(v) => setGh({ ...gh, proxy_scheme: v })}
              options={[{ value: "http", label: "HTTP" }, { value: "https", label: "HTTPS" }, { value: "socks5", label: "SOCKS5" }]} />
            <Input style={{ width: 150 }} placeholder="地址 10.1.1.180"
              value={gh.proxy_host || ""} onChange={(e) => setGh({ ...gh, proxy_host: e.target.value })} />
            <Input style={{ width: 80 }} placeholder="端口"
              value={gh.proxy_port || ""} onChange={(e) => setGh({ ...gh, proxy_port: Number(e.target.value) || 0 })} />
            <Input style={{ width: 120 }} placeholder="用户名（可空）"
              value={gh.proxy_user || ""} onChange={(e) => setGh({ ...gh, proxy_user: e.target.value })} />
            <Input.Password style={{ width: 140 }}
              placeholder={gh.proxy_pass_set ? "已设置（••••）" : "密码（可空）"}
              value={gh.proxy_pass_input || ""} onChange={(e) => setGh({ ...gh, proxy_pass_input: e.target.value })} />
          </Space>
          <Typography.Text type="secondary">
            ⓘ 协议默认 HTTP；地址里带 scheme（如 socks5://10.1.1.180:7898）时以地址为准。
          </Typography.Text>

          <div style={{ marginTop: 8 }}>
            <Space>
              <Button loading={ghGenKey} onClick={async () => {
                setGhGenKey(true);
                try {
                  const r = await apiCall("/api/admin/github/gen_ssh_key", { method: "POST", body: {} }).then((r:any) => r.data);
                  setGh({ ...gh, ssh_public_key: r?.public_key || "" });
                  message.success("已生成 SSH 密钥（公钥已在下方，复制贴到 GitHub）");
                } catch (e: any) { message.error(e.message); }
                finally { setGhGenKey(false); }
              }}>生成 SSH 密钥</Button>
            </Space>
          </div>
          {(gh.ssh_public_key || gh.ssh_public_key) && (
            <Card size="small" type="inner" title="SSH 公钥（复制 → 贴到 GitHub）">
              <Typography.Paragraph>
                <code style={{ wordBreak: "break-all", fontSize: 12 }}>{gh.ssh_public_key}</code>
              </Typography.Paragraph>
              <Space>
                <Button size="small" onClick={() => {
                  const pk = gh.ssh_public_key || "";
                  copyText(pk).then((ok) => {
                    if (ok) message.success("已复制公钥");
                    else message.warning("浏览器拦截了自动复制，请手动选中公钥复制");
                  });
                }}>复制公钥</Button>
                <Button size="small" onClick={() => window.open("https://github.com/settings/keys", "_blank")}>打开 GitHub SSH keys</Button>
              </Space>
              <div style={{ color: "#888", fontSize: 12, marginTop: 6 }}>
                ① 打开 https://github.com/settings/keys → New SSH key ② 粘贴上面的公钥 → Add SSH key
              </div>
            </Card>
          )}

          <Button type="primary" loading={ghSaving} onClick={async () => {
            setGhSaving(true);
            try {
              await apiCall("/api/admin/github/save", { method: "POST", body: {
                repo: gh.repo || "",
                token: gh.token_input || "",
                workflow: gh.workflow || "",
                proxy_enabled: !!gh.proxy_enabled,
                proxy_scheme: gh.proxy_scheme || "http",
                proxy_host: gh.proxy_host || "",
                proxy_port: Number(gh.proxy_port) || 0,
                proxy_user: gh.proxy_user || "",
                proxy_pass: gh.proxy_pass_input || "",
              } });
              message.success("已保存");
              setGh({ ...gh, token_input: "", proxy_pass_input: "" });
              const c = await apiCall("/api/admin/github/current").then((r:any) => r.data);
              setGh({ ...(c || {}), token_input: "", proxy_pass_input: "" });
            } catch (e: any) { message.error(e.message); }
            finally { setGhSaving(false); }
          }}>保存</Button>
        </Space>
      </Card>
      <Card size="small" title="构建任务" style={{ marginTop: 16 }}
        extra={<Button icon={<ReloadOutlined />} onClick={load} loading={loading} />}>
        <Table columns={jobCols} dataSource={jobs} rowKey="id" size="small"
          pagination={{ pageSize: 10 }} loading={loading} />
      </Card>
    </div>
  );
}
