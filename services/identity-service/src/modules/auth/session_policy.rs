use std::time::Duration;

use chrono::{DateTime, Duration as ChronoDuration, Utc};

use crate::catalog;

use super::domain::SessionRecord;

pub const REFRESH_REUSE_GRACE_MS: i64 = 30_000;
pub const REFRESH_RECOVERY_GRACE_MS: i64 = 300_000;

pub fn is_live(
    revoked_at: Option<DateTime<Utc>>,
    expires_at: DateTime<Utc>,
    absolute_expires_at: DateTime<Utc>,
    now: DateTime<Utc>,
) -> bool {
    revoked_at.is_none() && expires_at > now && absolute_expires_at > now
}

pub fn is_usable(session: &SessionRecord, now: DateTime<Utc>) -> bool {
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
    now: DateTime<Utc>,
    idle_ttl: Duration,
    absolute_expires_at: DateTime<Utc>,
) -> DateTime<Utc> {
    let idle_secs = i64::try_from(idle_ttl.as_secs()).unwrap_or(604_800);
    let candidate = now + ChronoDuration::seconds(idle_secs);
    candidate.min(absolute_expires_at)
}

pub fn within_reuse_grace(previous_rotated_at: Option<DateTime<Utc>>, now: DateTime<Utc>) -> bool {
    previous_rotated_at.is_some_and(|at| {
        let elapsed = now.signed_duration_since(at).num_milliseconds();
        (0..=REFRESH_REUSE_GRACE_MS).contains(&elapsed)
    })
}

pub fn within_recovery_grace(
    previous_rotated_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> bool {
    previous_rotated_at.is_some_and(|at| {
        let elapsed = now.signed_duration_since(at).num_milliseconds();
        (0..=REFRESH_RECOVERY_GRACE_MS).contains(&elapsed)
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
