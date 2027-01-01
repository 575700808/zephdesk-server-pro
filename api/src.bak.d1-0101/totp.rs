use hmac::{Hmac, Mac};
use sha1::Sha1;

/// 生成 Base32 TOTP secret（20 字节随机）
pub fn new_secret() -> String {
    let mut raw = [0u8; 20];
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        use std::io::Read;
        let _ = f.read_exact(&mut raw);
    }
    base32::encode(base32::Alphabet::Rfc4648 { padding: false }, &raw)
}

/// 生成当前时间的 TOTP（6 位）
pub fn totp(secret_b32: &str, timestamp: i64) -> String {
    let key = match base32::decode(base32::Alphabet::Rfc4648 { padding: false }, secret_b32) {
        Some(k) if !k.is_empty() => k,
        _ => return String::new(),
    };
    let counter = (timestamp / 30) as u64;
    let mut h = Hmac::<Sha1>::new_from_slice(&key).expect("hmac");
    h.update(&counter.to_be_bytes());
    let result = h.finalize().into_bytes();
    let offset = (result[19] & 0x0f) as usize;
    let code = ((result[offset] as u32 & 0x7f) << 24)
        | ((result[offset + 1] as u32) << 16)
        | ((result[offset + 2] as u32) << 8)
        | (result[offset + 3] as u32);
    format!("{:06}", code % 1_000_000)
}

/// 校验 TOTP（容忍 ±1 个周期）
pub fn verify(secret_b32: &str, code: &str) -> bool {
    let now = chrono::Utc::now().timestamp();
    for i in -1..=1 {
        if totp(secret_b32, now + i * 30) == code {
            return true;
        }
    }
    false
}
