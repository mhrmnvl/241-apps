pub mod cookies;
pub mod identity_port;
pub mod jwt;
pub mod password;
pub mod rate_limit;
pub mod s3_presign;
pub mod same_origin;
pub mod upload;

use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

pub fn sha256_hex(raw: &str) -> String {
    format!("{:x}", Sha256::digest(raw.as_bytes()))
}

pub fn constant_time_eq(left: &str, right: &str) -> bool {
    let a = Sha256::digest(left.as_bytes());
    let b = Sha256::digest(right.as_bytes());
    bool::from(a.ct_eq(&b))
}
