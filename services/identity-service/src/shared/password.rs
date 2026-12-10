use std::sync::Arc;

use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher as _, PasswordVerifier, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};
use platform_core::error::AppError;
use rand::Rng;
use tokio::sync::Semaphore;

const ARGON2_M_COST: u32 = 19_456;
const ARGON2_T_COST: u32 = 2;
const ARGON2_P_COST: u32 = 1;
const READABLE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerifyOutcome {
    pub valid: bool,
    pub needs_rehash: bool,
}

#[derive(Clone)]
pub struct PasswordHasher {
    semaphore: Arc<Semaphore>,
}

impl PasswordHasher {
    pub fn new(max_concurrency: usize) -> Self {
        Self {
            semaphore: Arc::new(Semaphore::new(max_concurrency.max(1))),
        }
    }

    pub async fn hash(&self, plaintext: &str) -> Result<String, AppError> {
        let permit = self
            .semaphore
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| AppError::internal("password semaphore closed"))?;
        let owned = plaintext.to_owned();
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            hash_argon2id_sync(&owned)
        })
        .await
        .map_err(|err| AppError::internal(err.to_string()))?
    }

    pub async fn verify(
        &self,
        plaintext: &str,
        stored_hash: &str,
    ) -> Result<VerifyOutcome, AppError> {
        let permit = self
            .semaphore
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| AppError::internal("password semaphore closed"))?;
        let plain = plaintext.to_owned();
        let hash = stored_hash.to_owned();
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            verify_sync(&plain, &hash)
        })
        .await
        .map_err(|err| AppError::internal(err.to_string()))
    }
}

pub fn hash_argon2id_sync(plaintext: &str) -> Result<String, AppError> {
    let params = Params::new(ARGON2_M_COST, ARGON2_T_COST, ARGON2_P_COST, None)
        .map_err(|err| AppError::internal(err.to_string()))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let salt = SaltString::generate(&mut OsRng);
    argon2
        .hash_password(plaintext.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|err| AppError::internal(err.to_string()))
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

fn argon2_needs_rehash(parsed: &PasswordHash<'_>) -> bool {
    let version_ok = parsed.version == Some(Version::V0x13 as u32);
    let m_ok = parsed.params.get("m").and_then(|v| v.decimal().ok()) == Some(ARGON2_M_COST);
    let t_ok = parsed.params.get("t").and_then(|v| v.decimal().ok()) == Some(ARGON2_T_COST);
    let p_ok = parsed.params.get("p").and_then(|v| v.decimal().ok()) == Some(ARGON2_P_COST);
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
    Err(AppError::bad_request_code(
        "INVALID_PASSWORD_HASH",
        "Format hash kata sandi tidak valid",
    ))
}

pub fn random_readable_password() -> String {
    let mut rng = rand::rngs::OsRng;
    let mut out = String::with_capacity(10);
    for _ in 0..10 {
        let idx = rng.gen_range(0..READABLE_ALPHABET.len());
        out.push(char::from(READABLE_ALPHABET[idx]));
    }
    out
}
