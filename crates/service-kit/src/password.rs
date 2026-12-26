use std::sync::Arc;

use argon2::password_hash::PasswordHasher as _;
use argon2::{Algorithm, Argon2, Params, Version};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::Rng as _;
use tokio::sync::Semaphore;

use crate::error::AppError;

pub const ARGON2_MEMORY_KIB: u32 = 19_456;
pub const ARGON2_ITERATIONS: u32 = 2;
pub const ARGON2_PARALLELISM: u32 = 1;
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

    pub async fn hash(&self, plaintext: &str) -> Result<String, AppError> {
        let owned = plaintext.to_owned();
        self.run_bounded(move || hash_sync(&owned)).await?
    }

    pub async fn hash_if_idle(&self, plaintext: &str) -> Result<Option<String>, AppError> {
        if self.semaphore.available_permits() == 0 {
            return Ok(None);
        }
        self.hash(plaintext).await.map(Some)
    }

    pub async fn run_bounded<T: Send + 'static>(
        &self,
        job: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, AppError> {
        let permit = Arc::clone(&self.semaphore)
            .acquire_owned()
            .await
            .map_err(|_| AppError::internal("password semaphore closed"))?;
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            job()
        })
        .await
        .map_err(|err| AppError::internal(format!("password task failed: {err}")))
    }
}

pub fn hash_sync(plaintext: &str) -> Result<String, AppError> {
    let params = Params::new(
        ARGON2_MEMORY_KIB,
        ARGON2_ITERATIONS,
        ARGON2_PARALLELISM,
        None,
    )
    .map_err(|err| AppError::internal(format!("argon2 params invalid: {err}")))?;
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password(plaintext.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|err| AppError::internal(format!("argon2 hashing failed: {err}")))
}

pub fn random_password() -> String {
    let mut bytes = [0_u8; RANDOM_PASSWORD_BYTES];
    rand::rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}
