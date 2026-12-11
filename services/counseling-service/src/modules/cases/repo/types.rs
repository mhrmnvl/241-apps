use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::cases::domain::{CaseCategory, CaseSource, CaseStatus, CreateCaseInput};

#[derive(Debug, Clone, FromRow)]
pub(in crate::modules::cases) struct CaseRecordRow {
    pub id: Uuid,
    pub case_number: String,
    pub student_id: Uuid,
    pub student_user_id: Uuid,
    pub student_nis_snapshot: Option<String>,
    pub student_name_snapshot: String,
    pub classroom_id: Option<Uuid>,
    pub classroom_name_snapshot: Option<String>,
    pub semester_id: Option<Uuid>,
    pub category: String,
    pub source: String,
    pub title: String,
    pub summary: Option<String>,
    pub status: String,
    pub assigned_counselor_user_id: Option<Uuid>,
    pub opened_on: jiff_sqlx::Date,
    pub closed_on: Option<jiff_sqlx::Date>,
    pub session_count: i64,
    pub incident_count: i64,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

#[derive(Debug, Clone)]
pub(in crate::modules::cases) struct CaseRecord {
    pub id: Uuid,
    pub case_number: String,
    pub student_id: Uuid,
    pub student_user_id: Uuid,
    pub student_nis_snapshot: Option<String>,
    pub student_name_snapshot: String,
    pub classroom_id: Option<Uuid>,
    pub classroom_name_snapshot: Option<String>,
    pub semester_id: Option<Uuid>,
    pub category: CaseCategory,
    pub source: CaseSource,
    pub title: String,
    pub summary: Option<String>,
    pub status: CaseStatus,
    pub assigned_counselor_user_id: Option<Uuid>,
    pub opened_on: Date,
    pub closed_on: Option<Date>,
    pub session_count: i64,
    pub incident_count: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl TryFrom<CaseRecordRow> for CaseRecord {
    type Error = AppError;

    fn try_from(row: CaseRecordRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            case_number: row.case_number,
            student_id: row.student_id,
            student_user_id: row.student_user_id,
            student_nis_snapshot: row.student_nis_snapshot,
            student_name_snapshot: row.student_name_snapshot,
            classroom_id: row.classroom_id,
            classroom_name_snapshot: row.classroom_name_snapshot,
            semester_id: row.semester_id,
            category: CaseCategory::from_db(&row.category)?,
            source: CaseSource::from_db(&row.source)?,
            title: row.title,
            summary: row.summary,
            status: CaseStatus::from_db(&row.status)?,
            assigned_counselor_user_id: row.assigned_counselor_user_id,
            opened_on: row.opened_on.to_jiff(),
            closed_on: row.closed_on.map(jiff_sqlx::Date::to_jiff),
            session_count: row.session_count,
            incident_count: row.incident_count,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}

pub(in crate::modules::cases) struct NewCase<'a> {
    pub student_id: Uuid,
    pub student_user_id: Uuid,
    pub student_nis_snapshot: Option<&'a str>,
    pub student_name_snapshot: &'a str,
    pub classroom_id: Option<Uuid>,
    pub classroom_name_snapshot: Option<&'a str>,
    pub semester_id: Option<Uuid>,
    pub category: CaseCategory,
    pub source: CaseSource,
    pub title: &'a str,
    pub summary: Option<&'a str>,
    pub status: CaseStatus,
    pub assigned_counselor_user_id: Option<Uuid>,
    pub opened_on: Date,
    pub closed_on: Option<Date>,
    pub created_by_user_id: Uuid,
}

impl<'a> NewCase<'a> {
    #[expect(
        clippy::too_many_arguments,
        reason = "Maps validated case input and resolved external snapshots for SQL insert"
    )]
    pub(in crate::modules::cases) fn from_input(
        input: &'a CreateCaseInput,
        student_user_id: Uuid,
        student_nis_snapshot: Option<&'a str>,
        student_name_snapshot: &'a str,
        classroom_id: Option<Uuid>,
        classroom_name_snapshot: Option<&'a str>,
        semester_id: Option<Uuid>,
        opened_on: Date,
        closed_on: Option<Date>,
        created_by_user_id: Uuid,
    ) -> Self {
        Self {
            student_id: input.student_id,
            student_user_id,
            student_nis_snapshot,
            student_name_snapshot,
            classroom_id,
            classroom_name_snapshot,
            semester_id,
            category: input.category,
            source: input.source,
            title: &input.title,
            summary: input.summary.as_deref(),
            status: input.status.unwrap_or_default(),
            assigned_counselor_user_id: input.assigned_counselor_user_id,
            opened_on,
            closed_on,
            created_by_user_id,
        }
    }
}
