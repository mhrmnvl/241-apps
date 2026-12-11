pub mod cookies;
pub mod identity_port;
pub mod jwt;
pub mod password;
pub mod rate_limit;
pub mod s3_presign;
pub mod same_origin;
pub mod upload;

use std::fmt::Write as _;

use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

pub fn sha256_bytes_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

pub fn sha256_hex(raw: &str) -> String {
    sha256_bytes_hex(raw.as_bytes())
}

pub fn constant_time_eq(left: &str, right: &str) -> bool {
    let a = Sha256::digest(left.as_bytes());
    let b = Sha256::digest(right.as_bytes());
    bool::from(a.ct_eq(&b))
}
