use hmac::{Hmac, KeyInit, Mac};
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use subtle::ConstantTimeEq;
use utoipa::ToSchema;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

pub const ACCESS_CODE_ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
pub const ACCESS_CODE_LENGTH: usize = 6;
pub const SLOT_DURATION_SECONDS: i64 = 600;
pub const SLOT_DURATION_MS: i64 = SLOT_DURATION_SECONDS * 1_000;
pub const ROLLOVER_GRACE_SECONDS: i64 = 90;
pub const ROLLOVER_GRACE_MS: i64 = ROLLOVER_GRACE_SECONDS * 1_000;
pub const STATIC_SLOT_ORIGIN: Timestamp = Timestamp::UNIX_EPOCH;

const UNBIASED_LIMIT: u8 = 248;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ActivityTokenMode {
    Rotating,
    Static,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DerivedAccessCode {
    pub code: String,
    pub expires_at: Timestamp,
    pub slot_index: i64,
}

#[derive(Debug, Clone, Copy)]
pub struct CodeScopeSource {
    pub id: Uuid,
    pub token_rotation: i32,
    pub activity_id: Option<Uuid>,
    pub activity_token_rotation: Option<i32>,
    pub activity_token_mode: Option<ActivityTokenMode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeScope {
    pub scope: String,
    pub rotation: i32,
    pub at: Timestamp,
    pub allow_previous_slot_grace: bool,
}

pub fn slot_index_at(now: Timestamp) -> i64 {
    now.as_millisecond().div_euclid(SLOT_DURATION_MS)
}

fn hmac_sha256(secret: &[u8], message: &[u8]) -> [u8; 32] {
    if let Ok(mut mac) = HmacSha256::new_from_slice(secret) {
        mac.update(message);
        mac.finalize().into_bytes().into()
    } else {
        [0u8; 32]
    }
}

pub fn derive_access_code(
    secret: &str,
    scope_id: &str,
    rotation: i32,
    now: Timestamp,
) -> DerivedAccessCode {
    let slot_index = slot_index_at(now);
    let scope = format!("{scope_id}:{rotation}:{slot_index}");
    let mut code = String::with_capacity(ACCESS_CODE_LENGTH);
    let mut block = 0_u32;
    while code.len() < ACCESS_CODE_LENGTH {
        let message = if block == 0 {
            scope.clone()
        } else {
            format!("{scope}:{block}")
        };
        for byte in hmac_sha256(secret.as_bytes(), message.as_bytes()) {
            if byte >= UNBIASED_LIMIT {
                continue;
            }
            let idx = usize::from(byte) % ACCESS_CODE_ALPHABET.len();
            code.push(char::from(ACCESS_CODE_ALPHABET[idx]));
            if code.len() == ACCESS_CODE_LENGTH {
                break;
            }
        }
        block = block.saturating_add(1);
    }
    let expires_ms = (slot_index + 1).saturating_mul(SLOT_DURATION_MS);
    let expires_at = Timestamp::from_millisecond(expires_ms).unwrap_or(now);
    DerivedAccessCode {
        code,
        expires_at,
        slot_index,
    }
}

fn same_code(given: &str, expected: &str) -> bool {
    let a = given.as_bytes();
    let b = expected.as_bytes();
    a.len() == b.len() && bool::from(a.ct_eq(b))
}

pub fn verify_access_code(
    input: &str,
    secret: &str,
    scope_id: &str,
    rotation: i32,
    now: Timestamp,
    allow_previous_slot_grace: bool,
) -> bool {
    let given = input.trim().to_uppercase();
    let current = derive_access_code(secret, scope_id, rotation, now);
    if same_code(&given, &current.code) {
        return true;
    }
    if !allow_previous_slot_grace {
        return false;
    }
    let elapsed_ms = now
        .as_millisecond()
        .saturating_sub(slot_index_at(now).saturating_mul(SLOT_DURATION_MS));
    if elapsed_ms >= ROLLOVER_GRACE_MS {
        return false;
    }
    let previous = now - SignedDuration::from_millis(SLOT_DURATION_MS);
    let prev_code = derive_access_code(secret, scope_id, rotation, previous);
    same_code(&given, &prev_code.code)
}

pub fn code_scope_of(source: &CodeScopeSource, now: Timestamp) -> CodeScope {
    if let Some(activity_id) = source.activity_id {
        let is_static = source.activity_token_mode == Some(ActivityTokenMode::Static);
        return CodeScope {
            scope: format!("activity:{activity_id}"),
            rotation: source.activity_token_rotation.unwrap_or(0),
            at: if is_static { STATIC_SLOT_ORIGIN } else { now },
            allow_previous_slot_grace: !is_static,
        };
    }
    CodeScope {
        scope: source.id.to_string(),
        rotation: source.token_rotation,
        at: now,
        allow_previous_slot_grace: true,
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    const SECRET: &str = "unit-test-secret-of-at-least-32-characters";
    const SCHEDULE: &str = "55555555-5555-4555-8555-555555555555";

    fn dt(y: i16, mo: i8, d: i8, h: i8, mi: i8, s: i8, ms: u32) -> Timestamp {
        jiff::tz::TimeZone::UTC
            .to_timestamp(
                jiff::civil::Date::new(y, mo, d)
                    .unwrap_or(jiff::civil::Date::MIN)
                    .at(h, mi, s, 0),
            )
            .unwrap_or(Timestamp::UNIX_EPOCH)
            + SignedDuration::from_millis(i64::from(ms))
    }

    #[test]
    fn matches_legacy_node_hmac_vectors() {
        let now = dt(2026, 11, 2, 10, 0, 0, 0);
        let c0 = derive_access_code(SECRET, SCHEDULE, 0, now);
        assert_eq!(c0.code, "FQPU8V");
        assert_eq!(c0.slot_index, 2_989_356);
        assert_eq!(c0.expires_at, dt(2026, 11, 2, 10, 10, 0, 0));

        let c2 = derive_access_code(SECRET, SCHEDULE, 2, now);
        assert_eq!(c2.code, "YM7TH4");

        let static_scope = format!("activity:{SCHEDULE}");
        let cs = derive_access_code(SECRET, &static_scope, 0, STATIC_SLOT_ORIGIN);
        assert_eq!(cs.code, "JRU759");
        assert_eq!(cs.slot_index, 0);
    }

    #[test]
    fn verifies_case_whitespace_and_90s_rollover_grace() {
        let slot_end = dt(2026, 11, 2, 10, 9, 50, 0);
        let prev = derive_access_code(SECRET, SCHEDULE, 2, slot_end).code;

        assert!(verify_access_code(
            &format!("  {} ", prev.to_lowercase()),
            SECRET,
            SCHEDULE,
            2,
            slot_end,
            false
        ));
        assert!(!verify_access_code(
            "AAAAAA", SECRET, SCHEDULE, 2, slot_end, false
        ));

        let inside_grace = dt(2026, 11, 2, 10, 11, 29, 999);
        assert!(!verify_access_code(
            &prev,
            SECRET,
            SCHEDULE,
            2,
            inside_grace,
            false
        ));
        assert!(verify_access_code(
            &prev,
            SECRET,
            SCHEDULE,
            2,
            inside_grace,
            true
        ));

        let after_grace = dt(2026, 11, 2, 10, 11, 30, 0);
        assert!(!verify_access_code(
            &prev,
            SECRET,
            SCHEDULE,
            2,
            after_grace,
            true
        ));

        assert!(!verify_access_code(
            &prev,
            SECRET,
            SCHEDULE,
            3,
            inside_grace,
            true
        ));
    }

    #[test]
    fn resolves_activity_static_and_rotating_scopes() {
        let now = dt(2026, 11, 2, 10, 0, 0, 0);
        let sched_id = Uuid::nil();
        let act_id = Uuid::from_u128(42);

        let standalone = code_scope_of(
            &CodeScopeSource {
                id: sched_id,
                token_rotation: 3,
                activity_id: None,
                activity_token_rotation: None,
                activity_token_mode: None,
            },
            now,
        );
        assert_eq!(standalone.scope, sched_id.to_string());
        assert_eq!(standalone.rotation, 3);
        assert_eq!(standalone.at, now);
        assert!(standalone.allow_previous_slot_grace);

        let static_act = code_scope_of(
            &CodeScopeSource {
                id: sched_id,
                token_rotation: 1,
                activity_id: Some(act_id),
                activity_token_rotation: Some(5),
                activity_token_mode: Some(ActivityTokenMode::Static),
            },
            now,
        );
        assert_eq!(static_act.scope, format!("activity:{act_id}"));
        assert_eq!(static_act.rotation, 5);
        assert_eq!(static_act.at, STATIC_SLOT_ORIGIN);
        assert!(!static_act.allow_previous_slot_grace);
    }
}
