use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{NisCandidateRow, ProcessState};
use crate::shared::enums::AdmissionStatus;

const CANDIDATE_SELECT_SQL: &str = "SELECT a.id AS application_id, a.full_name, a.registration_number, a.status, \
        a.target_grade_level AS grade_level, a.nis AS current_nis, \
        a.enrolled_student_id AS student_id \
 FROM admission_applications a \
 JOIN admission_waves w ON w.id = a.wave_id \
 WHERE a.deleted_at IS NULL \
   AND a.status IN ('ACCEPTED', 'ENROLLING', 'ENROLLED') \
   AND w.academic_year_id = $1 \
 ORDER BY a.id ASC";

const NIS_LOCKED_SQL: &str =
    "SELECT EXISTS(SELECT 1 FROM admission_nis_locks WHERE academic_year_id = $1)";

#[derive(Debug, FromRow)]
struct ProcessStateDbRow {
    status: String,
    nis: Option<String>,
    nisn: Option<String>,
    target_grade_id: Option<Uuid>,
}

#[derive(Debug, FromRow)]
struct CandidateDbRow {
    application_id: Uuid,
    full_name: String,
    registration_number: String,
    status: String,
    grade_level: Option<i32>,
    current_nis: Option<String>,
    student_id: Option<Uuid>,
}

fn map_candidate_rows(rows: Vec<CandidateDbRow>) -> Result<Vec<NisCandidateRow>, AppError> {
    rows.into_iter()
        .map(|r| {
            let status = r
                .status
                .parse::<AdmissionStatus>()
                .map_err(|e| AppError::internal(e.to_string()))?;
            Ok(NisCandidateRow {
                application_id: r.application_id,
                full_name: r.full_name,
                registration_number: r.registration_number,
                status,
                grade_level: r.grade_level,
                current_nis: r.current_nis,
                student_id: r.student_id,
            })
        })
        .collect()
}

pub(in crate::modules::enrollments) async fn find_nis_candidates(
    pool: &PgPool,
    academic_year_id: Uuid,
) -> Result<Vec<NisCandidateRow>, AppError> {
    let rows: Vec<CandidateDbRow> = sqlx::query_as(CANDIDATE_SELECT_SQL)
        .bind(academic_year_id)
        .fetch_all(pool)
        .await?;
    map_candidate_rows(rows)
}

pub(super) async fn find_nis_candidates_locked(
    tx: &mut Transaction<'_, Postgres>,
    academic_year_id: Uuid,
) -> Result<Vec<NisCandidateRow>, AppError> {
    let sql = format!("{CANDIDATE_SELECT_SQL} FOR UPDATE OF a");
    let rows: Vec<CandidateDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(academic_year_id)
        .fetch_all(&mut **tx)
        .await?;
    map_candidate_rows(rows)
}

pub(in crate::modules::enrollments) async fn is_nis_locked(
    pool: &PgPool,
    academic_year_id: Uuid,
) -> Result<bool, AppError> {
    let locked: bool = sqlx::query_scalar(NIS_LOCKED_SQL)
        .bind(academic_year_id)
        .fetch_one(pool)
        .await?;
    Ok(locked)
}

pub(super) async fn is_nis_locked_tx(
    tx: &mut Transaction<'_, Postgres>,
    academic_year_id: Uuid,
) -> Result<bool, AppError> {
    let locked: bool = sqlx::query_scalar(NIS_LOCKED_SQL)
        .bind(academic_year_id)
        .fetch_one(&mut **tx)
        .await?;
    Ok(locked)
}

pub(in crate::modules::enrollments) async fn find_placement_status(
    pool: &PgPool,
    application_id: Uuid,
) -> Result<Option<AdmissionStatus>, AppError> {
    let row: Option<String> = sqlx::query_scalar(
        "SELECT status FROM admission_applications WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(application_id)
    .fetch_optional(pool)
    .await?;
    row.map(|s| {
        s.parse::<AdmissionStatus>()
            .map_err(|e| AppError::internal(e.to_string()))
    })
    .transpose()
}

pub(in crate::modules::enrollments) async fn find_process_state(
    pool: &PgPool,
    application_id: Uuid,
) -> Result<Option<ProcessState>, AppError> {
    let row: Option<ProcessStateDbRow> = sqlx::query_as(
        "SELECT status, nis, nisn, target_grade_id \
         FROM admission_applications \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(application_id)
    .fetch_optional(pool)
    .await?;
    row.map(|r| {
        let status = r
            .status
            .parse::<AdmissionStatus>()
            .map_err(|e| AppError::internal(e.to_string()))?;
        Ok(ProcessState {
            status,
            nis: r.nis,
            nisn: r.nisn,
            target_grade_id: r.target_grade_id,
        })
    })
    .transpose()
}
