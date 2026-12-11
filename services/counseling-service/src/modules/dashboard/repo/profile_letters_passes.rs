use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::dashboard::dto::{StudentProfileGatePassDto, StudentProfileLetterDto};
use crate::modules::gate_passes::{GatePassDirection, GatePassReasonCategory, GatePassStatus};
use crate::modules::letters::{LetterStatus, LetterSubjectKind, LetterType};

#[derive(FromRow)]
struct ProfileLetterRow {
    id: Uuid,
    letter_type: String,
    warning_level: Option<i16>,
    status: String,
    semester_id: Option<Uuid>,
    academic_year_label: Option<String>,
    letter_number: Option<String>,
    letter_date: jiff_sqlx::Date,
    subject: String,
    subject_kind: String,
    incident_id: Option<Uuid>,
    case_id: Option<Uuid>,
    activity_id: Option<Uuid>,
    has_signed_archive: bool,
    issued_at: Option<jiff_sqlx::Timestamp>,
    created_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
struct ProfileGatePassRow {
    id: Uuid,
    pass_number: String,
    semester_id: Option<Uuid>,
    pass_date: jiff_sqlx::Date,
    direction: String,
    reason_category: String,
    reason: String,
    departure_time: String,
    expected_return_time: Option<String>,
    actual_return_time: Option<String>,
    status: String,
    created_at: jiff_sqlx::Timestamp,
}

pub(in crate::modules::dashboard) async fn load_student_letters(
    pool: &PgPool,
    student_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<Vec<StudentProfileLetterDto>, AppError> {
    let rows: Vec<ProfileLetterRow> = sqlx::query_as(
        "SELECT cl.id, cl.letter_type, cl.warning_level, cl.status, cl.semester_id,
                cl.academic_year_label, cl.letter_number, cl.letter_date, cl.subject,
                cl.subject_kind, cl.incident_id, cl.case_id, cl.activity_id,
                (cl.signed_archive_attachment_id IS NOT NULL) AS has_signed_archive,
                cl.issued_at, cl.created_at
         FROM counseling_letters cl
         WHERE cl.deleted_at IS NULL
           AND (cl.student_id = $1
                OR EXISTS (SELECT 1 FROM counseling_letter_subjects s
                           WHERE s.letter_id = cl.id AND s.student_id = $1))
           AND ($2::uuid IS NULL OR cl.semester_id = $2)
         ORDER BY cl.letter_date DESC, cl.created_at DESC, cl.id ASC",
    )
    .bind(student_id)
    .bind(semester_id)
    .fetch_all(pool)
    .await?;

    rows.into_iter()
        .map(|row| {
            Ok(StudentProfileLetterDto {
                id: row.id,
                letter_type: LetterType::from_db(&row.letter_type)?,
                warning_level: row.warning_level,
                status: LetterStatus::from_db(&row.status)?,
                semester_id: row.semester_id,
                academic_year_label: row.academic_year_label,
                letter_number: row.letter_number,
                letter_date: row.letter_date.to_jiff(),
                subject: row.subject,
                subject_kind: LetterSubjectKind::from_db(&row.subject_kind)?,
                incident_id: row.incident_id,
                case_id: row.case_id,
                activity_id: row.activity_id,
                has_signed_archive: row.has_signed_archive,
                issued_at: row.issued_at.map(jiff_sqlx::Timestamp::to_jiff),
                created_at: row.created_at.to_jiff(),
            })
        })
        .collect()
}

pub(in crate::modules::dashboard) async fn load_student_gate_passes(
    pool: &PgPool,
    student_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<Vec<StudentProfileGatePassDto>, AppError> {
    let rows: Vec<ProfileGatePassRow> = sqlx::query_as(
        "SELECT gp.id, gp.pass_number, gp.semester_id, gp.pass_date, gp.direction,
                gp.reason_category, gp.reason, gp.departure_time,
                gp.expected_return_time, gp.actual_return_time, gp.status, gp.created_at
         FROM student_gate_passes gp
         WHERE gp.deleted_at IS NULL
           AND gp.student_id = $1
           AND ($2::uuid IS NULL OR gp.semester_id = $2)
         ORDER BY gp.pass_date DESC, gp.departure_time DESC, gp.id ASC",
    )
    .bind(student_id)
    .bind(semester_id)
    .fetch_all(pool)
    .await?;

    rows.into_iter()
        .map(|row| {
            Ok(StudentProfileGatePassDto {
                id: row.id,
                pass_number: row.pass_number,
                semester_id: row.semester_id,
                pass_date: row.pass_date.to_jiff(),
                direction: GatePassDirection::from_db(&row.direction)?,
                reason_category: GatePassReasonCategory::from_db(&row.reason_category)?,
                reason: row.reason,
                departure_time: row.departure_time,
                expected_return_time: row.expected_return_time,
                actual_return_time: row.actual_return_time,
                status: GatePassStatus::from_db(&row.status)?,
                created_at: row.created_at.to_jiff(),
            })
        })
        .collect()
}
