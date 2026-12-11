use std::time::Duration;

use jiff::{SignedDuration, Timestamp};

use crate::catalog;

use super::domain::SessionRecord;

pub const REFRESH_REUSE_GRACE_MS: i64 = 30_000;
pub const REFRESH_RECOVERY_GRACE_MS: i64 = 300_000;

pub fn is_live(
    revoked_at: Option<Timestamp>,
    expires_at: Timestamp,
    absolute_expires_at: Timestamp,
    now: Timestamp,
) -> bool {
    revoked_at.is_none() && expires_at > now && absolute_expires_at > now
}

pub fn is_usable(session: &SessionRecord, now: Timestamp) -> bool {
    if !is_live(
        session.revoked_at,
        session.expires_at,
        session.absolute_expires_at,
        now,
    ) {
        return false;
    }
    if session.parent_session_id.is_some() {
        let Some(p_exp) = session.parent_expires_at else {
            return false;
        };
        let Some(p_abs) = session.parent_absolute_expires_at else {
            return false;
        };
        return is_live(session.parent_revoked_at, p_exp, p_abs, now);
    }
    true
}

pub fn slid_expiry(
    now: Timestamp,
    idle_ttl: Duration,
    absolute_expires_at: Timestamp,
) -> Timestamp {
    let idle_secs = i64::try_from(idle_ttl.as_secs()).unwrap_or(604_800);
    let candidate = now
        .checked_add(SignedDuration::from_secs(idle_secs))
        .unwrap_or(Timestamp::MAX);
    candidate.min(absolute_expires_at)
}

pub fn within_reuse_grace(previous_rotated_at: Option<Timestamp>, now: Timestamp) -> bool {
    previous_rotated_at.is_some_and(|at| {
        let elapsed = now.duration_since(at).as_millis();
        (0..=i128::from(REFRESH_REUSE_GRACE_MS)).contains(&elapsed)
    })
}

pub fn within_recovery_grace(previous_rotated_at: Option<Timestamp>, now: Timestamp) -> bool {
    previous_rotated_at.is_some_and(|at| {
        let elapsed = now.duration_since(at).as_millis();
        (0..=i128::from(REFRESH_RECOVERY_GRACE_MS)).contains(&elapsed)
    })
}

pub fn is_applicant(role_codes: &[String]) -> bool {
    let applicant = catalog::applicant_role_code();
    role_codes.iter().any(|code| code == applicant)
}

pub fn is_staff(role_codes: &[String]) -> bool {
    let applicant = catalog::applicant_role_code();
    role_codes.iter().any(|code| code != applicant)
}
