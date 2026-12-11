use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use platform_core::error::AppError;
use uuid::Uuid;

use super::models::PresenceDayStatus;
use crate::modules::credentials::PresenceSubjectType;
use crate::modules::work_patterns::ResolvedPattern;
use crate::shared::date::{minutes_of_day_in_tz, parse_hhmm};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpsertScanCheckInInput {
    pub user_id: Uuid,
    pub subject_type: PresenceSubjectType,
    pub date: Date,
    pub check_in_at: Timestamp,
    pub status: PresenceDayStatus,
    pub late_minutes: i32,
    pub work_pattern_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrivalVerdict {
    pub status: PresenceDayStatus,
    pub late_minutes: i32,
    pub work_pattern_id: Option<Uuid>,
}

pub fn evaluate_arrival(
    pattern: &ResolvedPattern,
    is_holiday: bool,
    was_valid_on_date: bool,
    arrived_at: Timestamp,
    tz: &TimeZone,
) -> Result<ArrivalVerdict, AppError> {
    let expected = pattern.is_working_day && !is_holiday && was_valid_on_date;
    if !expected {
        return Ok(ArrivalVerdict {
            status: PresenceDayStatus::NotExpected,
            late_minutes: 0,
            work_pattern_id: pattern.work_pattern_id,
        });
    }
    let Some(start_raw) = pattern.start_time.as_deref() else {
        return Ok(ArrivalVerdict {
            status: PresenceDayStatus::NotExpected,
            late_minutes: 0,
            work_pattern_id: pattern.work_pattern_id,
        });
    };
    let start_minutes = parse_hhmm(start_raw)?;
    let arrived_minutes = minutes_of_day_in_tz(arrived_at, tz);
    let late_by = arrived_minutes - start_minutes - pattern.grace_minutes;
    if late_by > 0 {
        Ok(ArrivalVerdict {
            status: PresenceDayStatus::Late,
            late_minutes: late_by,
            work_pattern_id: pattern.work_pattern_id,
        })
    } else {
        Ok(ArrivalVerdict {
            status: PresenceDayStatus::Present,
            late_minutes: 0,
            work_pattern_id: pattern.work_pattern_id,
        })
    }
}

pub fn evaluate_departure(
    pattern: &ResolvedPattern,
    is_holiday: bool,
    was_valid_on_date: bool,
    left_at: Timestamp,
    tz: &TimeZone,
) -> Result<i32, AppError> {
    let expected = pattern.is_working_day && !is_holiday && was_valid_on_date;
    if !expected {
        return Ok(0);
    }
    let Some(end_raw) = pattern.end_time.as_deref() else {
        return Ok(0);
    };
    let end_minutes = parse_hhmm(end_raw)?;
    let left_minutes = minutes_of_day_in_tz(left_at, tz);
    Ok((end_minutes - left_minutes).max(0))
}

#[cfg(test)]
mod tests {
    use platform_core::time::jakarta_tz;

    use super::*;

    fn jkt(h: i8, m: i8, s: i8) -> Timestamp {
        jakarta_tz()
            .to_timestamp(jiff::civil::date(2026, 8, 10).at(h, m, s, 0))
            .unwrap_or_else(|_| Timestamp::now())
    }

    fn working_pattern(grace_minutes: i32) -> ResolvedPattern {
        ResolvedPattern {
            work_pattern_id: Some(Uuid::new_v4()),
            pattern_name: Some("Reguler".to_owned()),
            is_working_day: true,
            start_time: Some("07:00".to_owned()),
            end_time: Some("14:00".to_owned()),
            grace_minutes,
        }
    }

    #[test]
    fn evaluates_arrival_before_at_and_after_grace_period() {
        let pat = working_pattern(15);
        let early = evaluate_arrival(&pat, false, true, jkt(6, 55, 0), &jakarta_tz()).ok();
        assert_eq!(
            early.as_ref().map(|v| (v.status, v.late_minutes)),
            Some((PresenceDayStatus::Present, 0))
        );

        let at_grace = evaluate_arrival(&pat, false, true, jkt(7, 15, 45), &jakarta_tz()).ok();
        assert_eq!(
            at_grace.as_ref().map(|v| (v.status, v.late_minutes)),
            Some((PresenceDayStatus::Present, 0))
        );

        let after_grace = evaluate_arrival(&pat, false, true, jkt(7, 16, 0), &jakarta_tz()).ok();
        assert_eq!(
            after_grace.as_ref().map(|v| (v.status, v.late_minutes)),
            Some((PresenceDayStatus::Late, 1))
        );
    }

    #[test]
    fn evaluates_all_not_expected_causes_and_early_departure() {
        let mut pat = working_pattern(15);
        let holiday = evaluate_arrival(&pat, true, true, jkt(7, 30, 0), &jakarta_tz()).ok();
        assert_eq!(
            holiday.map(|v| (v.status, v.late_minutes)),
            Some((PresenceDayStatus::NotExpected, 0))
        );

        let invalid_cred = evaluate_arrival(&pat, false, false, jkt(7, 30, 0), &jakarta_tz()).ok();
        assert_eq!(
            invalid_cred.map(|v| (v.status, v.late_minutes)),
            Some((PresenceDayStatus::NotExpected, 0))
        );

        pat.is_working_day = false;
        let off_day = evaluate_arrival(&pat, false, true, jkt(7, 30, 0), &jakarta_tz()).ok();
        assert_eq!(
            off_day.map(|v| (v.status, v.late_minutes)),
            Some((PresenceDayStatus::NotExpected, 0))
        );

        let no_pat = ResolvedPattern::no_pattern();
        let no_sched = evaluate_arrival(&no_pat, false, true, jkt(7, 30, 0), &jakarta_tz()).ok();
        assert_eq!(
            no_sched.map(|v| (v.status, v.late_minutes)),
            Some((PresenceDayStatus::NotExpected, 0))
        );

        let pat_ok = working_pattern(15);
        assert_eq!(
            evaluate_departure(&pat_ok, false, true, jkt(13, 30, 0), &jakarta_tz()).ok(),
            Some(30)
        );
        assert_eq!(
            evaluate_departure(&pat_ok, false, true, jkt(14, 0, 0), &jakarta_tz()).ok(),
            Some(0)
        );
        assert_eq!(
            evaluate_departure(&pat_ok, true, true, jkt(12, 0, 0), &jakarta_tz()).ok(),
            Some(0)
        );
    }
}
