use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use service_kit::error::AppError;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::modules::teaching_assignments::domain::ValidatedUpdateTeachingAssignment;

const UPCOMING: &str =
    "NOT s.is_active AND s.deleted_at IS NULL AND s.start_date IS NOT NULL AND s.start_date > $1";

pub(super) const HAS_SCHEDULE: &str = "EXISTS (SELECT 1 FROM schedules j WHERE j.teaching_assignment_id = ta.id AND j.deleted_at IS NULL)";

pub(super) fn blocker() -> String {
    format!(
        "CASE WHEN {HAS_SCHEDULE} THEN 'SCHEDULES'
              WHEN NOT ({UPCOMING}) THEN 'POSSIBLE_SCORES' END"
    )
}

#[derive(FromRow, PartialEq, Eq)]
struct Scope {
    classroom: Uuid,
    subject: Uuid,
    semester: Uuid,
}

async fn lock(conn: &mut PgConnection, id: Uuid) -> Result<Scope, AppError> {
    sqlx::query_as(
        "SELECT ta.classroom_id AS classroom, ta.subject_id AS subject, ta.semester_id AS semester
         FROM teaching_assignments ta JOIN semesters s ON s.id = ta.semester_id
         WHERE ta.id = $1 AND ta.deleted_at IS NULL FOR UPDATE OF ta FOR SHARE OF s",
    )
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| AppError::not_found("TEACHING_ASSIGNMENT_NOT_FOUND"))
}

async fn check_target(
    conn: &mut PgConnection,
    target: &Scope,
    current: &Scope,
    today: Date,
) -> Result<(), AppError> {
    let sql = format!(
        "SELECT s.academic_year_id, {UPCOMING} FROM semesters s
         JOIN academic_years ay ON ay.id = s.academic_year_id
         WHERE s.id = $2 AND s.deleted_at IS NULL AND ay.deleted_at IS NULL FOR SHARE OF s"
    );
    let (year, upcoming): (Uuid, bool) = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(today.to_sqlx())
        .bind(target.semester)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| AppError::bad_request("SEMESTER_NOT_FOUND"))?;
    let class_year: Uuid = sqlx::query_scalar(
        "SELECT c.academic_year_id FROM classrooms c
         JOIN grades g ON g.id = c.grade_id JOIN academic_years ay ON ay.id = c.academic_year_id
         WHERE c.id = $1 AND c.deleted_at IS NULL AND g.deleted_at IS NULL
           AND ay.deleted_at IS NULL FOR SHARE OF c",
    )
    .bind(target.classroom)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| AppError::bad_request("CLASSROOM_NOT_FOUND"))?;
    if class_year != year {
        return Err(AppError::bad_request("CLASSROOM_AND_SEMESTER_YEAR_DIFFER"));
    }
    sqlx::query("SELECT id FROM subjects WHERE id = $1 AND deleted_at IS NULL FOR SHARE")
        .bind(target.subject)
        .fetch_optional(conn)
        .await?
        .ok_or_else(|| AppError::bad_request("SUBJECT_NOT_FOUND"))?;
    if target.semester != current.semester && !upcoming {
        return Err(AppError::conflict("TEACHING_ASSIGNMENT_SCOPE_LOCKED"));
    }
    Ok(())
}

pub(super) async fn check_change(
    conn: &mut PgConnection,
    id: Uuid,
    today: Date,
    update: Option<&ValidatedUpdateTeachingAssignment>,
) -> Result<(), AppError> {
    let current = lock(conn, id).await?;
    if let Some(input) = update {
        let target = Scope {
            classroom: input.classroom_id.unwrap_or(current.classroom),
            subject: input.subject_id.unwrap_or(current.subject),
            semester: input.semester_id.unwrap_or(current.semester),
        };
        if target == current {
            return Ok(());
        }
        check_target(conn, &target, &current, today).await?;
    }
    let sql = format!(
        "SELECT {} FROM teaching_assignments ta JOIN semesters s ON s.id = ta.semester_id WHERE ta.id = $2",
        blocker()
    );
    let reason: Option<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(today.to_sqlx())
        .bind(id)
        .fetch_one(conn)
        .await?;
    if let Some(reason) = reason {
        return Err(if update.is_some() {
            AppError::conflict("TEACHING_ASSIGNMENT_SCOPE_LOCKED")
        } else {
            AppError::conflict("TEACHING_ASSIGNMENT_NOT_DELETABLE").with("dependent", &reason)
        });
    }
    Ok(())
}
