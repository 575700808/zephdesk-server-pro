//! 构建机密码加密（AES-256-GCM）
//! 主密钥：环境变量 RD_BUILD_KEY（32 字节 base64 或 64 位 hex）。未配置时退化为明文存储（前缀 "plain:"）。
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use base64::Engine as _;
use rand::RngCore;

const PREFIX: &str = "enc:v1:";

/// 读取主密钥（32 字节）。未配置返回 None。
fn master_key() -> Option<[u8; 32]> {
    let raw = std::env::var("RD_BUILD_KEY").ok()?;
    let raw = raw.trim().to_string();
    if raw.is_empty() { return None; }
    // hex 64 位
    if raw.len() == 64 {
        let mut k = [0u8; 32];
        for i in 0..32 {
            k[i] = u8::from_str_radix(&raw[i * 2..i * 2 + 2], 16).ok()?;
        }
        return Some(k);
    }
    // base64
    let dec = base64::engine::general_purpose::STANDARD.decode(raw.as_bytes()).ok()?;
    if dec.len() == 32 {
        let mut k = [0u8; 32];
        k.copy_from_slice(&dec);
        return Some(k);
    }
    // 32 位原始串
    if raw.len() == 32 {
        let mut k = [0u8; 32];
        k.copy_from_slice(raw.as_bytes());
        return Some(k);
    }
    None
}

/// 加密：返回 "enc:v1:<base64(nonce||ciphertext)>"；没配主密钥则原样返回。
pub fn encrypt_password(plain: &str) -> String {
    if plain.is_empty() { return String::new(); }
    // 已经加密的不重复加密
    if plain.starts_with(PREFIX) { return plain.to_string(); }
    let Some(key) = master_key() else { return plain.to_string(); };
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key));
    let mut nonce_bytes = [0u8; 12];
    let mut rng = rand::thread_rng();
    rng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);
    match cipher.encrypt(nonce, plain.as_bytes()) {
        Ok(ct) => {
            let mut buf = Vec::with_capacity(12 + ct.len());
            buf.extend_from_slice(&nonce_bytes);
            buf.extend_from_slice(&ct);
            format!("{}{}", PREFIX, base64::engine::general_purpose::STANDARD.encode(buf))
        }
        Err(_) => plain.to_string(),
    }
}

/// 解密：若带 enc:v1: 前缀则解密，否则当明文原样返回。
pub fn decrypt_password(stored: &str) -> String {
    if stored.is_empty() { return String::new(); }
    if !stored.starts_with(PREFIX) { return stored.to_string(); }
    let Some(key) = master_key() else { return stored.to_string(); };
    let b64 = &stored[PREFIX.len()..];
    let Ok(buf) = base64::engine::general_purpose::STANDARD.decode(b64.as_bytes()) else { return stored.to_string(); };
    if buf.len() < 12 + 16 { return stored.to_string(); }
    let nonce = Nonce::from_slice(&buf[..12]);
    let ct = &buf[12..];
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key));
    match cipher.decrypt(nonce, ct) {
        Ok(pt) => String::from_utf8_lossy(&pt).to_string(),
        Err(_) => stored.to_string(),
    }
}

/// 是否已加密
pub fn is_encrypted(s: &str) -> bool { s.starts_with(PREFIX) }
