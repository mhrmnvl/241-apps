pub(crate) mod commands;
pub(crate) mod queries;
pub(crate) mod steps;

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub(crate) struct GraduationRow {
    pub id: Uuid,
    pub student_id: Uuid,
    pub academic_year_id: Uuid,
    pub graduation_date: Option<NaiveDate>,
    pub certificate_no: Option<String>,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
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
    pub decided_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub(crate) struct HoldRow {
    pub id: Uuid,
    pub student_id: Uuid,
    pub academic_year_id: Uuid,
    pub reason: String,
    pub decided_at: DateTime<Utc>,
    pub student_nis: String,
    pub student_user_id: Uuid,
}
