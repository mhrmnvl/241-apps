mod progress;
mod schedules;
mod teachers;

use super::domain::{SetupCopyResultDto, SetupPart, Years};
use crate::modules::{curricula, grades, schedules::lock_schedule_teacher_changes_tx};
use service_kit::error::AppError;
use service_kit::profiles::NameProfile;
use sqlx::{FromRow, PgConnection, PgPool, Postgres, Transaction};
use std::collections::HashMap;
use uuid::Uuid;

pub(super) use progress::status;
pub(super) type Teachers = HashMap<Uuid, NameProfile>;

#[derive(FromRow)]
pub(super) struct Semester {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub type_id: Uuid,
    homerooms: bool,
    assignments: bool,
    schedules: bool,
}

pub(super) async fn semesters(
    conn: &mut PgConnection,
    years: Years,
) -> Result<Vec<Semester>, AppError> {
    if years.source == years.target {
        return Err(AppError::bad_request("SAME_SOURCE_AND_TARGET_YEAR"));
    }
    let ids:Vec<Uuid>=sqlx::query_scalar("SELECT id FROM academic_years WHERE id IN ($1,$2) AND deleted_at IS NULL ORDER BY id FOR SHARE")
        .bind(years.source).bind(years.target).fetch_all(&mut *conn).await?;
    if !ids.contains(&years.source) {
        return Err(AppError::bad_request("SOURCE_YEAR_NOT_FOUND"));
    }
    if !ids.contains(&years.target) {
        return Err(AppError::bad_request("TARGET_YEAR_NOT_FOUND"));
    }
    Ok(sqlx::query_as("SELECT s.id,s.academic_year_id,s.type_id,
        EXISTS(SELECT 1 FROM classroom_supervisors h JOIN classrooms c ON c.id=h.classroom_id
               WHERE h.semester_id=s.id AND h.deleted_at IS NULL AND c.deleted_at IS NULL AND c.academic_year_id=s.academic_year_id) AS homerooms,
        EXISTS(SELECT 1 FROM teaching_assignments a JOIN classrooms c ON c.id=a.classroom_id
               WHERE a.semester_id=s.id AND a.deleted_at IS NULL AND c.deleted_at IS NULL AND c.academic_year_id=s.academic_year_id) AS assignments,
        EXISTS(SELECT 1 FROM teaching_assignments a JOIN classrooms c ON c.id=a.classroom_id
               JOIN schedules j ON j.teaching_assignment_id=a.id JOIN time_slots t ON t.id=j.time_slot_id
               WHERE a.semester_id=s.id AND a.deleted_at IS NULL AND c.deleted_at IS NULL AND c.academic_year_id=s.academic_year_id
               AND j.deleted_at IS NULL AND t.deleted_at IS NULL) AS schedules
        FROM semesters s JOIN semester_types k ON k.id=s.type_id
        WHERE s.academic_year_id IN ($1,$2) AND s.deleted_at IS NULL AND k.deleted_at IS NULL
        ORDER BY k.sequence,s.id FOR SHARE OF s,k")
        .bind(years.source).bind(years.target).fetch_all(conn).await?)
}

pub(super) fn source_semester(rows: &[Semester], source: Uuid, part: SetupPart) -> Option<Uuid> {
    rows.iter()
        .rev()
        .find(|s| {
            s.academic_year_id == source
                && match part {
                    SetupPart::HomeroomTeachers => s.homerooms,
                    SetupPart::TeachingAssignments => s.assignments,
                    SetupPart::Schedules => s.schedules,
                    SetupPart::Curricula => false,
                }
        })
        .map(|s| s.id)
}

pub(super) fn first(rows: &[Semester], target: Uuid) -> Option<Uuid> {
    rows.iter()
        .find(|s| s.academic_year_id == target)
        .map(|s| s.id)
}

pub(super) async fn teacher_ids(
    pool: &PgPool,
    years: Years,
    part: SetupPart,
) -> Result<Vec<Uuid>, AppError> {
    let mut conn = pool.acquire().await?;
    let rows = semesters(&mut conn, years).await?;
    let target = first(&rows, years.target)
        .ok_or_else(|| AppError::not_found("TARGET_SEMESTER_NOT_FOUND"))?;
    let Some(source) = source_semester(&rows, years.source, part) else {
        return Ok(Vec::new());
    };
    let sql = match part {
        SetupPart::HomeroomTeachers => {
            "SELECT DISTINCT employee_id FROM classroom_supervisors WHERE semester_id=$1 AND deleted_at IS NULL"
        }
        SetupPart::TeachingAssignments => {
            "SELECT DISTINCT employee_id FROM teaching_assignments WHERE semester_id=$1 AND deleted_at IS NULL"
        }
        SetupPart::Schedules => {
            "SELECT DISTINCT employee_id FROM teaching_assignments WHERE semester_id IN ($1,$2) AND deleted_at IS NULL"
        }
        SetupPart::Curricula => return Ok(Vec::new()),
    };
    let query = sqlx::query_scalar(sql).bind(source);
    let query = if part == SetupPart::Schedules {
        query.bind(target)
    } else {
        query
    };
    Ok(query.fetch_all(&mut *conn).await?)
}

pub(super) async fn copy(
    tx: &mut Transaction<'_, Postgres>,
    years: Years,
    part: SetupPart,
    people: &Teachers,
) -> Result<SetupCopyResultDto, AppError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(format!("academic-year-setup:{}", years.target))
        .execute(&mut **tx)
        .await?;
    if part == SetupPart::Schedules {
        lock_schedule_teacher_changes_tx(tx, true).await?;
    }
    let rows = semesters(tx, years).await?;
    if part == SetupPart::Curricula {
        let (created, skipped) =
            curricula::copy_curricula_tx(tx, years.source, years.target).await?;
        let (added, kept) = grades::copy_grade_curricula_tx(tx, years.source, years.target).await?;
        return Ok(SetupCopyResultDto {
            created: created + added,
            skipped: skipped + kept,
            refused: Vec::new(),
        });
    }
    let target = first(&rows, years.target)
        .ok_or_else(|| AppError::not_found("TARGET_SEMESTER_NOT_FOUND"))?;
    let Some(source) = source_semester(&rows, years.source, part) else {
        return Ok(SetupCopyResultDto::default());
    };
    if part == SetupPart::Schedules {
        schedules::copy(tx, source, target, people).await
    } else {
        teachers::copy(tx, source, target, part, people).await
    }
}
