use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::multipart::MultipartFailure;
use platform_core::storage::{UploadPolicy, validate_upload};
use uuid::Uuid;

use crate::modules::attachments::repo::{self, NewAttachment};
use crate::modules::attachments::{AttachmentRecord, OwnerModule};
use crate::state::CounselingState;

pub(super) struct AuthorizedAttachmentContent {
    pub original_name: String,
    pub mime_type: String,
    pub bytes: Vec<u8>,
}

pub(crate) fn upload_error(failure: impl Into<MultipartFailure>) -> AppError {
    failure
        .into()
        .into_error(UploadPolicy::evidence().max_bytes)
}

fn build_storage_key(category_prefix: &str, id: Uuid, extension: &str) -> String {
    let clean_prefix = category_prefix.trim_matches('/');
    if clean_prefix.is_empty() {
        format!("counseling/{id}.{extension}")
    } else {
        format!("counseling/{clean_prefix}/{id}.{extension}")
    }
}

async fn delete_storage_best_effort(state: &CounselingState, storage_key: &str, context: &str) {
    if let Err(err) = state.storage.delete(storage_key).await {
        tracing::error!(
            storage_key = %storage_key,
            context,
            error = %err,
            "failed to delete S3 object"
        );
    }
}

pub(crate) async fn store_attachment(
    state: &CounselingState,
    owner_module: OwnerModule,
    category_prefix: &str,
    uploaded_by: Uuid,
    original_name: &str,
    bytes: Vec<u8>,
    policy: UploadPolicy,
) -> Result<AttachmentRecord, AppError> {
    let validated = validate_upload(original_name, bytes, policy)?;
    let id = Uuid::new_v4();
    let storage_key = build_storage_key(category_prefix, id, validated.extension);
    let size_bytes = i64::try_from(validated.bytes.len())
        .map_err(|_| AppError::internal("attachment size overflow"))?;

    state
        .storage
        .put(&storage_key, validated.bytes, validated.mime_type)
        .await?;

    let new_row = NewAttachment {
        id,
        owner_module,
        storage_key: &storage_key,
        original_name: &validated.original_name,
        mime_type: validated.mime_type,
        size_bytes,
        sha256: &validated.sha256,
        uploaded_by_user_id: uploaded_by,
    };
    match repo::insert(&state.pool, &new_row).await {
        Ok(record) => Ok(record),
        Err(err) => {
            delete_storage_best_effort(state, &storage_key, "rollback_after_db_error").await;
            Err(err)
        }
    }
}

pub(crate) async fn delete_if_unreferenced(
    state: &CounselingState,
    attachment_id: Uuid,
) -> Result<bool, AppError> {
    let Some(storage_key) = repo::try_soft_delete_unreferenced(&state.pool, attachment_id).await?
    else {
        return Ok(false);
    };
    delete_storage_best_effort(state, &storage_key, "post_commit_cleanup").await;
    Ok(true)
}

async fn can_read_attachment(
    state: &CounselingState,
    user: &AuthenticatedUser,
    record: &AttachmentRecord,
) -> Result<bool, AppError> {
    if assert_permissions(user, &[record.owner_module.required_read_permission()]).is_ok() {
        return Ok(true);
    }
    if assert_permissions(user, &["counseling-letters.read"]).is_ok() {
        return repo::is_linked_to_active_letter(&state.pool, record.id).await;
    }
    Ok(false)
}

pub(super) async fn load_authorized_content(
    state: &CounselingState,
    user: &AuthenticatedUser,
    attachment_id: Uuid,
) -> Result<AuthorizedAttachmentContent, AppError> {
    assert_any_permission(
        user,
        &[
            "counseling-incidents.read",
            "counseling-letters.read",
            "counseling-activities.read",
        ],
    )?;
    let record = repo::find_active_by_id(&state.pool, attachment_id)
        .await?
        .ok_or_else(|| AppError::not_found("ATTACHMENT_NOT_FOUND"))?;
    if !can_read_attachment(state, user, &record).await? {
        return Err(AppError::forbidden("ATTACHMENT_ACCESS_DENIED"));
    }
    let stored = state.storage.get(&record.storage_key).await?;
    Ok(AuthorizedAttachmentContent {
        original_name: record.original_name,
        mime_type: record.mime_type,
        bytes: stored.bytes,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::time::Duration;

    use async_trait::async_trait;
    use axum::http::StatusCode;
    use platform_core::audit_log::HttpAuditLogClient;
    use platform_core::error::AppError;
    use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
    use platform_core::service_client::ServiceClient;
    use platform_core::storage::{ObjectStoragePort, StoredObject, UploadPolicy};
    use platform_core::time::jakarta_tz;
    use serde_json::json;
    use sqlx::PgPool;
    use tokio::sync::Mutex;
    use uuid::Uuid;

    use crate::modules::attachments::{
        OwnerModule, delete_if_unreferenced, lock_active_attachment_in_tx, store_attachment,
    };
    use crate::platform::academic_lookup::HttpAcademicLookup;
    use crate::platform::employee_lookup::HttpEmployeeLookup;
    use crate::platform::profile_lookup::HttpProfileLookup;
    use crate::platform::student_lookup::HttpStudentLookup;
    use crate::state::CounselingState;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[derive(Default)]
    struct InMemoryStorage {
        objects: Mutex<HashMap<String, StoredObject>>,
        delete_calls: AtomicUsize,
        fail_delete: AtomicBool,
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
            self.delete_calls.fetch_add(1, Ordering::SeqCst);
            if self.fail_delete.load(Ordering::SeqCst) {
                return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
            }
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
    async fn delete_if_unreferenced_preserves_when_linked_or_snapshotted_and_deletes_when_clear(
        pool: PgPool,
    ) -> TestResult {
        let storage = Arc::new(InMemoryStorage::default());
        let state = test_state(pool.clone(), storage.clone())?;
        let user_id = Uuid::new_v4();
        let png = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00];

        let rec_letter = store_attachment(
            &state,
            OwnerModule::Incident,
            "incidents",
            user_id,
            "bukti.png",
            png.clone(),
            UploadPolicy::evidence(),
        )
        .await?;
        assert!(storage.contains(&rec_letter.storage_key).await);

        let letter_id: Uuid = sqlx::query_scalar(
            "INSERT INTO counseling_letters (letter_type, letter_year, letter_date, city, subject, subject_kind, body_text, created_by_user_id)
             VALUES ('PARENT_SUMMONS', 2026, '2026-08-10', 'Bandung', 'Panggilan', 'STUDENT', 'Isi', $1)
             RETURNING id",
        )
        .bind(user_id)
        .fetch_one(&pool)
        .await?;

        let link_id: Uuid = sqlx::query_scalar(
            "INSERT INTO counseling_letter_attachments (letter_id, attachment_id, label)
             VALUES ($1, $2, 'Bukti')
             RETURNING id",
        )
        .bind(letter_id)
        .bind(rec_letter.id)
        .fetch_one(&pool)
        .await?;

        assert!(!delete_if_unreferenced(&state, rec_letter.id).await?);
        assert!(storage.contains(&rec_letter.storage_key).await);

        sqlx::query("DELETE FROM counseling_letter_attachments WHERE id = $1")
            .bind(link_id)
            .execute(&pool)
            .await?;

        assert!(delete_if_unreferenced(&state, rec_letter.id).await?);
        assert!(!storage.contains(&rec_letter.storage_key).await);

        let rec_snap = store_attachment(
            &state,
            OwnerModule::Letterhead,
            "letterhead",
            user_id,
            "logo.png",
            png,
            UploadPolicy::image_asset(),
        )
        .await?;

        sqlx::query(
            "INSERT INTO counseling_letters (letter_type, status, letter_year, letter_date, city, subject, subject_kind, body_text, letterhead_snapshot, created_by_user_id)
             VALUES ('WARNING_LETTER', 'ISSUED', 2026, '2026-08-11', 'Bandung', 'SP 1', 'STUDENT', 'Isi', $1, $2)",
        )
        .bind(json!({ "logoAttachmentId": rec_snap.id }))
        .bind(user_id)
        .execute(&pool)
        .await?;

        assert!(!delete_if_unreferenced(&state, rec_snap.id).await?);
        assert!(storage.contains(&rec_snap.storage_key).await);

        let rec_sign = store_attachment(
            &state,
            OwnerModule::Letterhead,
            "signers",
            user_id,
            "ttd.png",
            vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00],
            UploadPolicy::image_asset(),
        )
        .await?;
        let signer_id: Uuid = sqlx::query_scalar(
            "INSERT INTO counseling_signers (name, title, role_slot, signature_attachment_id)
             VALUES ('Ustadz Z', 'Guru BK', 'COUNSELOR', $1)
             RETURNING id",
        )
        .bind(rec_sign.id)
        .fetch_one(&pool)
        .await?;
        assert!(!delete_if_unreferenced(&state, rec_sign.id).await?);
        sqlx::query("UPDATE counseling_signers SET deleted_at = now() WHERE id = $1")
            .bind(signer_id)
            .execute(&pool)
            .await?;
        assert!(delete_if_unreferenced(&state, rec_sign.id).await?);
        assert!(!storage.contains(&rec_sign.storage_key).await);

        let rec_act = store_attachment(
            &state,
            OwnerModule::Activity,
            "activities",
            user_id,
            "proposal.pdf",
            b"%PDF-1.7\n1 0 obj".to_vec(),
            UploadPolicy::evidence(),
        )
        .await?;
        let act_id: Uuid = sqlx::query_scalar(
            "INSERT INTO student_activities (title, category, start_date, end_date, created_by_user_id)
             VALUES ('LDKS', 'LDKS', '2026-08-10', '2026-08-11', $1)
             RETURNING id",
        )
        .bind(user_id)
        .fetch_one(&pool)
        .await?;
        let doc_id: Uuid = sqlx::query_scalar(
            "INSERT INTO activity_documents (activity_id, attachment_id, doc_type, title)
             VALUES ($1, $2, 'PROPOSAL', 'Proposal LDKS')
             RETURNING id",
        )
        .bind(act_id)
        .bind(rec_act.id)
        .fetch_one(&pool)
        .await?;
        assert!(!delete_if_unreferenced(&state, rec_act.id).await?);
        sqlx::query("DELETE FROM activity_documents WHERE id = $1")
            .bind(doc_id)
            .execute(&pool)
            .await?;
        assert!(delete_if_unreferenced(&state, rec_act.id).await?);

        let too_long_prefix = "x".repeat(510);
        assert!(
            store_attachment(
                &state,
                OwnerModule::Incident,
                &too_long_prefix,
                user_id,
                "clean.png",
                vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00],
                UploadPolicy::evidence(),
            )
            .await
            .is_err()
        );
        assert!(
            !storage
                .objects
                .lock()
                .await
                .keys()
                .any(|k| k.contains(&too_long_prefix))
        );

        let bad_err = store_attachment(
            &state,
            OwnerModule::Incident,
            "incidents",
            user_id,
            "bad.jpg",
            b"<html>bad</html>".to_vec(),
            UploadPolicy::evidence(),
        )
        .await
        .err()
        .ok_or("expected invalid file type error")?;
        assert_eq!(bad_err.status_code(), StatusCode::BAD_REQUEST);
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn delete_if_unreferenced_succeeds_when_s3_delete_fails_and_is_concurrency_safe(
        pool: PgPool,
    ) -> TestResult {
        let storage = Arc::new(InMemoryStorage::default());
        let state = test_state(pool.clone(), storage.clone())?;
        let user_id = Uuid::new_v4();
        let png = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00];

        let rec_s3_fail = store_attachment(
            &state,
            OwnerModule::Incident,
            "incidents",
            user_id,
            "s3fail.png",
            png.clone(),
            UploadPolicy::evidence(),
        )
        .await?;
        storage.fail_delete.store(true, Ordering::SeqCst);
        assert!(delete_if_unreferenced(&state, rec_s3_fail.id).await?);
        let deleted_at_set: bool = sqlx::query_scalar(
            "SELECT deleted_at IS NOT NULL FROM counseling_attachments WHERE id = $1",
        )
        .bind(rec_s3_fail.id)
        .fetch_one(&pool)
        .await?;
        assert!(deleted_at_set);
        assert_eq!(storage.delete_calls.load(Ordering::SeqCst), 1);

        storage.fail_delete.store(false, Ordering::SeqCst);
        storage.delete_calls.store(0, Ordering::SeqCst);
        let rec_race = store_attachment(
            &state,
            OwnerModule::Incident,
            "incidents",
            user_id,
            "race.png",
            png,
            UploadPolicy::evidence(),
        )
        .await?;
        let (r1, r2) = tokio::join!(
            delete_if_unreferenced(&state, rec_race.id),
            delete_if_unreferenced(&state, rec_race.id)
        );
        let deleted_count = [r1?, r2?].into_iter().filter(|deleted| *deleted).count();
        assert_eq!(deleted_count, 1);
        assert_eq!(storage.delete_calls.load(Ordering::SeqCst), 1);
        assert!(!storage.contains(&rec_race.storage_key).await);
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn delete_if_unreferenced_covers_all_reference_tables_and_soft_deleted_parents(
        pool: PgPool,
    ) -> TestResult {
        let storage = Arc::new(InMemoryStorage::default());
        let state = test_state(pool.clone(), storage.clone())?;
        let user_id = Uuid::new_v4();
        let png = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00];

        let rec_inc = store_attachment(
            &state,
            OwnerModule::Incident,
            "incidents",
            user_id,
            "inc.png",
            png.clone(),
            UploadPolicy::evidence(),
        )
        .await?;
        let inc_id: Uuid = sqlx::query_scalar(
            "INSERT INTO student_incidents (kind, student_id, student_user_id, student_name_snapshot, occurred_on, severity, summary, reported_by_user_id, recorded_by_user_id)
             VALUES ('VIOLATION', $1, $2, 'Ahmad', '2026-08-10', 'LIGHT', 'Test', $3, $3)
             RETURNING id",
        )
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(user_id)
        .fetch_one(&pool)
        .await?;
        sqlx::query("INSERT INTO incident_evidences (incident_id, attachment_id) VALUES ($1, $2)")
            .bind(inc_id)
            .bind(rec_inc.id)
            .execute(&pool)
            .await?;
        assert!(!delete_if_unreferenced(&state, rec_inc.id).await?);
        sqlx::query("UPDATE student_incidents SET deleted_at = now() WHERE id = $1")
            .bind(inc_id)
            .execute(&pool)
            .await?;
        assert!(delete_if_unreferenced(&state, rec_inc.id).await?);

        let rec_archive = store_attachment(
            &state,
            OwnerModule::LetterArchive,
            "archives",
            user_id,
            "scan.png",
            png.clone(),
            UploadPolicy::evidence(),
        )
        .await?;
        let archive_letter_id: Uuid = sqlx::query_scalar(
            "INSERT INTO counseling_letters (letter_type, status, letter_year, letter_date, city, subject, subject_kind, body_text, signed_archive_attachment_id, created_by_user_id)
             VALUES ('PARENT_SUMMONS', 'SIGNED_ARCHIVED', 2026, '2026-08-10', 'Bandung', 'Scan', 'STUDENT', 'Isi', $1, $2)
             RETURNING id",
        )
        .bind(rec_archive.id)
        .bind(user_id)
        .fetch_one(&pool)
        .await?;
        assert!(!delete_if_unreferenced(&state, rec_archive.id).await?);
        sqlx::query("UPDATE counseling_letters SET deleted_at = now() WHERE id = $1")
            .bind(archive_letter_id)
            .execute(&pool)
            .await?;
        assert!(delete_if_unreferenced(&state, rec_archive.id).await?);

        let rec_logo = store_attachment(
            &state,
            OwnerModule::Letterhead,
            "letterhead",
            user_id,
            "logo.png",
            png.clone(),
            UploadPolicy::image_asset(),
        )
        .await?;
        let rec_stamp = store_attachment(
            &state,
            OwnerModule::Letterhead,
            "letterhead",
            user_id,
            "stamp.png",
            png.clone(),
            UploadPolicy::image_asset(),
        )
        .await?;
        sqlx::query(
            "UPDATE counseling_letter_settings SET logo_attachment_id = $1, stamp_attachment_id = $2 WHERE key = 'default'",
        )
        .bind(rec_logo.id)
        .bind(rec_stamp.id)
        .execute(&pool)
        .await?;
        assert!(!delete_if_unreferenced(&state, rec_logo.id).await?);
        assert!(!delete_if_unreferenced(&state, rec_stamp.id).await?);
        sqlx::query(
            "UPDATE counseling_letter_settings SET logo_attachment_id = NULL, stamp_attachment_id = NULL WHERE key = 'default'",
        )
        .execute(&pool)
        .await?;
        assert!(delete_if_unreferenced(&state, rec_logo.id).await?);
        assert!(delete_if_unreferenced(&state, rec_stamp.id).await?);

        let rec_snap_sa = store_attachment(
            &state,
            OwnerModule::Letterhead,
            "signers",
            user_id,
            "sa.png",
            png.clone(),
            UploadPolicy::image_asset(),
        )
        .await?;
        sqlx::query(
            "INSERT INTO counseling_letters (letter_type, status, letter_year, letter_date, city, subject, subject_kind, body_text, signers_snapshot, created_by_user_id)
             VALUES ('PARENT_SUMMONS', 'SIGNED_ARCHIVED', 2026, '2026-08-12', 'Bandung', 'SA', 'STUDENT', 'Isi', $1, $2)",
        )
        .bind(json!([{ "signatureAttachmentId": rec_snap_sa.id }]))
        .bind(user_id)
        .execute(&pool)
        .await?;
        assert!(!delete_if_unreferenced(&state, rec_snap_sa.id).await?);

        let rec_snap_void = store_attachment(
            &state,
            OwnerModule::Letterhead,
            "signers",
            user_id,
            "void.png",
            png.clone(),
            UploadPolicy::image_asset(),
        )
        .await?;
        sqlx::query(
            "INSERT INTO counseling_letters (letter_type, status, letter_year, letter_date, city, subject, subject_kind, body_text, signers_snapshot, created_by_user_id)
             VALUES ('PARENT_SUMMONS', 'VOID', 2026, '2026-08-13', 'Bandung', 'Void', 'STUDENT', 'Isi', $1, $2)",
        )
        .bind(json!([{ "signatureAttachmentId": rec_snap_void.id }]))
        .bind(user_id)
        .execute(&pool)
        .await?;
        assert!(!delete_if_unreferenced(&state, rec_snap_void.id).await?);

        let rec_soft_letter = store_attachment(
            &state,
            OwnerModule::Incident,
            "incidents",
            user_id,
            "soft-letter.png",
            png.clone(),
            UploadPolicy::evidence(),
        )
        .await?;
        let soft_letter_id: Uuid = sqlx::query_scalar(
            "INSERT INTO counseling_letters (letter_type, letter_year, letter_date, city, subject, subject_kind, body_text, created_by_user_id, deleted_at)
             VALUES ('PARENT_SUMMONS', 2026, '2026-08-10', 'Bandung', 'Deleted', 'STUDENT', 'Isi', $1, now())
             RETURNING id",
        )
        .bind(user_id)
        .fetch_one(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO counseling_letter_attachments (letter_id, attachment_id, label) VALUES ($1, $2, 'Bukti')",
        )
        .bind(soft_letter_id)
        .bind(rec_soft_letter.id)
        .execute(&pool)
        .await?;
        assert!(delete_if_unreferenced(&state, rec_soft_letter.id).await?);

        let rec_soft_act = store_attachment(
            &state,
            OwnerModule::Activity,
            "activities",
            user_id,
            "soft-act.png",
            png,
            UploadPolicy::evidence(),
        )
        .await?;
        let soft_act_id: Uuid = sqlx::query_scalar(
            "INSERT INTO student_activities (title, category, start_date, end_date, created_by_user_id, deleted_at)
             VALUES ('Deleted', 'LDKS', '2026-08-10', '2026-08-11', $1, now())
             RETURNING id",
        )
        .bind(user_id)
        .fetch_one(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO activity_documents (activity_id, attachment_id, doc_type, title) VALUES ($1, $2, 'PHOTO', 'Foto')",
        )
        .bind(soft_act_id)
        .bind(rec_soft_act.id)
        .execute(&pool)
        .await?;
        assert!(delete_if_unreferenced(&state, rec_soft_act.id).await?);
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn lock_active_attachment_in_tx_blocks_cleanup_until_commit_and_rejects_missing(
        pool: PgPool,
    ) -> TestResult {
        let storage = Arc::new(InMemoryStorage::default());
        let state = test_state(pool.clone(), storage)?;
        let user_id = Uuid::new_v4();
        let png = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00];

        let mut missing_tx = pool.begin().await?;
        let missing_err = lock_active_attachment_in_tx(&mut missing_tx, Uuid::new_v4())
            .await
            .err()
            .ok_or("expected 404 for missing attachment")?;
        assert_eq!(missing_err.status_code(), StatusCode::NOT_FOUND);
        missing_tx.rollback().await?;

        let rec = store_attachment(
            &state,
            OwnerModule::Incident,
            "incidents",
            user_id,
            "lock.png",
            png,
            UploadPolicy::evidence(),
        )
        .await?;

        let inc_id: Uuid = sqlx::query_scalar(
            "INSERT INTO student_incidents (kind, student_id, student_user_id, student_name_snapshot, occurred_on, severity, summary, reported_by_user_id, recorded_by_user_id)
             VALUES ('VIOLATION', $1, $2, 'Ahmad', '2026-08-10', 'LIGHT', 'Test', $3, $3)
             RETURNING id",
        )
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(user_id)
        .fetch_one(&pool)
        .await?;

        let mut link_tx = pool.begin().await?;
        lock_active_attachment_in_tx(&mut link_tx, rec.id).await?;
        sqlx::query("INSERT INTO incident_evidences (incident_id, attachment_id) VALUES ($1, $2)")
            .bind(inc_id)
            .bind(rec.id)
            .execute(&mut *link_tx)
            .await?;

        let state_clone = state.clone();
        let rec_id = rec.id;
        let cleanup_task =
            tokio::spawn(async move { delete_if_unreferenced(&state_clone, rec_id).await });
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(!cleanup_task.is_finished());
        link_tx.commit().await?;

        assert!(!cleanup_task.await??);

        sqlx::query("DELETE FROM incident_evidences WHERE attachment_id = $1")
            .bind(rec.id)
            .execute(&pool)
            .await?;
        assert!(delete_if_unreferenced(&state, rec.id).await?);

        let mut deleted_tx = pool.begin().await?;
        let deleted_err = lock_active_attachment_in_tx(&mut deleted_tx, rec.id)
            .await
            .err()
            .ok_or("expected 404 for soft-deleted attachment")?;
        assert_eq!(deleted_err.status_code(), StatusCode::NOT_FOUND);
        Ok(())
    }
}
