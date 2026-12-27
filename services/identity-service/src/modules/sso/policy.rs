use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};

use crate::catalog;
use crate::modules::auth::session_policy::is_staff;

const READ_BY_OTHER_APPS: [&str; 2] = ["academic-years.read", "semesters.read"];

pub fn can_open_app(app_key: &str, role_codes: &[String], permissions: &[String]) -> bool {
    if !is_staff(role_codes) {
        return false;
    }
    if app_key == "account" {
        return true;
    }
    let Some(meta) = catalog::sso_app_meta(app_key) else {
        return false;
    };
    permissions
        .iter()
        .filter(|code| !READ_BY_OTHER_APPS.contains(&code.as_str()))
        .any(|code| {
            let module = code.split('.').next().unwrap_or("");
            let app = catalog::app_for_module(module);
            meta.permission_apps.iter().any(|wanted| wanted == app)
        })
}

pub fn pkce_s256_challenge(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

pub fn safe_relative_path(raw: Option<&str>) -> Option<&str> {
    let value = raw?;
    if !value.starts_with('/') || value.starts_with("//") || value.starts_with("/\\") {
        return None;
    }
    Some(value)
}

pub fn encode_uri_component(raw: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(raw.len());
    for &b in raw.as_bytes() {
        if b.is_ascii_alphanumeric()
            || matches!(
                b,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            )
        {
            out.push(char::from(b));
        } else {
            out.push('%');
            out.push(char::from(HEX[usize::from(b >> 4)]));
            out.push(char::from(HEX[usize::from(b & 0x0F)]));
        }
    }
    out
}
