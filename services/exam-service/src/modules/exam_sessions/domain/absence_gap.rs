use chrono::{DateTime, Utc};

use crate::shared::policy::ExamPolicy;

pub const GAP_VIOLATION_MIN_MS: i64 = 120_000;
pub const ABSENCE_LOCK_MS: i64 = 5 * 60 * 1_000;
pub const VIOLATION_LOCK_THRESHOLD: i32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbsenceGapEvaluation {
    pub record: bool,
    pub seconds: i64,
    pub require_token: bool,
    pub counts_as_violation: bool,
}

pub fn violation_limit_of(policy: Option<&ExamPolicy>) -> i32 {
    policy.map_or(VIOLATION_LOCK_THRESHOLD, |p| p.violation_limit)
}

pub fn evaluate_absence_gap(
    last_seen_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
    policy: &ExamPolicy,
    prior_gaps: usize,
) -> AbsenceGapEvaluation {
    let none = AbsenceGapEvaluation {
        record: false,
        seconds: 0,
        require_token: false,
        counts_as_violation: false,
    };
    let Some(last_seen) = last_seen_at else {
        return none;
    };
    let gap_ms = (now - last_seen).num_milliseconds();
    if gap_ms < i64::from(policy.gap_recorded_ms) {
        return none;
    }
    let seconds = (gap_ms + 500) / 1_000;
    let gap_number = i64::try_from(prior_gaps)
        .unwrap_or(i64::MAX)
        .saturating_add(1);
    AbsenceGapEvaluation {
        record: true,
        seconds,
        require_token: gap_ms >= i64::from(policy.gap_token_ms),
        counts_as_violation: gap_ms >= GAP_VIOLATION_MIN_MS
            && gap_number >= i64::from(policy.gap_violation_from),
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeDelta, TimeZone};

    use crate::shared::policy::{ExamType, default_policy};

    use super::*;

    fn ts(m: u32, s: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, 2, 10, m, s)
            .single()
            .unwrap_or(DateTime::UNIX_EPOCH)
    }

    #[test]
    fn evaluates_absence_gap_thresholds_and_violation_limit() {
        let mut policy = default_policy(ExamType::Midterm);
        assert_eq!(violation_limit_of(None), 3);
        policy.violation_limit = 5;
        assert_eq!(violation_limit_of(Some(&policy)), 5);

        let base = ts(0, 0);
        assert!(!evaluate_absence_gap(None, ts(5, 0), &policy, 0).record);
        assert!(!evaluate_absence_gap(Some(base), ts(0, 59), &policy, 0).record);

        let first_short = evaluate_absence_gap(Some(base), ts(1, 0), &policy, 0);
        assert_eq!(
            first_short,
            AbsenceGapEvaluation {
                record: true,
                seconds: 60,
                require_token: false,
                counts_as_violation: false,
            }
        );

        let second_short = evaluate_absence_gap(
            Some(base),
            base + TimeDelta::milliseconds(119_999),
            &policy,
            1,
        );
        assert!(second_short.record);
        assert!(!second_short.counts_as_violation);

        let second_two_min = evaluate_absence_gap(
            Some(base),
            base + TimeDelta::milliseconds(GAP_VIOLATION_MIN_MS),
            &policy,
            1,
        );
        assert!(second_two_min.record);
        assert_eq!(second_two_min.seconds, 120);
        assert!(!second_two_min.require_token);
        assert!(second_two_min.counts_as_violation);

        let five_min = evaluate_absence_gap(
            Some(base),
            base + TimeDelta::milliseconds(ABSENCE_LOCK_MS),
            &policy,
            1,
        );
        assert!(five_min.require_token);
        assert!(five_min.counts_as_violation);
    }
}
