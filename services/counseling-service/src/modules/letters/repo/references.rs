use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

fn check_student_scoped_ref(
    student_id: Option<Uuid>,
    missing: &str,
    mismatch: &str,
    target_students: Option<&[Uuid]>,
) -> Result<(), AppError> {
    let sid =
        student_id.ok_or_else(|| AppError::bad_request(missing))?;
    if !target_students.is_some_and(|list| list.contains(&sid)) {
        return Err(AppError::bad_request(mismatch));
    }
    Ok(())
}

pub(in crate::modules::letters) async fn validate_linked_references(
    pool: &PgPool,
    incident_id: Option<Uuid>,
    case_id: Option<Uuid>,
    activity_id: Option<Uuid>,
    target_students: Option<&[Uuid]>,
) -> Result<(), AppError> {
    if let Some(iid) = incident_id {
        let sid: Option<Uuid> = sqlx::query_scalar(
            "SELECT student_id FROM student_incidents WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(iid)
        .fetch_optional(pool)
        .await?;
        check_student_scoped_ref(
            sid,
            "INCIDENT_NOT_FOUND",
            "LETTER_INCIDENT_MISMATCH",
            target_students,
        )?;
    }
    if let Some(cid) = case_id {
        let sid: Option<Uuid> = sqlx::query_scalar(
            "SELECT student_id FROM counseling_cases WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(cid)
        .fetch_optional(pool)
        .await?;
        check_student_scoped_ref(
            sid,
            "COUNSELING_CASE_NOT_FOUND",
            "LETTER_CASE_MISMATCH",
            target_students,
        )?;
    }
    if let Some(aid) = activity_id {
        let found: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM student_activities WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(aid)
        .fetch_optional(pool)
        .await?;
        if found.is_none() {
            return Err(AppError::bad_request("ACTIVITY_NOT_FOUND"));
        }
    }
    Ok(())
}

pub(in crate::modules::letters) async fn ensure_no_cross_student_evidence_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    letter_id: Uuid,
    target_students: &[Uuid],
) -> Result<(), AppError> {
    let has_mismatch: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1
             FROM counseling_letter_attachments la
             JOIN incident_evidences ie ON ie.id = la.source_incident_evidence_id
             JOIN student_incidents si ON si.id = ie.incident_id
             WHERE la.letter_id = $1
               AND si.deleted_at IS NULL
               AND NOT (si.student_id = ANY($2))
         )",
    )
    .bind(letter_id)
    .bind(target_students)
    .fetch_one(&mut **tx)
    .await?;
    if has_mismatch {
        return Err(AppError::bad_request("CROSS_STUDENT_EVIDENCE"));
    }
    Ok(())
}
