use std::sync::Arc;

use argon2::password_hash::{PasswordHasher as _, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};
use platform_core::error::AppError;
use rand::rngs::OsRng;
use tokio::sync::Semaphore;

const ARGON2_M_COST: u32 = 19_456;
const ARGON2_T_COST: u32 = 2;
const ARGON2_P_COST: u32 = 1;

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
}

pub fn hash_argon2id_sync(plaintext: &str) -> Result<String, AppError> {
    let params = Params::new(ARGON2_M_COST, ARGON2_T_COST, ARGON2_P_COST, None)
        .map_err(|err| AppError::internal(err.to_string()))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let salt = SaltString::generate(&mut OsRng);
    argon2
        .hash_password(plaintext.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|err| AppError::internal(err.to_string()))
}

#[cfg(test)]
mod tests {
    use argon2::password_hash::PasswordHash;
    use argon2::{Argon2, PasswordVerifier};

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[tokio::test]
    async fn hashes_with_argon2id_m19456_t2_p1_and_verifies() -> TestResult {
        let hasher = PasswordHasher::new(2);
        let digest = hasher.hash("PpdbRahasia123!").await?;
        assert!(
            digest.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"),
            "unexpected hash format: {digest}"
        );
        let parsed = PasswordHash::new(&digest).map_err(|err| err.to_string())?;
        assert!(
            Argon2::default()
                .verify_password(b"PpdbRahasia123!", &parsed)
                .is_ok()
        );
        Ok(())
    }
}
