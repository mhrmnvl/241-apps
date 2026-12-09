use chrono::NaiveDate;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::dashboard::dto::StudentWarningHistoryItemDto;
use crate::modules::letters::LetterStatus;

#[derive(FromRow)]
pub(in crate::modules::dashboard) struct StudentSnapshotRow {
    pub student_user_id: Option<Uuid>,
    pub student_nis: Option<String>,
    pub student_name: String,
    pub classroom_name: Option<String>,
}

#[derive(FromRow)]
struct PointsRow {
    semester_points: i64,
    cumulative_points: i64,
}

#[derive(FromRow)]
struct WarningHistoryRow {
    id: Uuid,
    letter_number: Option<String>,
    warning_level: Option<i16>,
    status: String,
    letter_date: NaiveDate,
    academic_year_label: Option<String>,
    subject: String,
}

pub(in crate::modules::dashboard) async fn find_student_snapshot(
    pool: &PgPool,
    student_id: Uuid,
) -> Result<Option<StudentSnapshotRow>, AppError> {
    let row: Option<StudentSnapshotRow> = sqlx::query_as(
        "SELECT student_user_id, student_nis, student_name, classroom_name
         FROM (
             SELECT student_user_id::uuid AS student_user_id,
                    student_nis_snapshot AS student_nis,
                    student_name_snapshot AS student_name,
                    classroom_name_snapshot AS classroom_name,
                    occurred_on AS sort_date, created_at
             FROM student_incidents
             WHERE deleted_at IS NULL AND student_id = $1
             UNION ALL
             SELECT student_user_id::uuid, student_nis_snapshot, student_name_snapshot,
                    classroom_name_snapshot, opened_on AS sort_date, created_at
             FROM counseling_cases
             WHERE deleted_at IS NULL AND student_id = $1
             UNION ALL
             SELECT student_user_id::uuid, student_nis_snapshot, student_name_snapshot,
                    classroom_name_snapshot, pass_date AS sort_date, created_at
             FROM student_gate_passes
             WHERE deleted_at IS NULL AND student_id = $1
             UNION ALL
             SELECT student_user_id, student_nis_snapshot, student_name_snapshot,
                    classroom_name_snapshot, letter_date AS sort_date, created_at
             FROM counseling_letters
             WHERE deleted_at IS NULL AND student_id = $1 AND student_name_snapshot IS NOT NULL
             UNION ALL
             SELECT s.student_user_id, s.student_nis_snapshot, s.name_snapshot,
                    s.class_or_role_snapshot, cl.letter_date AS sort_date, s.created_at
             FROM counseling_letter_subjects s
             JOIN counseling_letters cl ON cl.id = s.letter_id
             WHERE cl.deleted_at IS NULL AND s.student_id = $1
         ) snapshots
         ORDER BY sort_date DESC, created_at DESC
         LIMIT 1",
    )
    .bind(student_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub(in crate::modules::dashboard) async fn load_student_points(
    pool: &PgPool,
    student_id: Uuid,
    semester_target_id: Option<Uuid>,
) -> Result<(i64, i64), AppError> {
    let row: PointsRow = sqlx::query_as(
        "SELECT COALESCE(SUM(points) FILTER (WHERE $2::uuid IS NOT NULL AND semester_id = $2), 0)::BIGINT AS semester_points,
                COALESCE(SUM(points), 0)::BIGINT AS cumulative_points
         FROM student_incidents
         WHERE deleted_at IS NULL AND student_id = $1",
    )
    .bind(student_id)
    .bind(semester_target_id)
    .fetch_one(pool)
    .await?;
    Ok((row.semester_points, row.cumulative_points))
}

pub(in crate::modules::dashboard) async fn load_active_warning_level(
    pool: &PgPool,
    student_id: Uuid,
    active_ay_label: Option<&str>,
    active_year_semester_ids: &[Uuid],
) -> Result<Option<i16>, AppError> {
    let level: Option<i16> = sqlx::query_scalar(
        "SELECT MAX(cl.warning_level)::SMALLINT
         FROM counseling_letters cl
         WHERE cl.deleted_at IS NULL
           AND cl.letter_type = 'WARNING_LETTER'
           AND cl.status IN ('ISSUED', 'SIGNED_ARCHIVED')
           AND (cl.student_id = $1
                OR EXISTS (SELECT 1 FROM counseling_letter_subjects s
                           WHERE s.letter_id = cl.id AND s.student_id = $1))
           AND (($2::text IS NOT NULL AND TRIM(COALESCE(cl.academic_year_label, '')) = $2)
                OR cl.semester_id = ANY($3))",
    )
    .bind(student_id)
    .bind(active_ay_label)
    .bind(active_year_semester_ids)
    .fetch_one(pool)
    .await?;
    Ok(level)
}

pub(in crate::modules::dashboard) async fn load_warning_history(
    pool: &PgPool,
    student_id: Uuid,
) -> Result<Vec<StudentWarningHistoryItemDto>, AppError> {
    let rows: Vec<WarningHistoryRow> = sqlx::query_as(
        "SELECT cl.id, cl.letter_number, cl.warning_level, cl.status,
                cl.letter_date, cl.academic_year_label, cl.subject
         FROM counseling_letters cl
         WHERE cl.deleted_at IS NULL
           AND cl.letter_type = 'WARNING_LETTER'
           AND (cl.student_id = $1
                OR EXISTS (SELECT 1 FROM counseling_letter_subjects s
                           WHERE s.letter_id = cl.id AND s.student_id = $1))
         ORDER BY cl.letter_date DESC, cl.created_at DESC, cl.id ASC",
    )
    .bind(student_id)
    .fetch_all(pool)
    .await?;

    rows.into_iter()
        .map(|row| {
            Ok(StudentWarningHistoryItemDto {
                id: row.id,
                letter_number: row.letter_number,
                warning_level: row.warning_level,
                status: LetterStatus::from_db(&row.status)?,
                letter_date: row.letter_date,
                academic_year_label: row.academic_year_label,
                subject: row.subject,
            })
        })
        .collect()
}
