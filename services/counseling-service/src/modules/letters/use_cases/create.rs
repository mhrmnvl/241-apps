use chrono::Datelike;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::letters::domain::{CreateLetterInput, LetterType};
use crate::modules::letters::repo::{self, NewLetter};
use crate::modules::letters::use_cases::detail_mapper::load_and_map_letter_detail;
use crate::modules::letters::use_cases::dto::LetterDetailDto;
use crate::modules::letters::use_cases::resolve_inputs::{
    resolve_default_signers, resolve_semester_and_ay,
};
use crate::modules::letters::use_cases::resolve_subjects::{
    ResolvedSubjectFields, resolve_create_subjects,
};
use crate::modules::letters::use_cases::write_letter_audit;
use crate::state::CounselingState;

struct ResolvedCreateMeta {
    city: String,
    attachment_label: String,
    semester_id: Option<Uuid>,
    ay_label: Option<String>,
    primary_signer_id: Option<Uuid>,
    secondary_signer_id: Option<Uuid>,
    details_json: serde_json::Value,
}

async fn resolve_create_meta(
    state: &CounselingState,
    validated: &CreateLetterInput,
) -> Result<ResolvedCreateMeta, AppError> {
    let settings = repo::settings::get_settings(&state.pool).await?;
    let city = validated
        .city
        .clone()
        .unwrap_or_else(|| settings.default_city.clone());
    let attachment_label = validated
        .attachment_label
        .clone()
        .unwrap_or_else(|| "-".to_owned());
    let (semester_id, ay_label) = resolve_semester_and_ay(
        state,
        validated.semester_id,
        validated.academic_year_label.clone(),
    )
    .await?;
    let (primary_signer_id, secondary_signer_id) = resolve_default_signers(
        &state.pool,
        validated.letter_type,
        validated.primary_signer_id,
        validated.secondary_signer_id,
    )
    .await?;
    let details_json = serde_json::to_value(&validated.details)
        .map_err(|e| AppError::internal(format!("failed to serialize letter details: {e}")))?;
    Ok(ResolvedCreateMeta {
        city,
        attachment_label,
        semester_id,
        ay_label,
        primary_signer_id,
        secondary_signer_id,
        details_json,
    })
}

async fn insert_validated_letter(
    state: &CounselingState,
    actor_uuid: Uuid,
    validated: &CreateLetterInput,
    warning_level: Option<i16>,
    subj: &ResolvedSubjectFields,
) -> Result<repo::LetterRecord, AppError> {
    let meta = resolve_create_meta(state, validated).await?;
    let row = NewLetter {
        letter_type: validated.letter_type,
        warning_level,
        semester_id: meta.semester_id,
        academic_year_label: meta.ay_label.as_deref(),
        letter_year: validated.letter_date.year(),
        letter_date: validated.letter_date,
        city: &meta.city,
        subject: &validated.subject,
        attachment_label: &meta.attachment_label,
        subject_kind: subj.subject_kind,
        student_id: subj.student_id,
        student_user_id: subj.student_user_id,
        student_nis_snapshot: subj.student_nis.as_deref(),
        student_name_snapshot: subj.student_name.as_deref(),
        classroom_name_snapshot: subj.classroom_name.as_deref(),
        birth_place_date_snapshot: validated.birth_place_date.as_deref(),
        parent_name_snapshot: subj.parent_name.as_deref(),
        recipient_name: subj.recipient_name.as_deref(),
        recipient_address: validated.recipient_address.as_deref(),
        details_json: meta.details_json,
        body_text: &validated.body_text,
        incident_id: validated.incident_id,
        case_id: validated.case_id,
        activity_id: validated.activity_id,
        primary_signer_id: meta.primary_signer_id,
        secondary_signer_id: meta.secondary_signer_id,
        include_student_signature: validated
            .include_student_signature
            .unwrap_or(validated.letter_type == LetterType::StatementLetter),
        include_parent_signature: validated.include_parent_signature.unwrap_or(false),
        use_digital_signature: validated.use_digital_signature.unwrap_or(false),
        use_digital_stamp: validated.use_digital_stamp.unwrap_or(false),
        notes: validated.notes.as_deref(),
        created_by_user_id: actor_uuid,
    };
    repo::commands::insert_letter(&state.pool, &row, &subj.subjects).await
}

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    input: CreateLetterInput,
) -> Result<LetterDetailDto, AppError> {
    let (validated, warning_level) = input.validate()?;
    let subj = resolve_create_subjects(state, &validated).await?;
    repo::references::validate_linked_references(
        &state.pool,
        validated.incident_id,
        validated.case_id,
        validated.activity_id,
        subj.target_student_ids.as_deref(),
    )
    .await?;
    let created =
        insert_validated_letter(state, actor_uuid, &validated, warning_level, &subj).await?;
    write_letter_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.letter.created",
        "counseling_letter",
        created.id,
        Some(json!({
            "letterType": created.letter_type,
            "letterYear": created.letter_year,
            "studentId": created.student_id,
        })),
    )
    .await;
    load_and_map_letter_detail(state, created, true).await
}
