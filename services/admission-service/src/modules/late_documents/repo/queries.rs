use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::rows::{AppDbRow, DocDbRow, TypeDbRow, to_doc_info, to_pair};
use super::{LateDocumentFileInfo, LateDocumentPair, LateDocumentTypeRow};
use crate::modules::late_documents::domain::policy::TRACKED_STATUSES;
use crate::shared::enums::AdmissionStatus;

pub(in crate::modules::late_documents) async fn resolve_ppdb_year_id(
    pool: &PgPool,
) -> Result<Option<Uuid>, AppError> {
    let year_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT academic_year_id FROM admission_waves \
         WHERE deleted_at IS NULL \
         ORDER BY is_active DESC, start_date DESC, id ASC \
         LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;
    Ok(year_id)
}

async fn load_docs_map(
    pool: &PgPool,
    app_ids: &[Uuid],
    type_ids: &[Uuid],
) -> Result<HashMap<(Uuid, Uuid), LateDocumentFileInfo>, AppError> {
    let mut map = HashMap::new();
    if app_ids.is_empty() || type_ids.is_empty() {
        return Ok(map);
    }
    let docs: Vec<DocDbRow> = sqlx::query_as(
        "SELECT d.id, d.application_id, d.document_type_id, d.file_id, \
                f.original_name, f.mime_type, d.status, d.note \
         FROM admission_documents d \
         JOIN files f ON f.id = d.file_id \
         WHERE d.application_id = ANY($1) AND d.document_type_id = ANY($2)",
    )
    .bind(app_ids)
    .bind(type_ids)
    .fetch_all(pool)
    .await?;
    for doc in docs {
        let key = (doc.application_id, doc.document_type_id);
        map.insert(key, to_doc_info(doc)?);
    }
    Ok(map)
}

fn assemble_pairs(
    apps: &[AppDbRow],
    types: &[LateDocumentTypeRow],
    doc_map: &mut HashMap<(Uuid, Uuid), LateDocumentFileInfo>,
) -> Result<Vec<LateDocumentPair>, AppError> {
    let mut pairs = Vec::with_capacity(apps.len().saturating_mul(types.len()));
    for app in apps {
        let app_status = app
            .status
            .parse::<AdmissionStatus>()
            .map_err(|e| AppError::internal(e.to_string()))?;
        for doc_type in types {
            let doc = doc_map.remove(&(app.id, doc_type.id));
            pairs.push(to_pair(app, app_status, doc_type, doc));
        }
    }
    Ok(pairs)
}

pub(in crate::modules::late_documents) async fn find_tracked_pairs(
    pool: &PgPool,
    academic_year_id: Uuid,
) -> Result<Vec<LateDocumentPair>, AppError> {
    let raw_types: Vec<TypeDbRow> = sqlx::query_as(
        "SELECT id, code, name, late_due_months FROM admission_document_types \
         WHERE is_active = true AND requirement = 'LATER' \
         ORDER BY sort_order ASC, name ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    if raw_types.is_empty() {
        return Ok(Vec::new());
    }
    let types: Vec<LateDocumentTypeRow> = raw_types
        .into_iter()
        .map(|t| LateDocumentTypeRow {
            id: t.id,
            code: t.code,
            name: t.name,
            late_due_months: t.late_due_months,
        })
        .collect();
    let tracked: Vec<&str> = TRACKED_STATUSES.iter().map(|s| s.as_str()).collect();
    let apps: Vec<AppDbRow> = sqlx::query_as(
        "SELECT a.id, a.registration_number, a.full_name, a.status, a.target_grade_level, \
                w.id AS wave_id, w.name AS wave_name \
         FROM admission_applications a \
         JOIN admission_waves w ON w.id = a.wave_id \
         WHERE a.deleted_at IS NULL AND a.status = ANY($1) AND w.academic_year_id = $2 \
         ORDER BY a.registration_number ASC, a.id ASC",
    )
    .bind(&tracked)
    .bind(academic_year_id)
    .fetch_all(pool)
    .await?;
    let app_ids: Vec<Uuid> = apps.iter().map(|a| a.id).collect();
    let type_ids: Vec<Uuid> = types.iter().map(|t| t.id).collect();
    let mut doc_map = load_docs_map(pool, &app_ids, &type_ids).await?;
    assemble_pairs(&apps, &types, &mut doc_map)
}

pub(in crate::modules::late_documents) async fn find_pair(
    pool: &PgPool,
    application_id: Uuid,
    document_type_id: Uuid,
) -> Result<Option<LateDocumentPair>, AppError> {
    let raw_type: Option<TypeDbRow> = sqlx::query_as(
        "SELECT id, code, name, late_due_months FROM admission_document_types \
         WHERE id = $1 AND is_active = true AND requirement = 'LATER'",
    )
    .bind(document_type_id)
    .fetch_optional(pool)
    .await?;
    let Some(t) = raw_type else {
        return Ok(None);
    };
    let app: Option<AppDbRow> = sqlx::query_as(
        "SELECT a.id, a.registration_number, a.full_name, a.status, a.target_grade_level, \
                w.id AS wave_id, w.name AS wave_name \
         FROM admission_applications a \
         JOIN admission_waves w ON w.id = a.wave_id \
         WHERE a.id = $1 AND a.deleted_at IS NULL",
    )
    .bind(application_id)
    .fetch_optional(pool)
    .await?;
    let Some(app) = app else {
        return Ok(None);
    };
    let app_status = app
        .status
        .parse::<AdmissionStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    let doc_type = LateDocumentTypeRow {
        id: t.id,
        code: t.code,
        name: t.name,
        late_due_months: t.late_due_months,
    };
    let mut doc_map = load_docs_map(pool, &[application_id], &[document_type_id]).await?;
    Ok(Some(to_pair(
        &app,
        app_status,
        &doc_type,
        doc_map.remove(&(application_id, document_type_id)),
    )))
}
