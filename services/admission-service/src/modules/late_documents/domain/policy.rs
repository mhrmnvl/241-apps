use std::cmp::Ordering;

use chrono::{DateTime, NaiveDate, Utc};

use super::dto::{LateDocumentState, LateDocumentUrgency};
use crate::shared::enums::{AdmissionDocumentStatus, AdmissionStatus};
use crate::shared::time::{add_months_clamped, end_of_day_jakarta};

pub const TRACKED_STATUSES: [AdmissionStatus; 6] = [
    AdmissionStatus::Submitted,
    AdmissionStatus::RevisionNeeded,
    AdmissionStatus::Verified,
    AdmissionStatus::Accepted,
    AdmissionStatus::Enrolling,
    AdmissionStatus::Enrolled,
];

pub fn limit_date_of(start_date: Option<NaiveDate>, months: Option<i32>) -> Option<DateTime<Utc>> {
    let start = start_date?;
    let months_u32 = months.and_then(|m| u32::try_from(m).ok())?;
    Some(end_of_day_jakarta(add_months_clamped(start, months_u32)))
}

pub fn overdue_after_of(end_date: Option<NaiveDate>) -> Option<DateTime<Utc>> {
    end_date.map(end_of_day_jakarta)
}

pub fn derive_late_document(
    document_status: Option<AdmissionDocumentStatus>,
    now: DateTime<Utc>,
    limit_date: Option<DateTime<Utc>>,
    overdue_after: Option<DateTime<Utc>>,
) -> (LateDocumentState, LateDocumentUrgency) {
    let state = match document_status {
        None => LateDocumentState::Missing,
        Some(AdmissionDocumentStatus::Pending) => LateDocumentState::Pending,
        Some(AdmissionDocumentStatus::Rejected) => LateDocumentState::Rejected,
        Some(AdmissionDocumentStatus::Approved) => LateDocumentState::Approved,
    };
    if state == LateDocumentState::Approved {
        return (state, LateDocumentUrgency::OnTime);
    }
    if overdue_after.is_some_and(|d| now > d) {
        return (state, LateDocumentUrgency::Overdue);
    }
    if limit_date.is_some_and(|d| now > d) {
        return (state, LateDocumentUrgency::Late);
    }
    (state, LateDocumentUrgency::OnTime)
}

const fn urgency_rank(u: LateDocumentUrgency) -> u8 {
    match u {
        LateDocumentUrgency::Overdue => 0,
        LateDocumentUrgency::Late => 1,
        LateDocumentUrgency::OnTime => 2,
    }
}

pub fn compare_by_urgency(
    a_urgency: LateDocumentUrgency,
    a_reg: &str,
    b_urgency: LateDocumentUrgency,
    b_reg: &str,
) -> Ordering {
    urgency_rank(a_urgency)
        .cmp(&urgency_rank(b_urgency))
        .then_with(|| a_reg.cmp(b_reg))
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn computes_jakarta_end_of_day_limit_and_overdue_with_month_end_clamping() -> TestResult {
        let start = NaiveDate::from_ymd_opt(2026, 7, 13).ok_or("date")?;
        let end = NaiveDate::from_ymd_opt(2026, 12, 19).ok_or("date")?;
        let limit = limit_date_of(Some(start), Some(2)).ok_or("limit")?;
        assert_eq!(limit, "2026-09-13T16:59:59.999Z".parse::<DateTime<Utc>>()?);

        let dec31 = NaiveDate::from_ymd_opt(2026, 12, 31).ok_or("date")?;
        let clamped = limit_date_of(Some(dec31), Some(2)).ok_or("clamped")?;
        assert_eq!(
            clamped,
            "2027-02-28T16:59:59.999Z".parse::<DateTime<Utc>>()?
        );

        assert_eq!(limit_date_of(None, Some(2)), None);
        assert_eq!(limit_date_of(Some(start), None), None);

        let overdue = overdue_after_of(Some(end)).ok_or("overdue")?;
        assert_eq!(
            overdue,
            "2026-12-19T16:59:59.999Z".parse::<DateTime<Utc>>()?
        );
        assert_eq!(overdue_after_of(None), None);
        Ok(())
    }

    #[test]
    fn derives_state_and_urgency_at_boundaries_and_approved_always_on_time() -> TestResult {
        let limit = "2026-09-13T16:59:59.999Z".parse::<DateTime<Utc>>()?;
        let overdue = "2026-12-19T16:59:59.999Z".parse::<DateTime<Utc>>()?;

        assert_eq!(
            derive_late_document(None, limit, Some(limit), Some(overdue)),
            (LateDocumentState::Missing, LateDocumentUrgency::OnTime)
        );
        assert_eq!(
            derive_late_document(
                Some(AdmissionDocumentStatus::Pending),
                limit + TimeDelta::milliseconds(1),
                Some(limit),
                Some(overdue),
            ),
            (LateDocumentState::Pending, LateDocumentUrgency::Late)
        );
        assert_eq!(
            derive_late_document(
                Some(AdmissionDocumentStatus::Rejected),
                overdue + TimeDelta::milliseconds(1),
                Some(limit),
                Some(overdue),
            ),
            (LateDocumentState::Rejected, LateDocumentUrgency::Overdue)
        );
        assert_eq!(
            derive_late_document(
                Some(AdmissionDocumentStatus::Approved),
                overdue + TimeDelta::days(30),
                Some(limit),
                Some(overdue),
            ),
            (LateDocumentState::Approved, LateDocumentUrgency::OnTime)
        );
        Ok(())
    }

    #[test]
    fn compares_by_urgency_overdue_lt_late_lt_on_time_then_registration_number() {
        let mut rows = vec![
            (LateDocumentUrgency::OnTime, "PSB-001"),
            (LateDocumentUrgency::Late, "PSB-009"),
            (LateDocumentUrgency::Overdue, "PSB-050"),
            (LateDocumentUrgency::Late, "PSB-002"),
        ];
        rows.sort_by(|a, b| compare_by_urgency(a.0, a.1, b.0, b.1));
        assert_eq!(
            rows,
            vec![
                (LateDocumentUrgency::Overdue, "PSB-050"),
                (LateDocumentUrgency::Late, "PSB-002"),
                (LateDocumentUrgency::Late, "PSB-009"),
                (LateDocumentUrgency::OnTime, "PSB-001"),
            ]
        );
    }
}
