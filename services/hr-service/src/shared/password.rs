use std::sync::Arc;

use argon2::password_hash::{PasswordHasher as _, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use platform_core::error::AppError;
use rand::RngCore as _;
use rand::rngs::OsRng;
use tokio::sync::Semaphore;

const ARGON2_MEMORY_KIB: u32 = 19_456;
const ARGON2_ITERATIONS: u32 = 2;
const ARGON2_PARALLELISM: u32 = 1;
const SALT_LEN_BYTES: usize = 16;
const RANDOM_PASSWORD_BYTES: usize = 24;

#[derive(Debug, Clone)]
pub struct PasswordHasher {
    semaphore: Arc<Semaphore>,
}

impl PasswordHasher {
    pub fn new(max_concurrency: usize) -> Self {
        Self {
            semaphore: Arc::new(Semaphore::new(max_concurrency.max(1))),
        }
    }

    pub async fn hash(&self, plaintext: String) -> Result<String, AppError> {
        let permit = Arc::clone(&self.semaphore)
            .acquire_owned()
            .await
            .map_err(|err| AppError::internal(format!("password hasher closed: {err}")))?;
        tokio::task::spawn_blocking(move || {
            let result = hash_sync(&plaintext);
            drop(permit);
            result
        })
        .await
        .map_err(|err| AppError::internal(format!("password hash task failed: {err}")))?
    }
}

pub fn random_password() -> String {
    let mut bytes = [0_u8; RANDOM_PASSWORD_BYTES];
    OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

fn hash_sync(plaintext: &str) -> Result<String, AppError> {
    let params = Params::new(
        ARGON2_MEMORY_KIB,
        ARGON2_ITERATIONS,
        ARGON2_PARALLELISM,
        None,
    )
    .map_err(|err| AppError::internal(format!("argon2 params invalid: {err}")))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut salt_bytes = [0_u8; SALT_LEN_BYTES];
    OsRng.fill_bytes(&mut salt_bytes);
    let salt = SaltString::encode_b64(&salt_bytes)
        .map_err(|err| AppError::internal(format!("argon2 salt encode failed: {err}")))?;
    argon2
        .hash_password(plaintext.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|err| AppError::internal(format!("argon2 hashing failed: {err}")))
}
