use uuid::Uuid;

use crate::shared::enums::{AdmissionDocumentStatus, AdmissionPaymentStatus, AdmissionStatus};

pub(crate) const APPLICATION_VERIFIED_TITLE: &str = "Data pendaftaran terverifikasi";
pub(crate) const APPLICATION_VERIFIED_MESSAGE: &str = "Data, berkas, dan pembayaran Anda telah diverifikasi panitia. Keputusan penerimaan akan diumumkan melalui akun ini.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReadinessDocument {
    pub document_type_id: Uuid,
    pub status: AdmissionDocumentStatus,
}

#[derive(Debug, Clone)]
pub(crate) struct ReadinessInput<'a> {
    pub status: AdmissionStatus,
    pub required_type_ids: &'a [Uuid],
    pub documents: &'a [ReadinessDocument],
    pub payment_status: Option<AdmissionPaymentStatus>,
}

pub(crate) fn unapproved_required_type_ids(
    required_type_ids: &[Uuid],
    documents: &[ReadinessDocument],
) -> Vec<Uuid> {
    required_type_ids
        .iter()
        .copied()
        .filter(|type_id| {
            !documents.iter().any(|doc| {
                doc.document_type_id == *type_id && doc.status == AdmissionDocumentStatus::Approved
            })
        })
        .collect()
}

pub(crate) fn is_ready_for_verification(input: &ReadinessInput<'_>) -> bool {
    input.status == AdmissionStatus::Submitted
        && input.payment_status == Some(AdmissionPaymentStatus::Verified)
        && unapproved_required_type_ids(input.required_type_ids, input.documents).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_submitted_verified_payment_and_all_required_docs_approved() {
        let t1 = Uuid::new_v4();
        let t2 = Uuid::new_v4();
        let req = [t1, t2];

        let ready = ReadinessInput {
            status: AdmissionStatus::Submitted,
            required_type_ids: &req,
            documents: &[
                ReadinessDocument {
                    document_type_id: t1,
                    status: AdmissionDocumentStatus::Approved,
                },
                ReadinessDocument {
                    document_type_id: t2,
                    status: AdmissionDocumentStatus::Approved,
                },
            ],
            payment_status: Some(AdmissionPaymentStatus::Verified),
        };
        assert!(is_ready_for_verification(&ready));
        assert_eq!(
            unapproved_required_type_ids(&req, ready.documents),
            Vec::<Uuid>::new()
        );

        let missing_doc = ReadinessInput {
            documents: &[ReadinessDocument {
                document_type_id: t1,
                status: AdmissionDocumentStatus::Approved,
            }],
            ..ready.clone()
        };
        assert!(!is_ready_for_verification(&missing_doc));
        assert_eq!(
            unapproved_required_type_ids(&req, missing_doc.documents),
            vec![t2]
        );

        let unverified_payment = ReadinessInput {
            payment_status: Some(AdmissionPaymentStatus::Pending),
            ..ready.clone()
        };
        assert!(!is_ready_for_verification(&unverified_payment));

        let wrong_status = ReadinessInput {
            status: AdmissionStatus::Draft,
            ..ready
        };
        assert!(!is_ready_for_verification(&wrong_status));
    }
}
