use crate::shared::active_period::UPCOMING;
use jiff_sqlx::ToSqlx;
use service_kit::error::AppError;
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

#[derive(FromRow)]
pub(super) struct ScheduleSemester {
    pub id: Uuid,
    academic_year_id: Uuid,
    editable: bool,
}

#[derive(FromRow)]
pub(super) struct AssignmentPair {
    pub id: Uuid,
    pub employee_id: Uuid,
}

pub(super) async fn resolve_semester_tx(
    tx: &mut Transaction<'_, Postgres>,
    semester_id: Option<Uuid>,
    today: jiff::civil::Date,
) -> Result<ScheduleSemester, AppError> {
    let sql = format!(
        "SELECT s.id, s.academic_year_id, (s.is_active OR ({UPCOMING})) AS editable
         FROM semesters s
         JOIN academic_years ay ON ay.id = s.academic_year_id
         WHERE (($2::uuid IS NULL AND s.is_active) OR s.id = $2)
           AND s.deleted_at IS NULL AND ay.deleted_at IS NULL
         LIMIT 1 FOR SHARE OF s"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(today.to_sqlx())
        .bind(semester_id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| match semester_id {
            Some(_) => AppError::bad_request("SEMESTER_NOT_FOUND"),
            None => AppError::conflict("NO_ACTIVE_SEMESTER"),
        })
}

pub(super) async fn validate_classroom_and_slots_tx(
    tx: &mut Transaction<'_, Postgres>,
    classroom_id: Uuid,
    semester: &ScheduleSemester,
    explicit: bool,
    slot_ids: &[Uuid],
) -> Result<(), AppError> {
    let cls_year: Option<Uuid> = sqlx::query_scalar(
        "SELECT c.academic_year_id
         FROM classrooms c
         JOIN grades g ON g.id = c.grade_id
         JOIN academic_years ay ON ay.id = c.academic_year_id
         WHERE c.id = $1
           AND c.deleted_at IS NULL AND g.deleted_at IS NULL AND ay.deleted_at IS NULL FOR SHARE OF c",
    )
    .bind(classroom_id)
    .fetch_optional(&mut **tx)
    .await?;
    let year = cls_year.ok_or_else(|| AppError::not_found("CLASSROOM_NOT_FOUND"))?;
    if year != semester.academic_year_id {
        return Err(if explicit {
            AppError::bad_request("CLASSROOM_AND_SEMESTER_YEAR_DIFFER")
        } else {
            AppError::bad_request("CLASSROOM_NOT_IN_ACTIVE_YEAR")
        });
    }
    if !semester.editable {
        return Err(AppError::bad_request("SCHEDULE_SEMESTER_LOCKED"));
    }
    if slot_ids.is_empty() {
        return Ok(());
    }
    let found: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM time_slots ts
         JOIN time_slot_types tst ON tst.id = ts.type_id
         WHERE ts.id = ANY($1) AND ts.deleted_at IS NULL AND tst.deleted_at IS NULL",
    )
    .bind(slot_ids)
    .fetch_one(&mut **tx)
    .await?;
    if found != i64::try_from(slot_ids.len()).unwrap_or(i64::MAX) {
        return Err(AppError::bad_request("TIME_SLOT_NOT_FOUND"));
    }
    Ok(())
}

pub(super) async fn resolve_ta_tx(
    tx: &mut Transaction<'_, Postgres>,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
    assignment_id: Option<Uuid>,
) -> Result<AssignmentPair, AppError> {
    let existing: Option<AssignmentPair> = sqlx::query_as(
        "SELECT ta.id, ta.employee_id
         FROM teaching_assignments ta
         JOIN subjects subj ON subj.id = ta.subject_id
         WHERE ta.classroom_id = $1 AND ta.subject_id = $2 AND ta.semester_id = $3
           AND ($4::uuid IS NULL OR ta.id=$4)
           AND ta.deleted_at IS NULL AND subj.deleted_at IS NULL
         ORDER BY ta.id ASC LIMIT 1 FOR SHARE OF ta",
    )
    .bind(classroom_id)
    .bind(subject_id)
    .bind(semester_id)
    .bind(assignment_id)
    .fetch_optional(&mut **tx)
    .await?;
    if let Some(pair) = existing {
        return Ok(pair);
    }
    let subject_name: String =
        sqlx::query_scalar("SELECT name FROM subjects WHERE id = $1 AND deleted_at IS NULL")
            .bind(subject_id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| AppError::bad_request("SUBJECT_NOT_FOUND"))?;
    Err(AppError::bad_request("SUBJECT_HAS_NO_TEACHER").with("subjectName", &subject_name))
}
