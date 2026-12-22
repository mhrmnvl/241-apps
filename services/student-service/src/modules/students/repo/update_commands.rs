use platform_core::error::AppError;
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

use super::StudentRow;
use super::commands::map_student_conflict;
use crate::modules::students::domain::update_inputs::ValidatedUpdateStudent;
use crate::modules::students::domain::{FamilyStatus, StudentStatus};

const UPDATE_STUDENT_SQL: &str = "UPDATE students \
    SET nis = COALESCE($2, nis), \
        nisn = COALESCE($3, nisn), \
        status = COALESCE($4, status), \
        grade_id = CASE WHEN $5 THEN $6 ELSE grade_id END, \
        child_order = CASE WHEN $7 THEN $8 ELSE child_order END, \
        sibling_count = CASE WHEN $9 THEN $10 ELSE sibling_count END, \
        family_status = CASE WHEN $11 THEN $12 ELSE family_status END, \
        previous_school_name = CASE WHEN $13 THEN $14 ELSE previous_school_name END, \
        previous_school_npsn = CASE WHEN $15 THEN $16 ELSE previous_school_npsn END, \
        previous_school_address = CASE WHEN $17 THEN $18 ELSE previous_school_address END, \
        admitted_at = CASE WHEN $19 THEN $20 ELSE admitted_at END, \
        admitted_grade_id = CASE WHEN $21 THEN $22 ELSE admitted_grade_id END \
    WHERE id = $1 AND deleted_at IS NULL \
    RETURNING id, user_id, nis, nisn, status, grade_id, \
              child_order, sibling_count, family_status, \
              previous_school_name, previous_school_npsn, previous_school_address, \
              admitted_at, admitted_grade_id";

pub(crate) async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    input: &ValidatedUpdateStudent,
) -> Result<Option<StudentRow>, AppError> {
    sqlx::query_as::<_, StudentRow>(UPDATE_STUDENT_SQL)
        .bind(id)
        .bind(input.nis.as_deref())
        .bind(input.nisn.as_deref())
        .bind(input.status.map(StudentStatus::as_str))
        .bind(input.grade_id.is_changed())
        .bind(input.grade_id.value().copied())
        .bind(input.child_order.is_changed())
        .bind(input.child_order.value().copied())
        .bind(input.sibling_count.is_changed())
        .bind(input.sibling_count.value().copied())
        .bind(input.family_status.is_changed())
        .bind(
            input
                .family_status
                .value()
                .copied()
                .map(FamilyStatus::as_str),
        )
        .bind(input.previous_school_name.is_changed())
        .bind(input.previous_school_name.value().map(String::as_str))
        .bind(input.previous_school_npsn.is_changed())
        .bind(input.previous_school_npsn.value().map(String::as_str))
        .bind(input.previous_school_address.is_changed())
        .bind(input.previous_school_address.value().map(String::as_str))
        .bind(input.admitted_at.is_changed())
        .bind(
            input
                .admitted_at
                .value()
                .copied()
                .map(jiff_sqlx::Date::from),
        )
        .bind(input.admitted_grade_id.is_changed())
        .bind(input.admitted_grade_id.value().copied())
        .fetch_optional(executor)
        .await
        .map_err(|err| {
            map_student_conflict(
                err,
                input.nis.as_deref().unwrap_or_default(),
                input.nisn.as_deref().unwrap_or_default(),
            )
        })
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE students SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(deleted.is_some())
}
