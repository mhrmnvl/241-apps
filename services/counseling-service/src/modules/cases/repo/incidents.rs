use std::collections::HashSet;

use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::cases::repo::CaseRecord;
use crate::modules::cases::repo::queries::find_by_id;
use crate::modules::ethics::EthicsSeverity;
use crate::modules::incidents::{IncidentKind, IncidentStatus};

#[derive(Debug, Clone, FromRow)]
pub(in crate::modules::cases) struct LinkedCaseIncidentRow {
    pub id: Uuid,
    pub kind: String,
    pub ethics_rule_id: Option<Uuid>,
    pub ethics_rule_code: Option<String>,
    pub ethics_rule_title: Option<String>,
    pub occurred_on: jiff_sqlx::Date,
    pub occurred_time: Option<String>,
    pub severity: String,
    pub points: i32,
    pub summary: String,
    pub status: String,
}

#[derive(Debug, Clone)]
pub(in crate::modules::cases) struct LinkedCaseIncidentRecord {
    pub id: Uuid,
    pub kind: IncidentKind,
    pub ethics_rule_id: Option<Uuid>,
    pub ethics_rule_code: Option<String>,
    pub ethics_rule_title: Option<String>,
    pub occurred_on: Date,
    pub occurred_time: Option<String>,
    pub severity: EthicsSeverity,
    pub points: i32,
    pub summary: String,
    pub status: IncidentStatus,
}

impl TryFrom<LinkedCaseIncidentRow> for LinkedCaseIncidentRecord {
    type Error = AppError;

    fn try_from(row: LinkedCaseIncidentRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            kind: IncidentKind::from_db(&row.kind)?,
            ethics_rule_id: row.ethics_rule_id,
            ethics_rule_code: row.ethics_rule_code,
            ethics_rule_title: row.ethics_rule_title,
            occurred_on: row.occurred_on.to_jiff(),
            occurred_time: row.occurred_time,
            severity: EthicsSeverity::from_db(&row.severity)?,
            points: row.points,
            summary: row.summary,
            status: IncidentStatus::from_db(&row.status)?,
        })
    }
}

#[derive(FromRow)]
struct IncidentOwnerRow {
    student_id: Uuid,
}

fn dedup_uuids(ids: &[Uuid]) -> Vec<Uuid> {
    let mut seen = HashSet::with_capacity(ids.len());
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        if seen.insert(id) {
            out.push(id);
        }
    }
    out
}

pub(super) async fn validate_and_sync_incidents_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    case_id: Uuid,
    case_student_id: Uuid,
    incident_ids: &[Uuid],
) -> Result<(), AppError> {
    sqlx::query("DELETE FROM counseling_case_incidents WHERE case_id = $1")
        .bind(case_id)
        .execute(&mut **tx)
        .await?;

    let unique = dedup_uuids(incident_ids);
    if unique.is_empty() {
        return Ok(());
    }

    let rows: Vec<IncidentOwnerRow> = sqlx::query_as(
        "SELECT student_id
         FROM student_incidents
         WHERE id = ANY($1) AND deleted_at IS NULL
         FOR SHARE",
    )
    .bind(&unique)
    .fetch_all(&mut **tx)
    .await?;

    if rows.len() != unique.len() {
        return Err(AppError::bad_request_code(
            "INVALID_REFERENCE",
            "Data insiden tidak ditemukan atau sudah dihapus",
        ));
    }
    if rows.iter().any(|row| row.student_id != case_student_id) {
        return Err(AppError::bad_request_code(
            "STUDENT_MISMATCH",
            "Insiden harus berasal dari santri yang sama dengan kasus konseling",
        ));
    }

    sqlx::query(
        "INSERT INTO counseling_case_incidents (case_id, incident_id)
         SELECT $1, id FROM UNNEST($2::uuid[]) AS id
         ON CONFLICT DO NOTHING",
    )
    .bind(case_id)
    .bind(&unique)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(in crate::modules::cases) async fn sync_incidents(
    pool: &PgPool,
    case_id: Uuid,
    incident_ids: &[Uuid],
) -> Result<CaseRecord, AppError> {
    let mut tx = pool.begin().await?;
    let student_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT student_id FROM counseling_cases WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(case_id)
    .fetch_optional(&mut *tx)
    .await?;
    let student_id =
        student_id.ok_or_else(|| AppError::not_found("Kasus konseling tidak ditemukan"))?;
    validate_and_sync_incidents_in_tx(&mut tx, case_id, student_id, incident_ids).await?;
    tx.commit().await?;
    find_by_id(pool, case_id).await
}
