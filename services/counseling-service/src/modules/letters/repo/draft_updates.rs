use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde_json::Value;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::letters::domain::LetterSubjectKind;
use crate::modules::letters::repo::commands::lock_letter_for_update;
use crate::modules::letters::repo::queries::find_letter_by_id;
use crate::modules::letters::repo::references::ensure_no_cross_student_evidence_in_tx;
use crate::modules::letters::repo::subjects::replace_subjects_in_tx;
use crate::modules::letters::repo::{LetterRecord, NewLetterSubject};

pub(in crate::modules::letters) struct DraftLetterPatch {
    pub semester_id: PatchField<Uuid>,
    pub academic_year_label: PatchField<String>,
    pub letter_date: Option<Date>,
    pub city: Option<String>,
    pub subject: Option<String>,
    pub attachment_label: Option<String>,
    pub subject_kind: Option<LetterSubjectKind>,
    pub student_id_patch: PatchField<Uuid>,
    pub student_user_id_patch: PatchField<Uuid>,
    pub student_nis_patch: PatchField<String>,
    pub student_name_patch: PatchField<String>,
    pub classroom_name_patch: PatchField<String>,
    pub parent_name_patch: PatchField<String>,
    pub birth_place_date_patch: PatchField<String>,
    pub recipient_name_patch: PatchField<String>,
    pub recipient_address_patch: PatchField<String>,
    pub warning_level_patch: PatchField<i16>,
    pub details_json: Option<Value>,
    pub body_text: Option<String>,
    pub incident_id: PatchField<Uuid>,
    pub case_id: PatchField<Uuid>,
    pub activity_id: PatchField<Uuid>,
    pub primary_signer_id: PatchField<Uuid>,
    pub secondary_signer_id: PatchField<Uuid>,
    pub include_student_signature: Option<bool>,
    pub include_parent_signature: Option<bool>,
    pub use_digital_signature: Option<bool>,
    pub use_digital_stamp: Option<bool>,
    pub notes: PatchField<String>,
    pub subjects: Option<Vec<NewLetterSubject>>,
    pub target_students: Vec<Uuid>,
}

const UPDATE_HEADER_SQL: &str = "
    UPDATE counseling_letters
    SET semester_id = CASE WHEN $2 THEN $3 ELSE semester_id END,
        academic_year_label = CASE WHEN $4 THEN $5 ELSE academic_year_label END,
        letter_date = COALESCE($6, letter_date),
        letter_year = COALESCE($7, letter_year),
        city = COALESCE($8, city),
        subject = COALESCE($9, subject),
        attachment_label = COALESCE($10, attachment_label),
        subject_kind = COALESCE($11, subject_kind),
        student_id = CASE WHEN $12 THEN $13 ELSE student_id END,
        student_user_id = CASE WHEN $14 THEN $15 ELSE student_user_id END,
        student_nis_snapshot = CASE WHEN $16 THEN $17 ELSE student_nis_snapshot END,
        student_name_snapshot = CASE WHEN $18 THEN $19 ELSE student_name_snapshot END,
        classroom_name_snapshot = CASE WHEN $20 THEN $21 ELSE classroom_name_snapshot END,
        parent_name_snapshot = CASE WHEN $22 THEN $23 ELSE parent_name_snapshot END,
        birth_place_date_snapshot = CASE WHEN $24 THEN $25 ELSE birth_place_date_snapshot END,
        recipient_name = CASE WHEN $26 THEN $27 ELSE recipient_name END,
        recipient_address = CASE WHEN $28 THEN $29 ELSE recipient_address END
    WHERE id = $1 AND deleted_at IS NULL
";

async fn update_draft_header_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    patch: &DraftLetterPatch,
) -> Result<(), AppError> {
    let letter_year = patch.letter_date.map(jiff::civil::Date::year);
    sqlx::query(UPDATE_HEADER_SQL)
        .bind(id)
        .bind(patch.semester_id.is_changed())
        .bind(patch.semester_id.value().copied())
        .bind(patch.academic_year_label.is_changed())
        .bind(patch.academic_year_label.value())
        .bind((patch.letter_date).map(jiff_sqlx::Date::from))
        .bind(letter_year)
        .bind(&patch.city)
        .bind(&patch.subject)
        .bind(&patch.attachment_label)
        .bind(patch.subject_kind.map(LetterSubjectKind::as_db))
        .bind(patch.student_id_patch.is_changed())
        .bind(patch.student_id_patch.value().copied())
        .bind(patch.student_user_id_patch.is_changed())
        .bind(patch.student_user_id_patch.value().copied())
        .bind(patch.student_nis_patch.is_changed())
        .bind(patch.student_nis_patch.value())
        .bind(patch.student_name_patch.is_changed())
        .bind(patch.student_name_patch.value())
        .bind(patch.classroom_name_patch.is_changed())
        .bind(patch.classroom_name_patch.value())
        .bind(patch.parent_name_patch.is_changed())
        .bind(patch.parent_name_patch.value())
        .bind(patch.birth_place_date_patch.is_changed())
        .bind(patch.birth_place_date_patch.value())
        .bind(patch.recipient_name_patch.is_changed())
        .bind(patch.recipient_name_patch.value())
        .bind(patch.recipient_address_patch.is_changed())
        .bind(patch.recipient_address_patch.value())
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn update_draft_body_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    actor_uuid: Uuid,
    patch: &DraftLetterPatch,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE counseling_letters
         SET warning_level = CASE WHEN $2 THEN $3 ELSE warning_level END,
             details_json = COALESCE($4, details_json),
             body_text = COALESCE($5, body_text),
             incident_id = CASE WHEN $6 THEN $7 ELSE incident_id END,
             case_id = CASE WHEN $8 THEN $9 ELSE case_id END,
             activity_id = CASE WHEN $10 THEN $11 ELSE activity_id END,
             primary_signer_id = CASE WHEN $12 THEN $13 ELSE primary_signer_id END,
             secondary_signer_id = CASE WHEN $14 THEN $15 ELSE secondary_signer_id END,
             include_student_signature = COALESCE($16, include_student_signature),
             include_parent_signature = COALESCE($17, include_parent_signature),
             use_digital_signature = COALESCE($18, use_digital_signature),
             use_digital_stamp = COALESCE($19, use_digital_stamp),
             notes = CASE WHEN $20 THEN $21 ELSE notes END,
             updated_by_user_id = $22,
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(patch.warning_level_patch.is_changed())
    .bind(patch.warning_level_patch.value().copied())
    .bind(&patch.details_json)
    .bind(&patch.body_text)
    .bind(patch.incident_id.is_changed())
    .bind(patch.incident_id.value().copied())
    .bind(patch.case_id.is_changed())
    .bind(patch.case_id.value().copied())
    .bind(patch.activity_id.is_changed())
    .bind(patch.activity_id.value().copied())
    .bind(patch.primary_signer_id.is_changed())
    .bind(patch.primary_signer_id.value().copied())
    .bind(patch.secondary_signer_id.is_changed())
    .bind(patch.secondary_signer_id.value().copied())
    .bind(patch.include_student_signature)
    .bind(patch.include_parent_signature)
    .bind(patch.use_digital_signature)
    .bind(patch.use_digital_stamp)
    .bind(patch.notes.is_changed())
    .bind(patch.notes.value())
    .bind(actor_uuid)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(in crate::modules::letters) async fn update_draft_letter(
    pool: &PgPool,
    id: Uuid,
    actor_uuid: Uuid,
    patch: &DraftLetterPatch,
) -> Result<LetterRecord, AppError> {
    let mut tx = pool.begin().await?;
    let status = lock_letter_for_update(&mut tx, id).await?;
    if !status.can_edit_draft() {
        return Err(AppError::conflict(
            "LETTER_NOT_DRAFT",
            "Hanya surat berstatus DRAFT yang dapat diubah",
        ));
    }
    ensure_no_cross_student_evidence_in_tx(&mut tx, id, &patch.target_students).await?;
    update_draft_header_in_tx(&mut tx, id, patch).await?;
    update_draft_body_in_tx(&mut tx, id, actor_uuid, patch).await?;
    if let Some(ref subjects) = patch.subjects {
        replace_subjects_in_tx(&mut tx, id, subjects).await?;
    }
    tx.commit().await?;
    find_letter_by_id(pool, id).await
}
