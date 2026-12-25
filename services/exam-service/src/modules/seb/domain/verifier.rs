use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use utoipa::ToSchema;

use crate::modules::seb::domain::SebConfigRecord;
use crate::modules::seb::domain::builder::sha256_hex;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SebProof {
    pub config_key_hash: String,
    pub page_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SebVerification {
    pub verified: bool,
    pub config_name: Option<String>,
}

impl SebVerification {
    pub const fn not_verified() -> Self {
        Self {
            verified: false,
            config_name: None,
        }
    }
}

pub(crate) fn normalize_allowed_page_url(
    page_url: &str,
    allowed_origins: &[String],
) -> Option<String> {
    let mut parsed = reqwest::Url::parse(page_url).ok()?;
    let origin = parsed.origin().ascii_serialization();
    if !allowed_origins.iter().any(|allowed| allowed == &origin) {
        return None;
    }
    parsed.set_fragment(None);
    Some(parsed.to_string())
}

pub(crate) fn verify_proof_against_configs(
    proof: Option<&SebProof>,
    allowed_origins: &[String],
    active_configs: &[SebConfigRecord],
) -> SebVerification {
    let Some(proof) = proof else {
        return SebVerification::not_verified();
    };
    let Some(url_without_hash) = normalize_allowed_page_url(&proof.page_url, allowed_origins)
    else {
        return SebVerification::not_verified();
    };
    let presented = proof.config_key_hash.to_ascii_lowercase();
    for config in active_configs.iter().filter(|cfg| cfg.is_active) {
        let expected = sha256_hex(format!("{url_without_hash}{}", config.config_key).as_bytes());
        if bool::from(presented.as_bytes().ct_eq(expected.as_bytes())) {
            return SebVerification {
                verified: true,
                config_name: Some(config.name.clone()),
            };
        }
    }
    SebVerification::not_verified()
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;
    use uuid::Uuid;

    use super::*;

    const PAGE: &str = "https://exam.example/my-exams/s1/token";

    fn hash(url: &str, key: &str) -> String {
        sha256_hex(format!("{url}{key}").as_bytes())
    }

    fn cfg(name: &str, key: &str, is_active: bool) -> SebConfigRecord {
        let id = Uuid::new_v4();
        SebConfigRecord {
            id,
            name: name.to_owned(),
            config_key: key.to_owned(),
            storage_key: format!("seb-configs/{id}.seb"),
            is_active,
            created_by_id: Uuid::nil(),
            created_at: Timestamp::now(),
            updated_at: Timestamp::now(),
        }
    }

    #[test]
    fn verifies_matching_lowercase_uppercase_and_fragment_stripped_urls() {
        let key_a = "a".repeat(64);
        let key_b = "b".repeat(64);
        let allowed = vec!["https://exam.example".to_owned()];
        let configs = vec![cfg("Ujian A", &key_a, true), cfg("Ujian B", &key_b, true)];

        let res = verify_proof_against_configs(
            Some(&SebProof {
                config_key_hash: hash(PAGE, &key_a),
                page_url: PAGE.to_owned(),
            }),
            &allowed,
            &configs,
        );
        assert_eq!(
            res,
            SebVerification {
                verified: true,
                config_name: Some("Ujian A".to_owned()),
            }
        );

        let upper = verify_proof_against_configs(
            Some(&SebProof {
                config_key_hash: hash(PAGE, &key_b).to_ascii_uppercase(),
                page_url: format!("{PAGE}#section"),
            }),
            &allowed,
            &configs,
        );
        assert_eq!(
            upper,
            SebVerification {
                verified: true,
                config_name: Some("Ujian B".to_owned()),
            }
        );
    }

    #[test]
    fn rejects_wrong_hash_disallowed_origin_inactive_malformed_and_missing() {
        let key_a = "a".repeat(64);
        let key_b = "b".repeat(64);
        let allowed = vec!["https://exam.example".to_owned()];
        let configs = vec![cfg("Ujian A", &key_a, true), cfg("Lama", &key_b, false)];

        assert_eq!(
            verify_proof_against_configs(None, &allowed, &configs),
            SebVerification::not_verified()
        );
        assert_eq!(
            verify_proof_against_configs(
                Some(&SebProof {
                    config_key_hash: hash(PAGE, &key_b),
                    page_url: PAGE.to_owned(),
                }),
                &allowed,
                &configs,
            ),
            SebVerification::not_verified()
        );
        let evil = "https://evil.example/my-exams/s1/token";
        assert_eq!(
            verify_proof_against_configs(
                Some(&SebProof {
                    config_key_hash: hash(evil, &key_a),
                    page_url: evil.to_owned(),
                }),
                &allowed,
                &configs,
            ),
            SebVerification::not_verified()
        );
        assert_eq!(
            verify_proof_against_configs(
                Some(&SebProof {
                    config_key_hash: hash("not a url", &key_a),
                    page_url: "not a url".to_owned(),
                }),
                &allowed,
                &configs,
            ),
            SebVerification::not_verified()
        );
    }
}
