use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::DecisionQueueRecord;
use crate::modules::decisions::domain::{DecisionCountsDto, DecisionTab};
use crate::shared::enums::{AdmissionDocumentStatus, AdmissionPaymentStatus, AdmissionStatus};
use crate::shared::response::search_like_pattern;

#[derive(Debug, FromRow)]
struct DecisionDbRow {
    application_id: Uuid,
    registration_number: String,
    applicant_name: String,
    wave_name: String,
    status: String,
    submitted_at: Option<jiff_sqlx::Timestamp>,
    verified_at: Option<jiff_sqlx::Timestamp>,
    decided_at: Option<jiff_sqlx::Timestamp>,
    decision_note: Option<String>,
    payment_status: Option<String>,
}

async fn count_tabs(
    pool: &PgPool,
    wave_id: Option<Uuid>,
    pattern: Option<&str>,
) -> Result<DecisionCountsDto, AppError> {
    let (waiting, accepted, rejected): (i64, i64, i64) = sqlx::query_as(
        "SELECT \
            COUNT(*) FILTER (WHERE a.status = 'VERIFIED')::bigint, \
            COUNT(*) FILTER (WHERE a.status IN ('ACCEPTED', 'ENROLLING', 'ENROLLED'))::bigint, \
            COUNT(*) FILTER (WHERE a.status = 'REJECTED')::bigint \
         FROM admission_applications a \
         WHERE a.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR a.wave_id = $1) \
           AND ($2::text IS NULL OR a.full_name ILIKE $2 ESCAPE '\\' OR a.registration_number ILIKE $2 ESCAPE '\\')",
    )
    .bind(wave_id)
    .bind(pattern)
    .fetch_one(pool)
    .await?;
    Ok(DecisionCountsDto {
        waiting,
        accepted,
        rejected,
    })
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

fn tab_query_parts(
    tab: DecisionTab,
    counts: DecisionCountsDto,
) -> (&'static str, &'static str, i64) {
    match tab {
        DecisionTab::Waiting => (
            "a.status = 'VERIFIED'",
            "a.verified_at ASC, a.id ASC",
            counts.waiting,
        ),
        DecisionTab::Accepted => (
            "a.status IN ('ACCEPTED', 'ENROLLING', 'ENROLLED')",
            "a.decided_at DESC NULLS LAST, a.id ASC",
            counts.accepted,
        ),
        DecisionTab::Rejected => (
            "a.status = 'REJECTED'",
            "a.decided_at DESC NULLS LAST, a.id ASC",
            counts.rejected,
        ),
    }
}

fn map_decision_row(
    r: DecisionDbRow,
    documents: Vec<(Uuid, AdmissionDocumentStatus)>,
) -> Result<DecisionQueueRecord, AppError> {
    let status = r
        .status
        .parse::<AdmissionStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    let payment_status = r
        .payment_status
        .map(|s| {
            s.parse::<AdmissionPaymentStatus>()
                .map_err(|e| AppError::internal(e.to_string()))
        })
        .transpose()?;
    Ok(DecisionQueueRecord {
        application_id: r.application_id,
        registration_number: r.registration_number,
        applicant_name: r.applicant_name,
        wave_name: r.wave_name,
        status,
        submitted_at: r.submitted_at.map(jiff_sqlx::Timestamp::to_jiff),
        verified_at: r.verified_at.map(jiff_sqlx::Timestamp::to_jiff),
        decided_at: r.decided_at.map(jiff_sqlx::Timestamp::to_jiff),
        decision_note: r.decision_note,
        payment_status,
        documents,
    })
}

pub(in crate::modules::decisions) async fn find_queue(
    pool: &PgPool,
    tab: DecisionTab,
    search: Option<&str>,
    wave_id: Option<Uuid>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<DecisionQueueRecord>, i64, DecisionCountsDto, Vec<Uuid>), AppError> {
    let required_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM admission_document_types \
         WHERE is_active = true AND requirement = 'REQUIRED' \
         ORDER BY sort_order ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    let pattern = search_like_pattern(search);
    let counts = count_tabs(pool, wave_id, pattern.as_deref()).await?;
    let (status_sql, order_sql, total) = tab_query_parts(tab, counts);
    let sql = format!(
        "SELECT a.id AS application_id, a.registration_number, a.full_name AS applicant_name, \
                w.name AS wave_name, a.status, a.submitted_at, a.verified_at, a.decided_at, \
                a.decision_note, p.status AS payment_status \
         FROM admission_applications a \
         JOIN admission_waves w ON w.id = a.wave_id \
         LEFT JOIN admission_payments p ON p.application_id = a.id \
         WHERE a.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR a.wave_id = $1) \
           AND ($2::text IS NULL OR a.full_name ILIKE $2 ESCAPE '\\' OR a.registration_number ILIKE $2 ESCAPE '\\') \
           AND {status_sql} \
         ORDER BY {order_sql} \
         LIMIT $3 OFFSET $4"
    );
    let rows: Vec<DecisionDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(wave_id)
        .bind(pattern.as_deref())
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    let app_ids: Vec<Uuid> = rows.iter().map(|r| r.application_id).collect();
    let mut docs_map = load_docs_by_app(pool, &app_ids).await?;
    let records = rows
        .into_iter()
        .map(|r| {
            let docs = docs_map.remove(&r.application_id).unwrap_or_default();
            map_decision_row(r, docs)
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    Ok((records, total, counts, required_ids))
}
