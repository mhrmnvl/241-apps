use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::attachments::{AttachmentRecord, OwnerModule};

#[derive(Debug, Clone)]
pub(in crate::modules::incidents) struct IncidentEvidenceRecord {
    pub id: Uuid,
    pub incident_id: Uuid,
    pub attachment: AttachmentRecord,
    pub caption: Option<String>,
    pub sort_order: i32,
    pub created_at: Timestamp,
}

#[derive(FromRow)]
struct EvidenceJoinRow {
    id: Uuid,
    incident_id: Uuid,
    caption: Option<String>,
    sort_order: i32,
    created_at: jiff_sqlx::Timestamp,
    attachment_id: Uuid,
    owner_module: String,
    storage_key: String,
    original_name: String,
    mime_type: String,
    size_bytes: i64,
    sha256: String,
    uploaded_by_user_id: Uuid,
    attachment_created_at: jiff_sqlx::Timestamp,
}

impl TryFrom<EvidenceJoinRow> for IncidentEvidenceRecord {
    type Error = AppError;

    fn try_from(row: EvidenceJoinRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            incident_id: row.incident_id,
            attachment: AttachmentRecord {
                id: row.attachment_id,
                owner_module: OwnerModule::from_db(&row.owner_module)?,
                storage_key: row.storage_key,
                original_name: row.original_name,
                mime_type: row.mime_type,
                size_bytes: row.size_bytes,
                sha256: row.sha256,
                uploaded_by_user_id: row.uploaded_by_user_id,
                created_at: row.attachment_created_at.to_jiff(),
            },
            caption: row.caption,
            sort_order: row.sort_order,
            created_at: row.created_at.to_jiff(),
        })
    }
}

pub(in crate::modules::incidents) async fn list_for_incident(
    pool: &PgPool,
    incident_id: Uuid,
) -> Result<Vec<IncidentEvidenceRecord>, AppError> {
    let rows: Vec<EvidenceJoinRow> = sqlx::query_as(
        "SELECT ie.id, ie.incident_id, ie.caption, ie.sort_order, ie.created_at,
                ca.id AS attachment_id, ca.owner_module, ca.storage_key, ca.original_name,
                ca.mime_type, ca.size_bytes, TRIM(ca.sha256) AS sha256,
                ca.uploaded_by_user_id, ca.created_at AS attachment_created_at
         FROM incident_evidences ie
         JOIN counseling_attachments ca ON ca.id = ie.attachment_id
         WHERE ie.incident_id = $1 AND ca.deleted_at IS NULL
         ORDER BY ie.sort_order ASC, ie.created_at ASC, ie.id ASC",
    )
    .bind(incident_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(IncidentEvidenceRecord::try_from)
        .collect()
}

pub(in crate::modules::incidents) async fn insert_evidence_with_lock(
    pool: &PgPool,
    incident_id: Uuid,
    attachment: AttachmentRecord,
    caption: Option<&str>,
    sort_order: i32,
) -> Result<IncidentEvidenceRecord, AppError> {
    let mut tx = pool.begin().await?;
    let active_incident: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM student_incidents WHERE id = $1 AND deleted_at IS NULL FOR SHARE",
    )
    .bind(incident_id)
    .fetch_optional(&mut *tx)
    .await?;
    if active_incident.is_none() {
        return Err(AppError::not_found("INCIDENT_NOT_FOUND"));
    }

    crate::modules::attachments::lock_active_attachment_in_tx(&mut tx, attachment.id).await?;

    let (id, created_at): (Uuid, jiff_sqlx::Timestamp) = sqlx::query_as(
        "INSERT INTO incident_evidences (incident_id, attachment_id, caption, sort_order)
         VALUES ($1, $2, $3, $4)
         RETURNING id, created_at",
    )
    .bind(incident_id)
    .bind(attachment.id)
    .bind(caption)
    .bind(sort_order)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    let created_at = created_at.to_jiff();

    Ok(IncidentEvidenceRecord {
        id,
        incident_id,
        attachment,
        caption: caption.map(str::to_owned),
        sort_order,
        created_at,
    })
}

pub(in crate::modules::incidents) async fn delete_evidence_returning_attachment(
    pool: &PgPool,
    incident_id: Uuid,
    evidence_id: Uuid,
) -> Result<Uuid, AppError> {
    let attachment_id: Option<Uuid> = sqlx::query_scalar(
        "DELETE FROM incident_evidences ie
         USING student_incidents si
         WHERE ie.id = $1
           AND ie.incident_id = $2
           AND si.id = ie.incident_id
           AND si.deleted_at IS NULL
         RETURNING ie.attachment_id",
    )
    .bind(evidence_id)
    .bind(incident_id)
    .fetch_optional(pool)
    .await?;
    attachment_id.ok_or_else(|| AppError::not_found("INCIDENT_EVIDENCE_NOT_FOUND"))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Arc;
    use std::time::Duration;

    use async_trait::async_trait;
    use platform_core::audit_log::HttpAuditLogClient;
    use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
    use platform_core::service_client::ServiceClient;
    use platform_core::storage::{ObjectStoragePort, StoredObject, UploadPolicy};
    use platform_core::time::jakarta_tz;
    use tokio::sync::Mutex;

    use super::*;
    use crate::modules::attachments::{delete_if_unreferenced, store_attachment};
    use crate::platform::academic_lookup::HttpAcademicLookup;
    use crate::platform::employee_lookup::HttpEmployeeLookup;
    use crate::platform::profile_lookup::HttpProfileLookup;
    use crate::platform::student_lookup::HttpStudentLookup;
    use crate::state::CounselingState;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[derive(Default)]
    struct InMemoryStorage {
        objects: Mutex<HashMap<String, StoredObject>>,
    }

    impl InMemoryStorage {
        async fn contains(&self, key: &str) -> bool {
            self.objects.lock().await.contains_key(key)
        }
    }

    #[async_trait]
    impl ObjectStoragePort for InMemoryStorage {
        async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), AppError> {
            self.objects.lock().await.insert(
                key.to_owned(),
                StoredObject {
                    bytes,
                    content_type: content_type.to_owned(),
                },
            );
            Ok(())
        }

        async fn get(&self, key: &str) -> Result<StoredObject, AppError> {
            self.objects
                .lock()
                .await
                .get(key)
                .cloned()
                .ok_or_else(|| AppError::not_found("FILE_NOT_FOUND"))
        }

        async fn delete(&self, key: &str) -> Result<(), AppError> {
            self.objects.lock().await.remove(key);
            Ok(())
        }
    }

    fn test_state(
        pool: PgPool,
        storage: Arc<dyn ObjectStoragePort>,
    ) -> Result<CounselingState, Box<dyn std::error::Error>> {
        let http = ServiceClient::build_http_client()?;
        let client = ServiceClient::new(http.clone(), "prov".to_owned(), Duration::from_secs(2));
        Ok(CounselingState {
            pool,
            tz: jakarta_tz(),
            provisioning_token: "prov".to_owned(),
            identity: Arc::new(HttpIdentityClient::new(
                http.clone(),
                "http://127.0.0.1:1",
                "prov".to_owned(),
                IdentityCacheConfig::default(),
            )),
            audit_log: Arc::new(HttpAuditLogClient::new(
                http,
                "http://127.0.0.1:1",
                "prov".to_owned(),
                Duration::from_secs(2),
            )),
            storage,
            student_lookup: Arc::new(HttpStudentLookup::new(
                client.clone(),
                "http://127.0.0.1:1".to_owned(),
            )),
            academic_lookup: Arc::new(HttpAcademicLookup::new(
                client.clone(),
                "http://127.0.0.1:1".to_owned(),
            )),
            employee_lookup: Arc::new(HttpEmployeeLookup::new(
                client.clone(),
                "http://127.0.0.1:1".to_owned(),
            )),
            profile_lookup: Arc::new(HttpProfileLookup::new(
                client,
                "http://127.0.0.1:1".to_owned(),
                Duration::from_secs(60),
            )),
        })
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn deleting_evidence_referenced_by_letter_nulls_source_and_preserves_attachment_and_s3(
        pool: PgPool,
    ) -> TestResult {
        let storage = Arc::new(InMemoryStorage::default());
        let state = test_state(pool.clone(), storage.clone())?;
        let user_id = Uuid::new_v4();
        let png = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00];

        let incident_id: Uuid = sqlx::query_scalar(
            "INSERT INTO student_incidents
                (kind, student_id, student_user_id, student_name_snapshot, occurred_on, severity, summary, reported_by_user_id, recorded_by_user_id)
             VALUES ('VIOLATION', $1, $2, 'Ahmad', '2026-08-15', 'LIGHT', 'Test', $3, $3)
             RETURNING id",
        )
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(user_id)
        .fetch_one(&pool)
        .await?;

        let att_linked = store_attachment(
            &state,
            OwnerModule::Incident,
            "incidents",
            user_id,
            "linked.png",
            png.clone(),
            UploadPolicy::evidence(),
        )
        .await?;
        let ev_linked =
            insert_evidence_with_lock(&pool, incident_id, att_linked.clone(), Some("Foto 1"), 1)
                .await?;

        let letter_id: Uuid = sqlx::query_scalar(
            "INSERT INTO counseling_letters
                (letter_type, letter_year, letter_date, city, subject, subject_kind, body_text, created_by_user_id)
             VALUES ('WARNING_LETTER', 2026, '2026-08-15', 'Bandung', 'SP 1', 'STUDENT', 'Isi', $1)
             RETURNING id",
        )
        .bind(user_id)
        .fetch_one(&pool)
        .await?;

        let letter_att_id: Uuid = sqlx::query_scalar(
            "INSERT INTO counseling_letter_attachments
                (letter_id, attachment_id, source_incident_evidence_id, label)
             VALUES ($1, $2, $3, 'Lampiran')
             RETURNING id",
        )
        .bind(letter_id)
        .bind(att_linked.id)
        .bind(ev_linked.id)
        .fetch_one(&pool)
        .await?;

        let removed_att_id =
            delete_evidence_returning_attachment(&pool, incident_id, ev_linked.id).await?;
        assert_eq!(removed_att_id, att_linked.id);

        let source_ref: Option<Uuid> = sqlx::query_scalar(
            "SELECT source_incident_evidence_id FROM counseling_letter_attachments WHERE id = $1",
        )
        .bind(letter_att_id)
        .fetch_one(&pool)
        .await?;
        assert!(source_ref.is_none());

        assert!(!delete_if_unreferenced(&state, removed_att_id).await?);
        assert!(storage.contains(&att_linked.storage_key).await);

        let att_free = store_attachment(
            &state,
            OwnerModule::Incident,
            "incidents",
            user_id,
            "free.png",
            png,
            UploadPolicy::evidence(),
        )
        .await?;
        let ev_free =
            insert_evidence_with_lock(&pool, incident_id, att_free.clone(), None, 2).await?;
        let freed_att_id =
            delete_evidence_returning_attachment(&pool, incident_id, ev_free.id).await?;
        assert!(delete_if_unreferenced(&state, freed_att_id).await?);
        assert!(!storage.contains(&att_free.storage_key).await);
        Ok(())
    }
}
