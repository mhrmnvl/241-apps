use platform_core::error::AppError;

use crate::modules::attachments::AttachmentSummaryDto;
use crate::modules::letters::domain::{LetterSignerSnapshotDto, LetterheadDto};
use crate::modules::letters::repo::{self, LetterRecord};
use crate::modules::letters::use_cases::dto::{
    LetterAttachmentDto, LetterDetailDto, LetterSubjectDto, LinkedLetterActivityDto,
    LinkedLetterCaseDto, LinkedLetterIncidentDto,
};
use crate::modules::letters::use_cases::snapshot_loader::resolve_letterhead_and_signers;
use crate::modules::letters::use_cases::{resolve_user_names, resolve_user_names_best_effort};
use crate::state::CounselingState;

struct DetailBundle {
    subjects: Vec<LetterSubjectDto>,
    attachments: Vec<LetterAttachmentDto>,
    linked_incident: Option<LinkedLetterIncidentDto>,
    linked_case: Option<LinkedLetterCaseDto>,
    linked_activity: Option<LinkedLetterActivityDto>,
    letterhead: LetterheadDto,
    signers: Vec<LetterSignerSnapshotDto>,
    signed_archive: Option<AttachmentSummaryDto>,
    created_by_name: Option<String>,
    issued_by_name: Option<String>,
    voided_by_name: Option<String>,
}

#[expect(
    clippy::too_many_lines,
    reason = "Pure 1-to-1 field mapping into 54-field LetterDetailDto"
)]
fn build_letter_detail_dto(r: LetterRecord, b: DetailBundle) -> LetterDetailDto {
    LetterDetailDto {
        id: r.id,
        letter_type: r.letter_type,
        warning_level: r.warning_level,
        status: r.status,
        semester_id: r.semester_id,
        academic_year_label: r.academic_year_label,
        letter_year: r.letter_year,
        sequence_number: r.sequence_number,
        letter_number: r.letter_number,
        letter_date: r.letter_date,
        city: r.city,
        subject: r.subject,
        attachment_label: r.attachment_label,
        subject_kind: r.subject_kind,
        student_id: r.student_id,
        student_user_id: r.student_user_id,
        student_nis: r.student_nis_snapshot,
        student_name: r.student_name_snapshot,
        classroom_name: r.classroom_name_snapshot,
        birth_place_date: r.birth_place_date_snapshot,
        parent_name: r.parent_name_snapshot,
        recipient_name: r.recipient_name,
        recipient_address: r.recipient_address,
        details: r.details,
        body_text: r.body_text,
        incident_id: r.incident_id,
        case_id: r.case_id,
        activity_id: r.activity_id,
        linked_incident: b.linked_incident,
        linked_case: b.linked_case,
        linked_activity: b.linked_activity,
        primary_signer_id: r.primary_signer_id,
        secondary_signer_id: r.secondary_signer_id,
        include_student_signature: r.include_student_signature,
        include_parent_signature: r.include_parent_signature,
        use_digital_signature: r.use_digital_signature,
        use_digital_stamp: r.use_digital_stamp,
        letterhead: b.letterhead,
        signers: b.signers,
        subjects: b.subjects,
        attachments: b.attachments,
        signed_archive: b.signed_archive,
        issued_at: r.issued_at,
        issued_by_user_id: r.issued_by_user_id,
        issued_by_name: b.issued_by_name,
        voided_at: r.voided_at,
        voided_by_user_id: r.voided_by_user_id,
        voided_by_name: b.voided_by_name,
        void_reason: r.void_reason,
        notes: r.notes,
        created_by_user_id: r.created_by_user_id,
        created_by_name: b.created_by_name,
        updated_by_user_id: r.updated_by_user_id,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

async fn resolve_detail_user_names(
    state: &CounselingState,
    r: &LetterRecord,
    best_effort_names: bool,
) -> Result<(Option<String>, Option<String>, Option<String>), AppError> {
    let mut user_ids = vec![r.created_by_user_id];
    user_ids.extend(r.issued_by_user_id);
    user_ids.extend(r.voided_by_user_id);
    let names = if best_effort_names {
        resolve_user_names_best_effort(state, &user_ids).await
    } else {
        resolve_user_names(state, &user_ids).await?
    };
    Ok((
        names.get(&r.created_by_user_id).cloned(),
        r.issued_by_user_id.and_then(|id| names.get(&id).cloned()),
        r.voided_by_user_id.and_then(|id| names.get(&id).cloned()),
    ))
}

pub(super) async fn load_and_map_letter_detail(
    state: &CounselingState,
    r: LetterRecord,
    best_effort_names: bool,
) -> Result<LetterDetailDto, AppError> {
    let subjects = repo::subjects::list_subjects_for_letter(&state.pool, r.id).await?;
    let attachments = repo::attachment_cmds::list_letter_attachments(&state.pool, r.id).await?;
    let (linked_inc, linked_case, linked_act) =
        repo::relations::load_linked_summaries(&state.pool, &r).await?;
    let (letterhead, signers) = resolve_letterhead_and_signers(&state.pool, &r).await?;
    let signed_archive = match r.signed_archive_attachment_id {
        Some(aid) => repo::relations::find_attachments_map_by_ids(&state.pool, &[aid])
            .await?
            .remove(&aid)
            .map(AttachmentSummaryDto::from),
        None => None,
    };
    let (created_by_name, issued_by_name, voided_by_name) =
        resolve_detail_user_names(state, &r, best_effort_names).await?;
    Ok(build_letter_detail_dto(
        r,
        DetailBundle {
            subjects: subjects.into_iter().map(LetterSubjectDto::from).collect(),
            attachments: attachments
                .into_iter()
                .map(LetterAttachmentDto::from)
                .collect(),
            linked_incident: linked_inc.map(|v| LinkedLetterIncidentDto {
                id: v.id,
                kind: v.kind,
                occurred_on: v.occurred_on,
                summary: v.summary,
            }),
            linked_case: linked_case.map(|v| LinkedLetterCaseDto {
                id: v.id,
                case_number: v.case_number,
                title: v.title,
                status: v.status,
            }),
            linked_activity: linked_act.map(|v| LinkedLetterActivityDto {
                id: v.id,
                title: v.title,
                start_date: v.start_date.to_jiff(),
                end_date: v.end_date.to_jiff(),
            }),
            letterhead,
            signers,
            signed_archive,
            created_by_name,
            issued_by_name,
            voided_by_name,
        },
    ))
}
