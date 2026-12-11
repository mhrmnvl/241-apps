use jiff::{SignedDuration, Timestamp};

use crate::error::ExamError;
use crate::shared::policy::ExamPolicy;

use super::ExamClient;

pub const GRACE_MINUTES: i64 = 10;
pub const TIME_UP_MESSAGE: &str = "Waktu mengerjakan sudah habis. Kumpulkan jawaban.";
pub const MIN_EXTRA_MINUTES: i32 = 1;
pub const MAX_EXTRA_MINUTES: i32 = 120;
pub const MAX_TOTAL_EXTRA_MINUTES: i32 = 180;
pub const MAX_PAST_END_MINUTES: i64 = 30;
pub const MIN_SUSPENSION_SECONDS: i32 = 1;
pub const MAX_SUSPENSION_SECONDS: i32 = 900;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionTimes {
    pub deadline: Timestamp,
    pub finalize_at: Timestamp,
}

pub fn compute_times(
    started_at: Timestamp,
    duration_minutes: i32,
    schedule_ends_at: Timestamp,
) -> SessionTimes {
    let by_duration = started_at + SignedDuration::from_mins(i64::from(duration_minutes));
    let deadline = by_duration.min(schedule_ends_at);
    SessionTimes {
        deadline,
        finalize_at: deadline + SignedDuration::from_mins(GRACE_MINUTES),
    }
}

pub fn is_working_time_over(client: ExamClient, deadline: Timestamp, now: Timestamp) -> bool {
    client == ExamClient::Seb && now >= deadline
}

pub fn effective_min_submit(policy: Option<&ExamPolicy>, schedule_min_submit_minutes: i32) -> i32 {
    let from_policy = policy.map_or(0, |p| p.min_submit_minutes);
    if from_policy > 0 {
        from_policy
    } else {
        schedule_min_submit_minutes
    }
}

pub fn earliest_submit_at(
    started_at: Timestamp,
    min_submit_minutes: i32,
    deadline: Timestamp,
) -> Timestamp {
    let min_time = started_at + SignedDuration::from_mins(i64::from(min_submit_minutes));
    min_time.min(deadline)
}

pub fn assert_extra_minutes(minutes: i32) -> Result<i32, ExamError> {
    if !(MIN_EXTRA_MINUTES..=MAX_EXTRA_MINUTES).contains(&minutes) {
        return Err(ExamError::bad_request(format!(
            "Tambahan waktu harus {MIN_EXTRA_MINUTES} sampai {MAX_EXTRA_MINUTES} menit"
        )));
    }
    Ok(minutes)
}

pub fn assert_total_extra_minutes(total: i32) -> Result<i32, ExamError> {
    if total > MAX_TOTAL_EXTRA_MINUTES {
        return Err(ExamError::bad_request(format!(
            "Total tambahan waktu tidak boleh melebihi {MAX_TOTAL_EXTRA_MINUTES} menit"
        )));
    }
    Ok(total)
}

pub fn past_end_limit(ends_at: Timestamp) -> Timestamp {
    ends_at + SignedDuration::from_mins(MAX_PAST_END_MINUTES)
}

pub fn assert_within_past_end(deadline: Timestamp, ends_at: Timestamp) -> Result<(), ExamError> {
    if deadline > past_end_limit(ends_at) {
        return Err(ExamError::conflict(
            "EXTEND_TIME_PAST_LIMIT",
            format!(
                "Tambahan waktu melewati batas {MAX_PAST_END_MINUTES} menit setelah jam selesai ujian"
            ),
        ));
    }
    Ok(())
}

pub fn shift_deadline_by(
    deadline: Timestamp,
    finalize_at: Timestamp,
    minutes: i32,
) -> SessionTimes {
    let delta = SignedDuration::from_mins(i64::from(minutes));
    SessionTimes {
        deadline: deadline + delta,
        finalize_at: finalize_at + delta,
    }
}

pub fn compute_suspension_minutes(
    seconds: i32,
    current_extra_minutes: i32,
    deadline: Timestamp,
    schedule_ends_at: Option<Timestamp>,
) -> i32 {
    let until_end = schedule_ends_at.map_or(0_i64, |ends_at| {
        i64::try_from(
            ends_at
                .duration_since(deadline)
                .as_millis()
                .div_euclid(60_000),
        )
        .unwrap_or(0)
    });
    let remaining_extra = i64::from(MAX_TOTAL_EXTRA_MINUTES - current_extra_minutes);
    let allowance = remaining_extra.min(until_end).max(0);
    let requested = (i64::from(seconds) + 59).div_euclid(60).max(0);
    i32::try_from(requested.min(allowance)).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use crate::shared::policy::{ExamType, default_policy};

    use super::*;

    fn ts(h: i8, m: i8, s: i8) -> Timestamp {
        jiff::tz::TimeZone::UTC
            .to_timestamp(jiff::civil::date(2026, 11, 2).at(h, m, s, 0))
            .unwrap_or(Timestamp::UNIX_EPOCH)
    }

    #[test]
    fn compute_times_caps_at_schedule_end_and_adds_ten_min_grace() {
        let normal = compute_times(ts(1, 0, 0), 90, ts(4, 0, 0));
        assert_eq!(normal.deadline, ts(2, 30, 0));
        assert_eq!(normal.finalize_at, ts(2, 40, 0));

        let late = compute_times(ts(3, 30, 0), 90, ts(4, 0, 0));
        assert_eq!(late.deadline, ts(4, 0, 0));
        assert_eq!(late.finalize_at, ts(4, 10, 0));
    }

    #[test]
    fn working_time_over_blocks_seb_at_deadline_but_not_istiqra() {
        let deadline = ts(3, 30, 0);
        let before = deadline - SignedDuration::from_millis(1);
        let after = deadline + SignedDuration::from_mins(5);

        assert!(!is_working_time_over(ExamClient::Seb, deadline, before));
        assert!(is_working_time_over(ExamClient::Seb, deadline, deadline));
        assert!(is_working_time_over(ExamClient::Seb, deadline, after));

        assert!(!is_working_time_over(ExamClient::Istiqra, deadline, before));
        assert!(!is_working_time_over(
            ExamClient::Istiqra,
            deadline,
            deadline
        ));
        assert!(!is_working_time_over(ExamClient::Istiqra, deadline, after));
    }

    #[test]
    fn effective_min_submit_prefers_positive_policy_and_caps_at_deadline() {
        let mut policy = default_policy(ExamType::Midterm);
        policy.min_submit_minutes = 20;
        assert_eq!(effective_min_submit(Some(&policy), 30), 20);

        policy.min_submit_minutes = 0;
        assert_eq!(effective_min_submit(Some(&policy), 30), 30);
        assert_eq!(effective_min_submit(None, 15), 15);

        assert_eq!(
            earliest_submit_at(ts(2, 0, 0), 30, ts(3, 30, 0)),
            ts(2, 30, 0)
        );
        assert_eq!(
            earliest_submit_at(ts(2, 0, 0), 120, ts(3, 30, 0)),
            ts(3, 30, 0)
        );
    }

    #[test]
    fn extend_time_bounds_enforce_1_to_120_total_180_and_30m_past_end() {
        assert_eq!(assert_extra_minutes(1).ok(), Some(1));
        assert_eq!(assert_extra_minutes(120).ok(), Some(120));
        assert_eq!(
            assert_extra_minutes(0).err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        assert_eq!(
            assert_extra_minutes(121).err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        assert_eq!(assert_total_extra_minutes(180).ok(), Some(180));
        assert_eq!(
            assert_total_extra_minutes(181)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let ends = ts(4, 0, 0);
        assert_eq!(past_end_limit(ends), ts(4, 30, 0));
        assert!(assert_within_past_end(ts(4, 30, 0), ends).is_ok());
        assert_eq!(
            assert_within_past_end(ts(4, 30, 1), ends)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::CONFLICT)
        );

        let shifted = shift_deadline_by(ts(3, 0, 0), ts(3, 10, 0), 15);
        assert_eq!(shifted.deadline, ts(3, 15, 0));
        assert_eq!(shifted.finalize_at, ts(3, 25, 0));
    }

    #[test]
    fn suspension_minutes_rounds_up_and_clamps_to_allowance_and_schedule_end() {
        assert_eq!(
            compute_suspension_minutes(61, 0, ts(3, 0, 0), Some(ts(4, 0, 0))),
            2
        );
        assert_eq!(
            compute_suspension_minutes(600, 175, ts(3, 0, 0), Some(ts(4, 0, 0))),
            5
        );
        assert_eq!(
            compute_suspension_minutes(600, 0, ts(3, 57, 0), Some(ts(4, 0, 0))),
            3
        );
        assert_eq!(
            compute_suspension_minutes(60, 0, ts(4, 5, 0), Some(ts(4, 0, 0))),
            0
        );
        assert_eq!(compute_suspension_minutes(60, 0, ts(3, 0, 0), None), 0);
    }
}
