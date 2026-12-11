use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::cases::{CaseCategory, CaseSource, CaseStatus};
use crate::modules::dashboard::dto::{StudentProfileCaseDto, StudentProfileIncidentDto};
use crate::modules::ethics::EthicsSeverity;
use crate::modules::incidents::{IncidentKind, IncidentStatus};

#[derive(FromRow)]
struct ProfileIncidentRow {
    id: Uuid,
    kind: String,
    semester_id: Option<Uuid>,
    ethics_rule_id: Option<Uuid>,
    ethics_rule_code: Option<String>,
    ethics_rule_article: Option<String>,
    ethics_rule_title: Option<String>,
    occurred_on: jiff_sqlx::Date,
    occurred_time: Option<String>,
    severity: String,
    points: i32,
    summary: String,
    location: Option<String>,
    action_taken: Option<String>,
    status: String,
    evidence_count: i64,
    created_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
pub(in crate::modules::dashboard) struct ProfileCaseRow {
    pub id: Uuid,
    pub case_number: String,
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
}

pub(in crate::modules::dashboard) async fn load_student_incidents(
    pool: &PgPool,
    student_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<Vec<StudentProfileIncidentDto>, AppError> {
    let rows: Vec<ProfileIncidentRow> = sqlx::query_as(
        "SELECT si.id, si.kind, si.semester_id, si.ethics_rule_id,
                er.code AS ethics_rule_code, er.article AS ethics_rule_article,
                er.title AS ethics_rule_title, si.occurred_on, si.occurred_time,
                si.severity, si.points, si.summary, si.location, si.action_taken, si.status,
                (SELECT COUNT(*) FROM incident_evidences ie
                 JOIN counseling_attachments ca ON ca.id = ie.attachment_id
                 WHERE ie.incident_id = si.id AND ca.deleted_at IS NULL) AS evidence_count,
                si.created_at
         FROM student_incidents si
         LEFT JOIN ethics_rules er ON er.id = si.ethics_rule_id
         WHERE si.deleted_at IS NULL
           AND si.student_id = $1
           AND ($2::uuid IS NULL OR si.semester_id = $2)
         ORDER BY si.occurred_on DESC, si.created_at DESC, si.id ASC",
    )
    .bind(student_id)
    .bind(semester_id)
    .fetch_all(pool)
    .await?;

    rows.into_iter()
        .map(|row| {
            Ok(StudentProfileIncidentDto {
                id: row.id,
                kind: IncidentKind::from_db(&row.kind)?,
                semester_id: row.semester_id,
                ethics_rule_id: row.ethics_rule_id,
                ethics_rule_code: row.ethics_rule_code,
                ethics_rule_article: row.ethics_rule_article,
                ethics_rule_title: row.ethics_rule_title,
                occurred_on: row.occurred_on.to_jiff(),
                occurred_time: row.occurred_time,
                severity: EthicsSeverity::from_db(&row.severity)?,
                points: row.points,
                summary: row.summary,
                location: row.location,
                action_taken: row.action_taken,
                status: IncidentStatus::from_db(&row.status)?,
                evidence_count: row.evidence_count,
                created_at: row.created_at.to_jiff(),
            })
        })
        .collect()
}

pub(in crate::modules::dashboard) async fn load_student_cases(
    pool: &PgPool,
    student_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<Vec<ProfileCaseRow>, AppError> {
    let rows: Vec<ProfileCaseRow> = sqlx::query_as(
        "SELECT cc.id, cc.case_number, cc.semester_id, cc.category, cc.source,
                cc.title, cc.summary, cc.status, cc.assigned_counselor_user_id,
                cc.opened_on, cc.closed_on,
                (SELECT COUNT(*) FROM counseling_sessions cs
                 WHERE cs.case_id = cc.id AND cs.deleted_at IS NULL) AS session_count,
                (SELECT COUNT(*) FROM counseling_case_incidents cci
                 JOIN student_incidents si ON si.id = cci.incident_id
                 WHERE cci.case_id = cc.id AND si.deleted_at IS NULL) AS incident_count,
                cc.created_at
         FROM counseling_cases cc
         WHERE cc.deleted_at IS NULL
           AND cc.student_id = $1
           AND ($2::uuid IS NULL OR cc.semester_id = $2)
         ORDER BY cc.opened_on DESC, cc.created_at DESC, cc.id ASC",
    )
    .bind(student_id)
    .bind(semester_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(in crate::modules::dashboard) fn map_profile_case(
    row: ProfileCaseRow,
    assigned_counselor_name: Option<String>,
) -> Result<StudentProfileCaseDto, AppError> {
    Ok(StudentProfileCaseDto {
        id: row.id,
        case_number: row.case_number,
        semester_id: row.semester_id,
        category: CaseCategory::from_db(&row.category)?,
        source: CaseSource::from_db(&row.source)?,
        title: row.title,
        summary: row.summary,
        status: CaseStatus::from_db(&row.status)?,
        assigned_counselor_user_id: row.assigned_counselor_user_id,
        assigned_counselor_name,
        opened_on: row.opened_on.to_jiff(),
        closed_on: row.closed_on.map(jiff_sqlx::Date::to_jiff),
        session_count: row.session_count,
        incident_count: row.incident_count,
        created_at: row.created_at.to_jiff(),
    })
}
