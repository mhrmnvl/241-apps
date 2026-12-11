pub(super) mod commands;
pub(super) mod evidences;
pub(super) mod queries;

use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::ethics::EthicsSeverity;
use crate::modules::incidents::domain::{IncidentKind, IncidentStatus};

#[derive(Debug, Clone, FromRow)]
pub(in crate::modules::incidents) struct IncidentRecordRow {
    pub id: Uuid,
    pub kind: String,
    pub student_id: Uuid,
    pub student_user_id: Uuid,
    pub student_nis_snapshot: Option<String>,
    pub student_name_snapshot: String,
    pub classroom_id: Option<Uuid>,
    pub classroom_name_snapshot: Option<String>,
    pub semester_id: Option<Uuid>,
    pub ethics_rule_id: Option<Uuid>,
    pub ethics_rule_code: Option<String>,
    pub ethics_rule_article: Option<String>,
    pub ethics_rule_title: Option<String>,
    pub occurred_on: jiff_sqlx::Date,
    pub occurred_time: Option<String>,
    pub severity: String,
    pub points: i32,
    pub summary: String,
    pub chronology: Option<String>,
    pub location: Option<String>,
    pub action_taken: Option<String>,
    pub status: String,
    pub evidence_count: i64,
    pub reported_by_user_id: Uuid,
    pub recorded_by_user_id: Uuid,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

#[derive(Debug, Clone)]
pub(in crate::modules::incidents) struct IncidentRecord {
    pub id: Uuid,
    pub kind: IncidentKind,
    pub student_id: Uuid,
    pub student_user_id: Uuid,
    pub student_nis_snapshot: Option<String>,
    pub student_name_snapshot: String,
    pub classroom_id: Option<Uuid>,
    pub classroom_name_snapshot: Option<String>,
    pub semester_id: Option<Uuid>,
    pub ethics_rule_id: Option<Uuid>,
    pub ethics_rule_code: Option<String>,
    pub ethics_rule_article: Option<String>,
    pub ethics_rule_title: Option<String>,
    pub occurred_on: Date,
    pub occurred_time: Option<String>,
    pub severity: EthicsSeverity,
    pub points: i32,
    pub summary: String,
    pub chronology: Option<String>,
    pub location: Option<String>,
    pub action_taken: Option<String>,
    pub status: IncidentStatus,
    pub evidence_count: i64,
    pub reported_by_user_id: Uuid,
    pub recorded_by_user_id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl TryFrom<IncidentRecordRow> for IncidentRecord {
    type Error = AppError;

    fn try_from(row: IncidentRecordRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            kind: IncidentKind::from_db(&row.kind)?,
            student_id: row.student_id,
            student_user_id: row.student_user_id,
            student_nis_snapshot: row.student_nis_snapshot,
            student_name_snapshot: row.student_name_snapshot,
            classroom_id: row.classroom_id,
            classroom_name_snapshot: row.classroom_name_snapshot,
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
            chronology: row.chronology,
            location: row.location,
            action_taken: row.action_taken,
            status: IncidentStatus::from_db(&row.status)?,
            evidence_count: row.evidence_count,
            reported_by_user_id: row.reported_by_user_id,
            recorded_by_user_id: row.recorded_by_user_id,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}
