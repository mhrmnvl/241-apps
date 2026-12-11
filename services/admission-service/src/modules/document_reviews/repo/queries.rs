use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::ReviewQueueRecord;
use crate::modules::document_reviews::domain::dto::{DocumentReviewCountsDto, DocumentReviewTab};
use crate::shared::enums::{AdmissionDocumentStatus, AdmissionStatus};
use crate::shared::response::search_like_pattern;

const REQ_MISSING_SQL: &str = "EXISTS (\
    SELECT 1 FROM admission_document_types dt \
    WHERE dt.is_active = true AND dt.requirement = 'REQUIRED' \
      AND NOT EXISTS (\
          SELECT 1 FROM admission_documents d \
          WHERE d.application_id = a.id AND d.document_type_id = dt.id AND d.status = 'APPROVED'\
      )\
)";

const TAB_WAITING_SQL: &str = "a.status = 'SUBMITTED' AND EXISTS (\
    SELECT 1 FROM admission_document_types dt \
    WHERE dt.is_active = true AND dt.requirement = 'REQUIRED' \
      AND NOT EXISTS (\
          SELECT 1 FROM admission_documents d \
          WHERE d.application_id = a.id AND d.document_type_id = dt.id AND d.status = 'APPROVED'\
      )\
)";

const TAB_DONE_SQL: &str = "((a.status = 'SUBMITTED' AND NOT EXISTS (\
    SELECT 1 FROM admission_document_types dt \
    WHERE dt.is_active = true AND dt.requirement = 'REQUIRED' \
      AND NOT EXISTS (\
          SELECT 1 FROM admission_documents d \
          WHERE d.application_id = a.id AND d.document_type_id = dt.id AND d.status = 'APPROVED'\
      )\
)) OR a.status IN ('VERIFIED','ACCEPTED','ENROLLING','REJECTED','ENROLLED'))";

#[derive(Debug, FromRow)]
struct QueueAppDbRow {
    application_id: Uuid,
    registration_number: String,
    applicant_name: String,
    wave_name: String,
    status: String,
    revision_note: Option<String>,
    submitted_at: Option<jiff_sqlx::Timestamp>,
}

async fn load_docs_by_app(
    pool: &PgPool,
    app_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<(Uuid, AdmissionDocumentStatus)>>, AppError> {
    let mut map: HashMap<Uuid, Vec<(Uuid, AdmissionDocumentStatus)>> = HashMap::new();
    if app_ids.is_empty() {
        return Ok(map);
    }
    let rows: Vec<(Uuid, Uuid, String)> = sqlx::query_as(
        "SELECT application_id, document_type_id, status \
         FROM admission_documents WHERE application_id = ANY($1)",
    )
    .bind(app_ids)
    .fetch_all(pool)
    .await?;
    for (app_id, doc_type_id, status_raw) in rows {
        let status = status_raw
            .parse::<AdmissionDocumentStatus>()
            .map_err(|e| AppError::internal(e.to_string()))?;
        map.entry(app_id).or_default().push((doc_type_id, status));
    }
    Ok(map)
}

async fn count_tabs(
    pool: &PgPool,
    wave_id: Option<Uuid>,
    pattern: Option<&str>,
) -> Result<DocumentReviewCountsDto, AppError> {
    let sql = format!(
        "SELECT \
            COUNT(*) FILTER (WHERE a.status = 'SUBMITTED' AND {REQ_MISSING_SQL})::bigint, \
            COUNT(*) FILTER (WHERE a.status = 'REVISION_NEEDED')::bigint, \
            COUNT(*) FILTER (WHERE {TAB_DONE_SQL})::bigint \
         FROM admission_applications a \
         WHERE a.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR a.wave_id = $1) \
           AND ($2::text IS NULL OR a.full_name ILIKE $2 ESCAPE '\\' OR a.registration_number ILIKE $2 ESCAPE '\\')"
    );
    let (waiting, revision, done): (i64, i64, i64) = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(wave_id)
        .bind(pattern)
        .fetch_one(pool)
        .await?;
    Ok(DocumentReviewCountsDto {
        waiting,
        revision,
        done,
    })
}

fn tab_filter(tab: DocumentReviewTab, counts: DocumentReviewCountsDto) -> (&'static str, i64) {
    match tab {
        DocumentReviewTab::Waiting => (TAB_WAITING_SQL, counts.waiting),
        DocumentReviewTab::Revision => ("a.status = 'REVISION_NEEDED'", counts.revision),
        DocumentReviewTab::Done => (TAB_DONE_SQL, counts.done),
    }
}

fn map_queue_records(
    rows: Vec<QueueAppDbRow>,
    docs_map: &mut HashMap<Uuid, Vec<(Uuid, AdmissionDocumentStatus)>>,
) -> Result<Vec<ReviewQueueRecord>, AppError> {
    rows.into_iter()
        .map(|r| {
            let status = r
                .status
                .parse::<AdmissionStatus>()
                .map_err(|e| AppError::internal(e.to_string()))?;
            let documents = docs_map.remove(&r.application_id).unwrap_or_default();
            Ok(ReviewQueueRecord {
                application_id: r.application_id,
                registration_number: r.registration_number,
                applicant_name: r.applicant_name,
                wave_name: r.wave_name,
                status,
                revision_note: r.revision_note,
                submitted_at: r.submitted_at.map(jiff_sqlx::Timestamp::to_jiff),
                documents,
            })
        })
        .collect()
}

pub(in crate::modules::document_reviews) async fn find_queue(
    pool: &PgPool,
    tab: DocumentReviewTab,
    search: Option<&str>,
    wave_id: Option<Uuid>,
    limit: i64,
    offset: i64,
) -> Result<
    (
        Vec<ReviewQueueRecord>,
        i64,
        DocumentReviewCountsDto,
        Vec<Uuid>,
    ),
    AppError,
> {
    let required_type_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM admission_document_types \
         WHERE is_active = true AND requirement = 'REQUIRED' \
         ORDER BY sort_order ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    let pattern = search_like_pattern(search);
    let counts = count_tabs(pool, wave_id, pattern.as_deref()).await?;
    let (tab_sql, total) = tab_filter(tab, counts);
    let sql = format!(
        "SELECT a.id AS application_id, a.registration_number, a.full_name AS applicant_name, \
                w.name AS wave_name, a.status, a.revision_note, a.submitted_at \
         FROM admission_applications a \
         JOIN admission_waves w ON w.id = a.wave_id \
         WHERE a.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR a.wave_id = $1) \
           AND ($2::text IS NULL OR a.full_name ILIKE $2 ESCAPE '\\' OR a.registration_number ILIKE $2 ESCAPE '\\') \
           AND {tab_sql} \
         ORDER BY a.registration_number ASC, a.id ASC \
         LIMIT $3 OFFSET $4"
    );
    let rows: Vec<QueueAppDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(wave_id)
        .bind(pattern.as_deref())
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    let app_ids: Vec<Uuid> = rows.iter().map(|r| r.application_id).collect();
    let mut docs_map = load_docs_by_app(pool, &app_ids).await?;
    let records = map_queue_records(rows, &mut docs_map)?;
    Ok((records, total, counts, required_type_ids))
}
