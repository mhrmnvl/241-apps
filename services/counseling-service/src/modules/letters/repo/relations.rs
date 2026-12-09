use std::collections::{HashMap, HashSet};

use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::attachments::{AttachmentRecord, OwnerModule};
use crate::modules::cases::CaseStatus;
use crate::modules::incidents::IncidentKind;
use crate::modules::letters::repo::{
    LetterRecord, LinkedLetterActivityRecord, LinkedLetterCaseRecord, LinkedLetterIncidentRecord,
};

#[derive(FromRow)]
struct AttachmentDbRow {
    id: Uuid,
    owner_module: String,
    storage_key: String,
    original_name: String,
    mime_type: String,
    size_bytes: i64,
    sha256: String,
    uploaded_by_user_id: Uuid,
    created_at: DateTime<Utc>,
}

impl TryFrom<AttachmentDbRow> for AttachmentRecord {
    type Error = AppError;

    fn try_from(row: AttachmentDbRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            owner_module: OwnerModule::from_db(&row.owner_module)?,
            storage_key: row.storage_key,
            original_name: row.original_name,
            mime_type: row.mime_type,
            size_bytes: row.size_bytes,
            sha256: row.sha256,
            uploaded_by_user_id: row.uploaded_by_user_id,
            created_at: row.created_at,
        })
    }
}

pub(in crate::modules::letters) async fn find_attachments_map_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, AttachmentRecord>, AppError> {
    let unique: Vec<Uuid> = ids
        .iter()
        .copied()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    if unique.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<AttachmentDbRow> = sqlx::query_as(
        "SELECT id, owner_module, storage_key, original_name, mime_type, size_bytes,
                TRIM(sha256) AS sha256, uploaded_by_user_id, created_at
         FROM counseling_attachments
         WHERE id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(&unique)
    .fetch_all(pool)
    .await?;
    let mut map = HashMap::with_capacity(rows.len());
    for row in rows {
        let record = AttachmentRecord::try_from(row)?;
        map.insert(record.id, record);
    }
    Ok(map)
}

#[derive(FromRow)]
struct LinkedIncidentRow {
    id: Uuid,
    kind: String,
    occurred_on: NaiveDate,
    summary: String,
}

#[derive(FromRow)]
struct LinkedCaseRow {
    id: Uuid,
    case_number: String,
    title: String,
    status: String,
}

async fn load_linked_incident(
    pool: &PgPool,
    incident_id: Option<Uuid>,
) -> Result<Option<LinkedLetterIncidentRecord>, AppError> {
    let Some(iid) = incident_id else {
        return Ok(None);
    };
    let row: Option<LinkedIncidentRow> = sqlx::query_as(
        "SELECT id, kind, occurred_on, summary FROM student_incidents WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(iid)
    .fetch_optional(pool)
    .await?;
    row.map(|r| {
        Ok(LinkedLetterIncidentRecord {
            id: r.id,
            kind: IncidentKind::from_db(&r.kind)?,
            occurred_on: r.occurred_on,
            summary: r.summary,
        })
    })
    .transpose()
}

async fn load_linked_case(
    pool: &PgPool,
    case_id: Option<Uuid>,
) -> Result<Option<LinkedLetterCaseRecord>, AppError> {
    let Some(cid) = case_id else {
        return Ok(None);
    };
    let row: Option<LinkedCaseRow> = sqlx::query_as(
        "SELECT id, case_number, title, status FROM counseling_cases WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(cid)
    .fetch_optional(pool)
    .await?;
    row.map(|r| {
        Ok(LinkedLetterCaseRecord {
            id: r.id,
            case_number: r.case_number,
            title: r.title,
            status: CaseStatus::from_db(&r.status)?,
        })
    })
    .transpose()
}

pub(in crate::modules::letters) async fn load_linked_summaries(
    pool: &PgPool,
    letter: &LetterRecord,
) -> Result<
    (
        Option<LinkedLetterIncidentRecord>,
        Option<LinkedLetterCaseRecord>,
        Option<LinkedLetterActivityRecord>,
    ),
    AppError,
> {
    let inc = load_linked_incident(pool, letter.incident_id).await?;
    let case = load_linked_case(pool, letter.case_id).await?;
    let activity = match letter.activity_id {
        Some(aid) => {
            sqlx::query_as(
                "SELECT id, title, start_date, end_date FROM student_activities WHERE id = $1 AND deleted_at IS NULL",
            )
            .bind(aid)
            .fetch_optional(pool)
            .await?
        }
        None => None,
    };
    Ok((inc, case, activity))
}
