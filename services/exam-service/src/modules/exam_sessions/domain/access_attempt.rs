use jiff::{SignedDuration, Timestamp};

pub const MAX_FAILURES: i32 = 5;
pub const LOCK_MINUTES: i64 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AttemptState {
    pub failures: i32,
    pub locked_until: Option<Timestamp>,
}

pub fn is_locked(state: AttemptState, now: Timestamp) -> bool {
    state.locked_until.is_some_and(|until| until > now)
}

pub fn next_attempt_state(state: AttemptState, now: Timestamp, correct: bool) -> AttemptState {
    if correct {
        return AttemptState::default();
    }
    let failures = state.failures + 1;
    if failures >= MAX_FAILURES {
        return AttemptState {
            failures: 0,
            locked_until: Some(now + SignedDuration::from_mins(LOCK_MINUTES)),
        };
    }
    AttemptState {
        failures,
        locked_until: state.locked_until,
    }
}

#[cfg(test)]
mod tests {
    use jiff::SignedDuration;

    use super::*;

    fn ts(m: i8, s: i8) -> Timestamp {
        jiff::tz::TimeZone::UTC
            .to_timestamp(jiff::civil::date(2026, 11, 2).at(10, m, s, 0))
            .unwrap_or(Timestamp::UNIX_EPOCH)
    }

    #[test]
    fn locks_after_five_failures_for_two_minutes_and_resets_on_success() {
        let now = ts(0, 0);
        let mut state = AttemptState::default();
        for expected in 1..5 {
            state = next_attempt_state(state, now, false);
            assert_eq!(state.failures, expected);
            assert_eq!(state.locked_until, None);
            assert!(!is_locked(state, now));
        }

        state = next_attempt_state(state, now, false);
        assert_eq!(state.failures, 0);
        assert_eq!(state.locked_until, Some(now + SignedDuration::from_mins(2)));
        assert!(is_locked(state, now));
        assert!(is_locked(state, ts(1, 59)));
        assert!(!is_locked(state, ts(2, 0)));

        let reset = next_attempt_state(
            AttemptState {
                failures: 3,
                locked_until: Some(ts(5, 0)),
            },
            now,
            true,
        );
        assert_eq!(reset, AttemptState::default());
    }
}
