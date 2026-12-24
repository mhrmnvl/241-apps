use crate::shared::enums::AdmissionStatus;

pub(crate) const fn can_cancel_payment_verification(status: AdmissionStatus) -> bool {
    matches!(
        status,
        AdmissionStatus::Draft
            | AdmissionStatus::Submitted
            | AdmissionStatus::RevisionNeeded
            | AdmissionStatus::Verified
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_cancelling_only_before_admission_decision() {
        for status in [
            AdmissionStatus::Draft,
            AdmissionStatus::Submitted,
            AdmissionStatus::RevisionNeeded,
            AdmissionStatus::Verified,
        ] {
            assert!(
                can_cancel_payment_verification(status),
                "expected {status} to be cancellable"
            );
        }
        for status in [
            AdmissionStatus::Accepted,
            AdmissionStatus::Enrolling,
            AdmissionStatus::Rejected,
            AdmissionStatus::Enrolled,
        ] {
            assert!(
                !can_cancel_payment_verification(status),
                "expected {status} not to be cancellable"
            );
        }
    }
}
