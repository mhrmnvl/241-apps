use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::activities::domain::ActivityDocType;
use crate::modules::attachments::{AttachmentRecord, OwnerModule};

#[derive(Debug, Clone)]
pub(in crate::modules::activities) struct ActivityDocumentRecord {
    pub id: Uuid,
    pub activity_id: Uuid,
    pub doc_type: ActivityDocType,
    pub title: String,
    pub notes: Option<String>,
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub attachment: AttachmentRecord,
}

#[derive(FromRow)]
struct ActivityDocJoinRow {
    id: Uuid,
    activity_id: Uuid,
    doc_type: String,
    title: String,
    notes: Option<String>,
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

impl TryFrom<ActivityDocJoinRow> for ActivityDocumentRecord {
    type Error = AppError;

    fn try_from(row: ActivityDocJoinRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            activity_id: row.activity_id,
            doc_type: ActivityDocType::from_db(&row.doc_type)?,
            title: row.title,
            notes: row.notes,
            sort_order: row.sort_order,
            created_at: row.created_at.to_jiff(),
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
        })
    }
}

pub(in crate::modules::activities) struct NewActivityDocument<'a> {
    pub activity_id: Uuid,
    pub attachment: AttachmentRecord,
    pub doc_type: ActivityDocType,
    pub title: &'a str,
    pub notes: Option<&'a str>,
    pub sort_order: i32,
}

pub(in crate::modules::activities) async fn list_for_activity(
    pool: &PgPool,
    activity_id: Uuid,
) -> Result<Vec<ActivityDocumentRecord>, AppError> {
    let rows: Vec<ActivityDocJoinRow> = sqlx::query_as(
        "SELECT ad.id, ad.activity_id, ad.doc_type, ad.title, ad.notes, ad.sort_order, ad.created_at,
                ca.id AS attachment_id, ca.owner_module, ca.storage_key, ca.original_name,
                ca.mime_type, ca.size_bytes, TRIM(ca.sha256) AS sha256,
                ca.uploaded_by_user_id, ca.created_at AS attachment_created_at
         FROM activity_documents ad
         JOIN counseling_attachments ca ON ca.id = ad.attachment_id
         WHERE ad.activity_id = $1 AND ca.deleted_at IS NULL
         ORDER BY ad.sort_order ASC, ad.created_at ASC, ad.id ASC",
    )
    .bind(activity_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(ActivityDocumentRecord::try_from)
        .collect()
}

pub(in crate::modules::activities) async fn insert_document_with_lock(
    pool: &PgPool,
    input: NewActivityDocument<'_>,
) -> Result<ActivityDocumentRecord, AppError> {
    let mut tx = pool.begin().await?;
    let active_activity: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM student_activities WHERE id = $1 AND deleted_at IS NULL FOR SHARE",
    )
    .bind(input.activity_id)
    .fetch_optional(&mut *tx)
    .await?;
    if active_activity.is_none() {
        return Err(AppError::not_found("ACTIVITY_NOT_FOUND"));
    }

    crate::modules::attachments::lock_active_attachment_in_tx(&mut tx, input.attachment.id).await?;

    let (id, created_at): (Uuid, jiff_sqlx::Timestamp) = sqlx::query_as(
        "INSERT INTO activity_documents
            (activity_id, attachment_id, doc_type, title, notes, sort_order)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id, created_at",
    )
    .bind(input.activity_id)
    .bind(input.attachment.id)
    .bind(input.doc_type.as_db())
    .bind(input.title)
    .bind(input.notes)
    .bind(input.sort_order)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    let created_at = created_at.to_jiff();

    Ok(ActivityDocumentRecord {
        id,
        activity_id: input.activity_id,
        doc_type: input.doc_type,
        title: input.title.to_owned(),
        notes: input.notes.map(str::to_owned),
        sort_order: input.sort_order,
        created_at,
        attachment: input.attachment,
    })
}

pub(in crate::modules::activities) async fn delete_document_returning_attachment(
    pool: &PgPool,
    activity_id: Uuid,
    doc_id: Uuid,
) -> Result<Uuid, AppError> {
    let attachment_id: Option<Uuid> = sqlx::query_scalar(
        "DELETE FROM activity_documents ad
         USING student_activities sa
         WHERE ad.id = $1
           AND ad.activity_id = $2
           AND sa.id = ad.activity_id
           AND sa.deleted_at IS NULL
         RETURNING ad.attachment_id",
    )
    .bind(doc_id)
    .bind(activity_id)
    .fetch_optional(pool)
    .await?;
    attachment_id.ok_or_else(|| AppError::not_found("ACTIVITY_DOCUMENT_NOT_FOUND"))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Arc;
    use std::time::Duration;

    use async_trait::async_trait;
    use axum::http::StatusCode;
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

    async fn seed_activity_and_pdf(
        pool: &PgPool,
        state: &CounselingState,
        user_id: Uuid,
    ) -> Result<(Uuid, AttachmentRecord), Box<dyn std::error::Error>> {
        let act_id: Uuid = sqlx::query_scalar(
            "INSERT INTO student_activities (title, category, start_date, end_date, created_by_user_id)
             VALUES ('LDKS 2026', 'LDKS', '2026-09-10', '2026-09-12', $1)
             RETURNING id",
        )
        .bind(user_id)
        .fetch_one(pool)
        .await?;
        let att = store_attachment(
            state,
            OwnerModule::Activity,
            "activities",
            user_id,
            "proposal.pdf",
            b"%PDF-1.7\n1 0 obj".to_vec(),
            UploadPolicy::evidence(),
        )
        .await?;
        Ok((act_id, att))
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn insert_document_locks_active_activity_and_attachment_and_delete_cleans_up(
        pool: PgPool,
    ) -> TestResult {
        let storage = Arc::new(InMemoryStorage::default());
        let state = test_state(pool.clone(), storage.clone())?;
        let (act_id, att) = seed_activity_and_pdf(&pool, &state, Uuid::new_v4()).await?;

        let doc = insert_document_with_lock(
            &pool,
            NewActivityDocument {
                activity_id: act_id,
                attachment: att.clone(),
                doc_type: ActivityDocType::Proposal,
                title: "Proposal LDKS",
                notes: Some("Final v1"),
                sort_order: 1,
            },
        )
        .await?;
        assert_eq!(doc.title, "Proposal LDKS");
        assert!(!delete_if_unreferenced(&state, att.id).await?);

        let missing_att = AttachmentRecord {
            id: Uuid::new_v4(),
            ..att.clone()
        };
        let err = insert_document_with_lock(
            &pool,
            NewActivityDocument {
                activity_id: act_id,
                attachment: missing_att,
                doc_type: ActivityDocType::Other,
                title: "Missing",
                notes: None,
                sort_order: 2,
            },
        )
        .await
        .err()
        .ok_or("expected 404")?;
        assert_eq!(err.status_code(), StatusCode::NOT_FOUND);
        assert_eq!(list_for_activity(&pool, act_id).await?.len(), 1);

        let removed_att_id = delete_document_returning_attachment(&pool, act_id, doc.id).await?;
        assert_eq!(removed_att_id, att.id);
        assert!(delete_if_unreferenced(&state, removed_att_id).await?);
        assert!(!storage.contains(&att.storage_key).await);
        Ok(())
    }
}
