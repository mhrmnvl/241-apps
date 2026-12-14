use std::fmt;

use aws_lc_rs::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use aws_lc_rs::rand::{SecureRandom, SystemRandom};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use platform_core::error::AppError;

const VERSION: &str = "v1";

#[derive(Clone)]
pub struct RdmCredentialCipher {
    key: [u8; 32],
}

impl fmt::Debug for RdmCredentialCipher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RdmCredentialCipher")
            .field("key", &"[REDACTED]")
            .finish()
    }
}

impl RdmCredentialCipher {
    pub fn new(key: [u8; 32]) -> Self {
        Self { key }
    }

    fn opening_key(&self) -> Result<LessSafeKey, AppError> {
        let unbound = UnboundKey::new(&AES_256_GCM, &self.key)
            .map_err(|_| AppError::internal("failed to initialize RDM cipher key"))?;
        Ok(LessSafeKey::new(unbound))
    }

    pub fn encrypt(&self, plain: &str) -> Result<String, AppError> {
        let mut iv = [0_u8; NONCE_LEN];
        SystemRandom::new()
            .fill(&mut iv)
            .map_err(|_| AppError::internal("failed to generate RDM cipher nonce"))?;
        let key = self.opening_key()?;
        let nonce = Nonce::assume_unique_for_key(iv);
        let mut buf = plain.as_bytes().to_vec();
        let tag = key
            .seal_in_place_separate_tag(nonce, Aad::empty(), &mut buf)
            .map_err(|_| AppError::internal("failed to encrypt RDM credential"))?;
        Ok(format!(
            "{VERSION}.{}.{}.{}",
            BASE64.encode(iv),
            BASE64.encode(tag.as_ref()),
            BASE64.encode(&buf)
        ))
    }

    pub fn decrypt(&self, token: &str) -> Result<String, AppError> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 4
            || parts[0] != VERSION
            || parts[1].is_empty()
            || parts[2].is_empty()
            || parts[3].is_empty()
        {
            return Err(AppError::internal("Unknown RDM credential format"));
        }
        let iv_bytes = BASE64
            .decode(parts[1].as_bytes())
            .map_err(|_| AppError::internal("Invalid RDM credential IV"))?;
        let iv: [u8; NONCE_LEN] = iv_bytes
            .try_into()
            .map_err(|_| AppError::internal("Invalid RDM credential IV length"))?;
        let tag = BASE64
            .decode(parts[2].as_bytes())
            .map_err(|_| AppError::internal("Invalid RDM credential tag"))?;
        if tag.len() != AES_256_GCM.tag_len() {
            return Err(AppError::internal("Invalid RDM credential tag length"));
        }
        let mut combined = BASE64
            .decode(parts[3].as_bytes())
            .map_err(|_| AppError::internal("Invalid RDM credential payload"))?;
        combined.extend_from_slice(&tag);
        let key = self.opening_key()?;
        let plain = key
            .open_in_place(
                Nonce::assume_unique_for_key(iv),
                Aad::empty(),
                &mut combined,
            )
            .map_err(|_| AppError::internal("Failed to decrypt RDM credential"))?;
        String::from_utf8(plain.to_vec())
            .map_err(|_| AppError::internal("Decrypted RDM credential is not valid UTF-8"))
    }
}
