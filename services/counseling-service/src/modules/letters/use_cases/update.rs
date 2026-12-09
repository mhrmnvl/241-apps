use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde_json::json;
use uuid::Uuid;

use crate::modules::letters::domain::{LetterType, UpdateLetterInput};
use crate::modules::letters::repo;
use crate::modules::letters::repo::draft_updates::DraftLetterPatch;
use crate::modules::letters::use_cases::detail_mapper::load_and_map_letter_detail;
use crate::modules::letters::use_cases::dto::LetterDetailDto;
use crate::modules::letters::use_cases::resolve_inputs::validate_explicit_signer;
use crate::modules::letters::use_cases::update_subjects::{
    resolve_dispensation_patch, resolve_non_dispensation_patch,
};
use crate::modules::letters::use_cases::write_letter_audit;
use crate::state::CounselingState;

fn effective_patch_id(existing: Option<Uuid>, patch: &PatchField<Uuid>) -> Option<Uuid> {
    match patch {
        PatchField::Unchanged => existing,
        PatchField::Clear => None,
        PatchField::Set(v) => Some(*v),
    }
}

fn build_empty_patch(
    validated: &UpdateLetterInput,
    warning_level: Option<i16>,
) -> Result<DraftLetterPatch, AppError> {
    let details_json = validated
        .details
        .as_ref()
        .map(serde_json::to_value)
        .transpose()
        .map_err(|e| AppError::internal(format!("failed to serialize letter details: {e}")))?;
    Ok(DraftLetterPatch {
        semester_id: validated.semester_id.clone(),
        academic_year_label: validated.academic_year_label.clone(),
        letter_date: validated.letter_date,
        city: validated.city.clone(),
        subject: validated.subject.clone(),
        attachment_label: validated.attachment_label.clone(),
        subject_kind: validated.subject_kind,
        student_id_patch: PatchField::Unchanged,
        student_user_id_patch: PatchField::Unchanged,
        student_nis_patch: PatchField::Unchanged,
        student_name_patch: PatchField::Unchanged,
        classroom_name_patch: PatchField::Unchanged,
        parent_name_patch: validated.parent_name.clone(),
        birth_place_date_patch: validated.birth_place_date.clone(),
        recipient_name_patch: validated.recipient_name.clone(),
        recipient_address_patch: validated.recipient_address.clone(),
        warning_level_patch: warning_level.map_or(PatchField::Unchanged, PatchField::Set),
        details_json,
        body_text: validated.body_text.clone(),
        incident_id: validated.incident_id.clone(),
        case_id: validated.case_id.clone(),
        activity_id: validated.activity_id.clone(),
        primary_signer_id: validated.primary_signer_id.clone(),
        secondary_signer_id: validated.secondary_signer_id.clone(),
        include_student_signature: validated.include_student_signature,
        include_parent_signature: validated.include_parent_signature,
        use_digital_signature: validated.use_digital_signature,
        use_digital_stamp: validated.use_digital_stamp,
        notes: validated.notes.clone(),
        subjects: None,
        target_students: Vec::new(),
    })
}

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    id: Uuid,
    input: UpdateLetterInput,
) -> Result<LetterDetailDto, AppError> {
    let existing = repo::queries::find_letter_by_id(&state.pool, id).await?;
    if !existing.status.can_edit_draft() {
        return Err(AppError::conflict(
            "LETTER_NOT_DRAFT",
            "Hanya surat berstatus DRAFT yang dapat diubah",
        ));
    }
    let (validated, warning_level) = input.validate(existing.letter_type)?;
    let mut patch = build_empty_patch(&validated, warning_level)?;
    let target_students = if existing.letter_type == LetterType::Dispensation {
        resolve_dispensation_patch(state, &existing, &validated, &mut patch).await?
    } else {
        resolve_non_dispensation_patch(state, &existing, &validated, &mut patch).await?
    };
    repo::references::validate_linked_references(
        &state.pool,
        effective_patch_id(existing.incident_id, &validated.incident_id),
        effective_patch_id(existing.case_id, &validated.case_id),
        effective_patch_id(existing.activity_id, &validated.activity_id),
        target_students.as_deref(),
    )
    .await?;
    patch.target_students = target_students.unwrap_or_default();
    validate_explicit_signer(&state.pool, validated.primary_signer_id.value().copied()).await?;
    validate_explicit_signer(&state.pool, validated.secondary_signer_id.value().copied()).await?;
    let updated =
        repo::draft_updates::update_draft_letter(&state.pool, id, actor_uuid, &patch).await?;
    write_letter_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.letter.updated",
        "counseling_letter",
        updated.id,
        Some(json!({ "letterType": updated.letter_type, "status": updated.status })),
    )
    .await;
    load_and_map_letter_detail(state, updated, true).await
}
