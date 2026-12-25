use uuid::Uuid;

use super::dto::DocumentSummaryDto;
use crate::shared::enums::AdmissionDocumentStatus;
use crate::shared::response::normalize_optional_note;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SendType {
    pub id: Uuid,
    pub name: String,
    pub is_required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SendDoc {
    pub document_type_id: Uuid,
    pub status: AdmissionDocumentStatus,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SendPlan {
    Blocked,
    Revision { revision_note: String },
    Approved,
}

pub(crate) fn summarize_documents(
    required_type_ids: &[Uuid],
    documents: &[(Uuid, AdmissionDocumentStatus)],
) -> DocumentSummaryDto {
    let mut approved = 0_i64;
    let mut rejected = 0_i64;
    let mut pending = 0_i64;
    let mut missing = 0_i64;
    for type_id in required_type_ids {
        match documents
            .iter()
            .find(|(id, _)| id == type_id)
            .map(|(_, s)| *s)
        {
            Some(AdmissionDocumentStatus::Approved) => approved += 1,
            Some(AdmissionDocumentStatus::Rejected) => rejected += 1,
            Some(AdmissionDocumentStatus::Pending) => pending += 1,
            None => missing += 1,
        }
    }
    DocumentSummaryDto {
        approved,
        rejected,
        pending,
        missing,
        total: i64::try_from(required_type_ids.len()).unwrap_or(i64::MAX),
    }
}

pub(crate) fn format_revision_note(
    rejected: &[(String, Option<String>)],
    data_note: Option<&str>,
) -> Option<String> {
    let clean_note = normalize_optional_note(data_note);
    if rejected.is_empty() && clean_note.is_none() {
        return None;
    }
    let mut parts = Vec::new();
    if !rejected.is_empty() {
        let lines: Vec<String> = rejected
            .iter()
            .map(|(name, note)| {
                let reason = note.as_deref().unwrap_or("-");
                format!("- {name}: {reason}")
            })
            .collect();
        parts.push(format!(
            "Berkas yang perlu diunggah ulang:\n{}",
            lines.join("\n")
        ));
    }
    if let Some(clean) = clean_note {
        parts.push(format!("Catatan data: {clean}"));
    }
    Some(parts.join("\n\n"))
}

pub(crate) fn plan_send(
    types: &[SendType],
    documents: &[SendDoc],
    data_note: Option<&str>,
) -> SendPlan {
    let note = normalize_optional_note(data_note);
    let doc_of = |type_id: Uuid| documents.iter().find(|d| d.document_type_id == type_id);
    let has_undecided_required = types.iter().any(|t| {
        t.is_required && doc_of(t.id).is_none_or(|d| d.status == AdmissionDocumentStatus::Pending)
    });
    if note.is_none() && has_undecided_required {
        return SendPlan::Blocked;
    }

    let rejected: Vec<(String, Option<String>)> = types
        .iter()
        .filter_map(|t| {
            let doc = doc_of(t.id)?;
            if doc.status == AdmissionDocumentStatus::Rejected {
                Some((t.name.clone(), doc.note.clone()))
            } else {
                None
            }
        })
        .collect();

    match format_revision_note(&rejected, note.as_deref()) {
        Some(revision_note) => SendPlan::Revision { revision_note },
        None => SendPlan::Approved,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(document_type_id: Uuid, status: AdmissionDocumentStatus, note: Option<&str>) -> SendDoc {
        SendDoc {
            document_type_id,
            status,
            note: note.map(str::to_owned),
        }
    }

    #[test]
    fn summarize_documents_counts_only_required_types() {
        let kk = Uuid::new_v4();
        let birth_certificate = Uuid::new_v4();
        let photo = Uuid::new_v4();
        let letter = Uuid::new_v4();
        let docs = vec![
            (kk, AdmissionDocumentStatus::Approved),
            (birth_certificate, AdmissionDocumentStatus::Pending),
            (letter, AdmissionDocumentStatus::Rejected),
        ];
        let summary = summarize_documents(&[kk, birth_certificate, photo], &docs);
        assert_eq!(
            summary,
            DocumentSummaryDto {
                approved: 1,
                rejected: 0,
                pending: 1,
                missing: 1,
                total: 3,
            }
        );
    }

    fn sample_send_types(kk: Uuid, birth_certificate: Uuid, letter: Uuid) -> Vec<SendType> {
        vec![
            SendType {
                id: kk,
                name: "Kartu Keluarga".to_owned(),
                is_required: true,
            },
            SendType {
                id: birth_certificate,
                name: "Akta Kelahiran".to_owned(),
                is_required: true,
            },
            SendType {
                id: letter,
                name: "Surat Prestasi".to_owned(),
                is_required: false,
            },
        ]
    }

    #[test]
    fn plan_send_approves_and_blocks_required_rules() {
        let (kk, birth_certificate, letter) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let types = sample_send_types(kk, birth_certificate, letter);
        assert_eq!(
            plan_send(
                &types,
                &[
                    doc(kk, AdmissionDocumentStatus::Approved, None),
                    doc(birth_certificate, AdmissionDocumentStatus::Approved, None),
                    doc(letter, AdmissionDocumentStatus::Pending, None),
                ],
                None,
            ),
            SendPlan::Approved
        );
        assert_eq!(
            plan_send(
                &types,
                &[doc(kk, AdmissionDocumentStatus::Approved, None)],
                Some("   "),
            ),
            SendPlan::Blocked
        );
    }

    #[test]
    fn plan_send_requests_revision_on_rejected_doc_or_data_note() {
        let (kk, birth_certificate, letter) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let types = sample_send_types(kk, birth_certificate, letter);
        assert_eq!(
            plan_send(
                &types,
                &[
                    doc(kk, AdmissionDocumentStatus::Approved, None),
                    doc(birth_certificate, AdmissionDocumentStatus::Approved, None),
                    doc(letter, AdmissionDocumentStatus::Rejected, Some("Buram")),
                ],
                None,
            ),
            SendPlan::Revision {
                revision_note: "Berkas yang perlu diunggah ulang:\n- Surat Prestasi: Buram"
                    .to_owned(),
            }
        );
        assert_eq!(
            plan_send(&types, &[], Some("NIK ayah salah")),
            SendPlan::Revision {
                revision_note: "Catatan data: NIK ayah salah".to_owned(),
            }
        );
        assert_eq!(
            plan_send(
                &types,
                &[
                    doc(kk, AdmissionDocumentStatus::Rejected, Some("Buram")),
                    doc(birth_certificate, AdmissionDocumentStatus::Approved, None),
                ],
                Some("NIK ayah salah"),
            ),
            SendPlan::Revision {
                revision_note: "Berkas yang perlu diunggah ulang:\n- Kartu Keluarga: Buram\n\nCatatan data: NIK ayah salah".to_owned(),
            }
        );
    }
}
