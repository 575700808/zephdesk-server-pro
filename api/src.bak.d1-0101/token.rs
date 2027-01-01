use base64::Engine;
use sha2::{Digest, Sha256};

/// 生成 API Token：32 字节随机 → base64url 无填充
/// 返回 (plain, prefix, hash)
pub fn generate_token() -> (String, String, String) {
    let raw: [u8; 32] = rand_bytes();
    let plain = format!("rdt_{}", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(raw));
    let prefix: String = plain.chars().take(12).collect();
    let hash = hash_token(&plain);
    (plain, prefix, hash)
}

/// sha256 hex
pub fn hash_token(plain: &str) -> String {
    let mut h = Sha256::new();
    h.update(plain.as_bytes());
    hex::encode(h.finalize())
}

fn rand_bytes() -> [u8; 32] {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let mut out = [0u8; 32];
    // 走 getrandom 若可用，否则退回 UUID v4 拼随机
    if getrandom(&mut out).is_ok() {
        return out;
    }
    for chunk in out.chunks_mut(16) {
        let mut h = RandomState::new().build_hasher();
        h.write_u64(uuid::Uuid::new_v4().as_u128() as u64);
        h.write_u64(uuid::Uuid::new_v4().as_u128() as u64);
        let v = h.finish().to_le_bytes();
        chunk.copy_from_slice(&v[..chunk.len()]);
    }
    out
}

fn getrandom(buf: &mut [u8]) -> Result<(), ()> {
    use std::fs::File;
    use std::io::Read;
    let mut f = File::open("/dev/urandom").map_err(|_| ())?;
    f.read_exact(buf).map_err(|_| ())?;
    Ok(())
}
