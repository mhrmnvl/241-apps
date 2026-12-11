pub(crate) mod commands;
pub(crate) mod queries;
pub(crate) mod steps;

use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub(crate) struct GraduationRow {
    pub id: Uuid,
    pub student_id: Uuid,
    pub academic_year_id: Uuid,
    pub graduation_date: Option<jiff_sqlx::Date>,
    pub certificate_no: Option<String>,
    pub note: Option<String>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
    pub student_user_id: Uuid,
    pub student_nis: String,
    pub student_nisn: String,
}

#[derive(Debug, Clone, FromRow)]
pub(crate) struct CandidateEnrollmentRow {
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub student_nis: String,
    pub student_user_id: Uuid,
}

#[derive(Debug, Clone, FromRow)]
pub(crate) struct LatestHoldRow {
    pub student_id: Uuid,
    pub academic_year_id: Uuid,
    pub reason: String,
    pub decided_at: jiff_sqlx::Timestamp,
}

#[derive(Debug, Clone, FromRow)]
pub(crate) struct HoldRow {
    pub id: Uuid,
    pub student_id: Uuid,
    pub academic_year_id: Uuid,
    pub reason: String,
    pub decided_at: jiff_sqlx::Timestamp,
    pub student_nis: String,
    pub student_user_id: Uuid,
}
