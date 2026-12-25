use std::cmp::Ordering;

use jiff::Timestamp;
use jiff::civil::Date;

use super::dto::{LateDocumentStatus, LateDocumentUrgency};
use crate::shared::enums::{AdmissionDocumentStatus, AdmissionStatus};
use crate::shared::time::{add_months_clamped, end_of_day_jakarta};

pub(crate) const TRACKED_STATUSES: [AdmissionStatus; 6] = [
    AdmissionStatus::Submitted,
    AdmissionStatus::RevisionNeeded,
    AdmissionStatus::Verified,
    AdmissionStatus::Accepted,
    AdmissionStatus::Enrolling,
    AdmissionStatus::Enrolled,
];

pub(crate) fn limit_date_of(start_date: Option<Date>, months: Option<i32>) -> Option<Timestamp> {
    let start = start_date?;
    let months_u32 = months.and_then(|m| u32::try_from(m).ok())?;
    Some(end_of_day_jakarta(add_months_clamped(start, months_u32)))
}

pub(crate) fn overdue_after_of(end_date: Option<Date>) -> Option<Timestamp> {
    end_date.map(end_of_day_jakarta)
}

pub(crate) fn derive_late_document(
    document_status: Option<AdmissionDocumentStatus>,
    now: Timestamp,
    limit_date: Option<Timestamp>,
    overdue_after: Option<Timestamp>,
) -> (LateDocumentStatus, LateDocumentUrgency) {
    let status = match document_status {
        None => LateDocumentStatus::Missing,
        Some(AdmissionDocumentStatus::Pending) => LateDocumentStatus::Pending,
        Some(AdmissionDocumentStatus::Rejected) => LateDocumentStatus::Rejected,
        Some(AdmissionDocumentStatus::Approved) => LateDocumentStatus::Approved,
    };
    if status == LateDocumentStatus::Approved {
        return (status, LateDocumentUrgency::OnTime);
    }
    if overdue_after.is_some_and(|d| now > d) {
        return (status, LateDocumentUrgency::Overdue);
    }
    if limit_date.is_some_and(|d| now > d) {
        return (status, LateDocumentUrgency::Late);
    }
    (status, LateDocumentUrgency::OnTime)
}

const fn urgency_rank(u: LateDocumentUrgency) -> u8 {
    match u {
        LateDocumentUrgency::Overdue => 0,
        LateDocumentUrgency::Late => 1,
        LateDocumentUrgency::OnTime => 2,
    }
}

pub(crate) fn compare_by_urgency(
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
    use jiff::SignedDuration;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn computes_jakarta_end_of_day_limit_and_overdue_with_month_end_clamping() -> TestResult {
        let start = jiff::civil::date(2026, 7, 13);
        let end = jiff::civil::date(2026, 12, 19);
        let limit = limit_date_of(Some(start), Some(2)).ok_or("limit")?;
        assert_eq!(limit, "2026-09-13T16:59:59.999Z".parse::<Timestamp>()?);

        let dec31 = jiff::civil::date(2026, 12, 31);
        let clamped = limit_date_of(Some(dec31), Some(2)).ok_or("clamped")?;
        assert_eq!(clamped, "2027-02-28T16:59:59.999Z".parse::<Timestamp>()?);

        assert_eq!(limit_date_of(None, Some(2)), None);
        assert_eq!(limit_date_of(Some(start), None), None);

        let overdue = overdue_after_of(Some(end)).ok_or("overdue")?;
        assert_eq!(overdue, "2026-12-19T16:59:59.999Z".parse::<Timestamp>()?);
        assert_eq!(overdue_after_of(None), None);
        Ok(())
    }

    #[test]
    fn derives_state_and_urgency_at_boundaries_and_approved_always_on_time() -> TestResult {
        let limit = "2026-09-13T16:59:59.999Z".parse::<Timestamp>()?;
        let overdue = "2026-12-19T16:59:59.999Z".parse::<Timestamp>()?;

        assert_eq!(
            derive_late_document(None, limit, Some(limit), Some(overdue)),
            (LateDocumentStatus::Missing, LateDocumentUrgency::OnTime)
        );
        assert_eq!(
            derive_late_document(
                Some(AdmissionDocumentStatus::Pending),
                limit + SignedDuration::from_millis(1),
                Some(limit),
                Some(overdue),
            ),
            (LateDocumentStatus::Pending, LateDocumentUrgency::Late)
        );
        assert_eq!(
            derive_late_document(
                Some(AdmissionDocumentStatus::Rejected),
                overdue + SignedDuration::from_millis(1),
                Some(limit),
                Some(overdue),
            ),
            (LateDocumentStatus::Rejected, LateDocumentUrgency::Overdue)
        );
        assert_eq!(
            derive_late_document(
                Some(AdmissionDocumentStatus::Approved),
                overdue + SignedDuration::from_hours(24 * (30)),
                Some(limit),
                Some(overdue),
            ),
            (LateDocumentStatus::Approved, LateDocumentUrgency::OnTime)
        );
        Ok(())
    }

    #[test]
    fn compares_by_urgency_overdue_lt_late_lt_on_time_then_registration_number() {
        let mut rows = vec![
            (LateDocumentUrgency::OnTime, "PPDB-001"),
            (LateDocumentUrgency::Late, "PPDB-009"),
            (LateDocumentUrgency::Overdue, "PPDB-050"),
            (LateDocumentUrgency::Late, "PPDB-002"),
        ];
        rows.sort_by(|a, b| compare_by_urgency(a.0, a.1, b.0, b.1));
        assert_eq!(
            rows,
            vec![
                (LateDocumentUrgency::Overdue, "PPDB-050"),
                (LateDocumentUrgency::Late, "PPDB-002"),
                (LateDocumentUrgency::Late, "PPDB-009"),
                (LateDocumentUrgency::OnTime, "PPDB-001"),
            ]
        );
    }
}
