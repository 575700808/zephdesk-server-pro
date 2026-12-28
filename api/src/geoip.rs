// P5-2b GeoIP: DB-IP Lite country mmdb 查询（maxminddb）
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use maxminddb::{geoip2, Reader};

static READER: OnceLock<Option<Arc<Reader<Vec<u8>>>>> = OnceLock::new();

/// mmdb 文件路径：环境变量 GEOIP_MMDB，否则几个默认位置
fn mmdb_path() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("GEOIP_MMDB") {
        let pb = PathBuf::from(p);
        if pb.is_file() {
            return Some(pb);
        }
    }
    for c in ["/app/data/dbip-country-lite.mmdb", "/app/dbip-country-lite.mmdb", "/app/web/dbip-country-lite.mmdb"] {
        let pb = PathBuf::from(c);
        if pb.is_file() {
            return Some(pb);
        }
    }
    None
}

/// 懒加载 reader（失败则永久 None，不报错）
pub fn reader() -> Option<&'static Arc<Reader<Vec<u8>>>> {
    let slot = READER.get_or_init(|| {
        let path = mmdb_path()?;
        match Reader::open_readfile(&path) {
            Ok(r) => {
                tracing::info!("geoip: loaded mmdb {}", path.display());
                Some(Arc::new(r))
            }
            Err(e) => {
                tracing::warn!("geoip: load mmdb failed {}: {e}", path.display());
                None
            }
        }
    });
    slot.as_ref()
}

pub fn is_available() -> bool {
    reader().is_some()
}

/// 把 IP 解析为 ISO 国家码（大写，如 "CN"）。查不到返回 None
pub fn lookup_country(ip: &str) -> Option<String> {
    let ip = ip.trim();
    if ip.is_empty() {
        return None;
    }
    let addr: IpAddr = ip.parse().ok()?;
    let r = reader()?;
    let res = r.lookup(addr).ok()?;
    let rec: Option<geoip2::Country> = res.decode().ok()?;
    let rec = rec?;
    let code = rec.country.iso_code.map(|c| c.to_string());
    code.filter(|c| !c.is_empty()).map(|c| c.to_uppercase())
}
