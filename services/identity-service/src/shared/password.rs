use argon2::password_hash::PasswordVerifier;
use argon2::password_hash::phc::PasswordHash;
use argon2::{Argon2, Version};
use platform_core::error::AppError;
pub use platform_core::password::hash_sync as hash_argon2id_sync;
use platform_core::password::{ARGON2_ITERATIONS, ARGON2_MEMORY_KIB, ARGON2_PARALLELISM};
use rand::RngExt as _;

const READABLE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerifyOutcome {
    pub valid: bool,
    pub needs_rehash: bool,
}

#[derive(Clone)]
pub struct PasswordHasher {
    core: platform_core::password::PasswordHasher,
}

impl PasswordHasher {
    pub fn new(max_concurrency: usize) -> Self {
        Self {
            core: platform_core::password::PasswordHasher::new(max_concurrency),
        }
    }

    pub async fn hash(&self, plaintext: &str) -> Result<String, AppError> {
        self.core.hash(plaintext).await
    }

    pub async fn hash_if_idle(&self, plaintext: &str) -> Result<Option<String>, AppError> {
        self.core.hash_if_idle(plaintext).await
    }

    pub async fn verify(
        &self,
        plaintext: &str,
        stored_hash: &str,
    ) -> Result<VerifyOutcome, AppError> {
        let plain = plaintext.to_owned();
        let hash = stored_hash.to_owned();
        self.core
            .run_bounded(move || verify_sync(&plain, &hash))
            .await
    }
}

fn verify_sync(plaintext: &str, stored_hash: &str) -> VerifyOutcome {
    if stored_hash.starts_with("$argon2id$") {
        let Ok(parsed) = PasswordHash::new(stored_hash) else {
            return VerifyOutcome {
                valid: false,
                needs_rehash: false,
            };
        };
        let valid = Argon2::default()
            .verify_password(plaintext.as_bytes(), &parsed)
            .is_ok();
        let needs_rehash = valid && argon2_needs_rehash(&parsed);
        return VerifyOutcome {
            valid,
            needs_rehash,
        };
    }

    if is_valid_bcrypt_format(stored_hash) {
        let valid = bcrypt::verify(plaintext, stored_hash).unwrap_or(false);
        return VerifyOutcome {
            valid,
            needs_rehash: valid,
        };
    }

    VerifyOutcome {
        valid: false,
        needs_rehash: false,
    }
}

fn argon2_needs_rehash(parsed: &PasswordHash) -> bool {
    let version_ok = parsed.version == Some(Version::V0x13 as u32);
    let m_ok = parsed.params.get("m").and_then(|v| v.decimal().ok()) == Some(ARGON2_MEMORY_KIB);
    let t_ok = parsed.params.get("t").and_then(|v| v.decimal().ok()) == Some(ARGON2_ITERATIONS);
    let p_ok = parsed.params.get("p").and_then(|v| v.decimal().ok()) == Some(ARGON2_PARALLELISM);
    !(version_ok && m_ok && t_ok && p_ok)
}

fn is_valid_bcrypt_format(hash: &str) -> bool {
    hash.is_ascii()
        && hash.len() == 60
        && (hash.starts_with("$2a$") || hash.starts_with("$2b$") || hash.starts_with("$2y$"))
}

pub fn validate_provisioned_hash(hash: &str) -> Result<(), AppError> {
    if hash.starts_with("$argon2id$") && PasswordHash::new(hash).is_ok() {
        return Ok(());
    }
    if is_valid_bcrypt_format(hash) {
        return Ok(());
    }
    Err(AppError::bad_request("INVALID_PASSWORD_HASH"))
}

pub fn random_readable_password() -> String {
    let mut rng = rand::rng();
    let mut out = String::with_capacity(16);
    for _ in 0..16 {
        let idx = rng.random_range(0..READABLE_ALPHABET.len());
        out.push(char::from(READABLE_ALPHABET[idx]));
    }
    out
}
