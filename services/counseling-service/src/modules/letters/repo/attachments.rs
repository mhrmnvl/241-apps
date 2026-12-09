use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::attachments::lock_active_attachment_in_tx;
use crate::modules::letters::domain::{
    LetterStatus, LetterSubjectKind, LinkEvidenceInput, truncate_chars,
};
use crate::modules::letters::repo::LetterAttachmentRecord;
use crate::modules::letters::repo::attachment_cmds::find_letter_attachment_by_id;
use crate::modules::letters::repo::subjects::list_subject_student_ids_in_tx;

#[derive(FromRow)]
pub(super) struct LockedDraftLetter {
    status: String,
    subject_kind: String,
    student_id: Option<Uuid>,
}

#[derive(FromRow)]
struct EvidenceLookupRow {
    attachment_id: Uuid,
    student_id: Uuid,
    caption: Option<String>,
    original_name: String,
}

pub(super) async fn lock_draft_letter_for_attachment(
    tx: &mut Transaction<'_, Postgres>,
    letter_id: Uuid,
) -> Result<LockedDraftLetter, AppError> {
    let row: Option<LockedDraftLetter> = sqlx::query_as(
        "SELECT status, subject_kind, student_id
         FROM counseling_letters
         WHERE id = $1 AND deleted_at IS NULL
         FOR UPDATE",
    )
    .bind(letter_id)
    .fetch_optional(&mut **tx)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("Surat tidak ditemukan"))?;
    let status = LetterStatus::from_db(&row.status)?;
    if !status.can_edit_draft() {
        return Err(AppError::conflict(
            "LETTER_NOT_DRAFT",
            "Lampiran hanya dapat diubah pada surat berstatus DRAFT",
        ));
    }
    Ok(row)
}

async fn load_and_verify_evidence_scope(
    tx: &mut Transaction<'_, Postgres>,
    letter_id: Uuid,
    draft: &LockedDraftLetter,
    incident_evidence_id: Uuid,
) -> Result<EvidenceLookupRow, AppError> {
    let ev: Option<EvidenceLookupRow> = sqlx::query_as(
        "SELECT ie.attachment_id, si.student_id, ie.caption, ca.original_name
         FROM incident_evidences ie
         JOIN student_incidents si ON si.id = ie.incident_id
         JOIN counseling_attachments ca ON ca.id = ie.attachment_id
         WHERE ie.id = $1 AND si.deleted_at IS NULL AND ca.deleted_at IS NULL",
    )
    .bind(incident_evidence_id)
    .fetch_optional(&mut **tx)
    .await?;
    let ev = ev.ok_or_else(|| AppError::not_found("Bukti insiden tidak ditemukan"))?;
    let kind = LetterSubjectKind::from_db(&draft.subject_kind)?;
    let mut allowed = Vec::new();
    if kind == LetterSubjectKind::Student {
        allowed.extend(draft.student_id);
        allowed.extend(list_subject_student_ids_in_tx(tx, letter_id).await?);
    }
    if !allowed.contains(&ev.student_id) {
        return Err(AppError::bad_request_code(
            "CROSS_STUDENT_EVIDENCE",
            "Bukti insiden bukan milik santri pada surat ini",
        ));
    }
    Ok(ev)
}

pub(in crate::modules::letters) async fn link_incident_evidence(
    pool: &PgPool,
    letter_id: Uuid,
    input: &LinkEvidenceInput,
) -> Result<LetterAttachmentRecord, AppError> {
    let mut tx = pool.begin().await?;
    let draft = lock_draft_letter_for_attachment(&mut tx, letter_id).await?;
    let ev = load_and_verify_evidence_scope(&mut tx, letter_id, &draft, input.incident_evidence_id)
        .await?;
    lock_active_attachment_in_tx(&mut tx, ev.attachment_id).await?;
    let label = input
        .label
        .as_deref()
        .or_else(|| {
            ev.caption
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
        })
        .unwrap_or(&ev.original_name);
    let clean_label = truncate_chars(label, 200);
    let entry_id: Uuid = sqlx::query_scalar(
        "INSERT INTO counseling_letter_attachments
            (letter_id, attachment_id, source_incident_evidence_id, label, include_in_print, sort_order)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id",
    )
    .bind(letter_id)
    .bind(ev.attachment_id)
    .bind(input.incident_evidence_id)
    .bind(&clean_label)
    .bind(input.include_in_print.unwrap_or(true))
    .bind(input.sort_order.unwrap_or(0))
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    find_letter_attachment_by_id(pool, entry_id).await
}

#[derive(FromRow)]
struct IncidentEvidenceAttachmentRow {
    id: Uuid,
    attachment_id: Uuid,
    raw_label: String,
    sort_order: i32,
}

pub(super) async fn auto_link_incident_evidences_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    letter_id: Uuid,
    incident_id: Uuid,
) -> Result<usize, AppError> {
    let rows: Vec<IncidentEvidenceAttachmentRow> = sqlx::query_as(
        "SELECT ie.id, ie.attachment_id,
                COALESCE(NULLIF(TRIM(ie.caption), ''), ca.original_name) AS raw_label,
                ie.sort_order
         FROM incident_evidences ie
         JOIN student_incidents si ON si.id = ie.incident_id
         JOIN counseling_attachments ca ON ca.id = ie.attachment_id
         WHERE ie.incident_id = $1 AND si.deleted_at IS NULL AND ca.deleted_at IS NULL
         ORDER BY ie.sort_order ASC, ie.created_at ASC, ie.id ASC",
    )
    .bind(incident_id)
    .fetch_all(&mut **tx)
    .await?;

    for ev in &rows {
        lock_active_attachment_in_tx(tx, ev.attachment_id).await?;
        let label = truncate_chars(&ev.raw_label, 200);
        sqlx::query(
            "INSERT INTO counseling_letter_attachments
                (letter_id, attachment_id, source_incident_evidence_id, label, include_in_print, sort_order)
             VALUES ($1, $2, $3, $4, TRUE, $5)",
        )
        .bind(letter_id)
        .bind(ev.attachment_id)
        .bind(ev.id)
        .bind(&label)
        .bind(ev.sort_order)
        .execute(&mut **tx)
        .await?;
    }
    Ok(rows.len())
}
