import React, { useEffect, useState, useCallback } from "react";
import { Card, Table, Typography, Button, message } from "antd";
import { BookOutlined, ReloadOutlined } from "@ant-design/icons";

const { Title } = Typography;

export default function UserAddressBook() {
  const [data, setData] = useState<any[]>([]);
  const [total, setTotal] = useState(0);
  const [loading, setLoading] = useState(false);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const res: any = await fetch("/api/user/address_books?page=1&page_size=50", {
        headers: { Authorization: `Bearer ${localStorage.getItem("rd-token") || ""}` },
      }).then(r => r.json());
      if (res.code === 0) { setData(res.data.list || []); setTotal(res.data.total || 0); }
      else message.error(res.message || "加载失败");
    } catch (e: any) { message.error(e.message || "加载失败"); }
    finally { setLoading(false); }
  }, []);

  useEffect(() => { load(); }, []);

  return (
    <div>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: 12 }}>
        <Title level={4} style={{ margin: 0 }}><BookOutlined /> 我的地址簿（{total}）</Title>
        <Button icon={<ReloadOutlined />} onClick={load}>刷新</Button>
      </div>
      <Card bodyStyle={{ padding: 0 }}>
        <Table rowKey="row_id" dataSource={data} loading={loading} pagination={false} size="middle"
          columns={[
            { title: "ID", dataIndex: "id", width: 130 },
            { title: "主机名", dataIndex: "hostname" },
            { title: "别名", dataIndex: "alias" },
            { title: "用户名", dataIndex: "username" },
          ] as any} />
      </Card>
    </div>
  );
}
