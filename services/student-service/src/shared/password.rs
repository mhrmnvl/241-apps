use std::sync::Arc;

use argon2::password_hash::{PasswordHasher as _, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use platform_core::error::AppError;
use rand::RngCore as _;
use rand::rngs::OsRng;
use tokio::sync::Semaphore;
use tokio::task::spawn_blocking;

const ARGON2_MEMORY_KIB: u32 = 19_456;
const ARGON2_ITERATIONS: u32 = 2;
const ARGON2_PARALLELISM: u32 = 1;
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
        let permit = self
            .semaphore
            .clone()
            .acquire_owned()
            .await
            .map_err(|err| AppError::internal(format!("password semaphore closed: {err}")))?;

        spawn_blocking(move || {
            let _held_permit = permit;
            hash_argon2id(&plaintext)
        })
        .await
        .map_err(|err| AppError::internal(format!("password hash task failed: {err}")))?
    }
}

pub fn random_password() -> String {
    let mut bytes = [0u8; RANDOM_PASSWORD_BYTES];
    OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

fn hash_argon2id(plaintext: &str) -> Result<String, AppError> {
    let params = Params::new(
        ARGON2_MEMORY_KIB,
        ARGON2_ITERATIONS,
        ARGON2_PARALLELISM,
        None,
    )
    .map_err(|err| AppError::internal(format!("invalid argon2 params: {err}")))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let salt = SaltString::generate(&mut OsRng);
    argon2
        .hash_password(plaintext.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|err| AppError::internal(format!("argon2 hash failed: {err}")))
}
