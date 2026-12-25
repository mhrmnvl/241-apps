use platform_core::error::AppError;
use platform_core::storage::StoredObject;
use uuid::Uuid;

use crate::modules::exam_files::domain::{
    ExamFileRecord, build_exam_image_storage_key, validate_exam_image,
};
use crate::modules::exam_files::repo::{self, NewExamFile};
use crate::state::ExamState;

async fn delete_storage_best_effort(state: &ExamState, storage_key: &str, context: &str) {
    if let Err(err) = state.storage.delete(storage_key).await {
        tracing::error!(
            storage_key = %storage_key,
            context,
            error = %err,
            "failed to delete S3 object"
        );
    }
}

pub async fn upload_exam_image(
    state: &ExamState,
    bytes: Vec<u8>,
    original_name: &str,
    uploaded_by_id: Uuid,
) -> Result<ExamFileRecord, AppError> {
    let validated = validate_exam_image(&bytes, original_name)?;
    let id = Uuid::new_v4();
    let storage_key = build_exam_image_storage_key(id);

    state
        .storage
        .put(&storage_key, bytes, validated.mime.as_str())
        .await?;

    let new_row = NewExamFile {
        id,
        storage_key: &storage_key,
        mime_type: validated.mime.as_str(),
        size_bytes: validated.size_bytes,
        original_name: &validated.original_name,
        uploaded_by_id,
    };
    match repo::insert(&state.pool, &new_row).await {
        Ok(record) => Ok(record),
        Err(err) => {
            delete_storage_best_effort(state, &storage_key, "exam_file_db_insert_rollback").await;
            Err(err)
        }
    }
}

pub async fn read_exam_file(
    state: &ExamState,
    file_id: Uuid,
) -> Result<(ExamFileRecord, StoredObject), AppError> {
    let record = repo::find_by_id(&state.pool, file_id)
        .await?
        .ok_or_else(|| AppError::not_found("IMAGE_NOT_FOUND"))?;
    let stored = state.storage.get(&record.storage_key).await?;
    Ok((record, stored))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Arc;
    use std::time::Duration;

    use async_trait::async_trait;
    use platform_core::audit_log::HttpAuditLogClient;
    use platform_core::error::AppError;
    use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
    use platform_core::service_client::ServiceClient;
    use platform_core::storage::{ObjectStoragePort, StoredObject};
    use platform_core::time::jakarta_tz;
    use sqlx::PgPool;
    use tokio::sync::{Mutex, Semaphore};
    use uuid::Uuid;

    use super::*;
    use crate::platform::academic::HttpAcademicLookup;
    use crate::platform::assessment::HttpScorePublisher;
    use crate::platform::employee::HttpEmployeeLookup;
    use crate::platform::identity::HttpIdentityDirectory;
    use crate::platform::student::HttpStudentLookup;
    use crate::state::{MY_EXAMS_CACHE_MAX_ENTRIES, MY_EXAMS_CACHE_TTL};
    use platform_core::cache::TtlCache;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[derive(Default)]
    struct TrackingStorage {
        objects: Mutex<HashMap<String, StoredObject>>,
        put_count: Mutex<usize>,
        delete_count: Mutex<usize>,
    }

    #[async_trait]
    impl ObjectStoragePort for TrackingStorage {
        async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), AppError> {
            *self.put_count.lock().await += 1;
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
            *self.delete_count.lock().await += 1;
            self.objects.lock().await.remove(key);
            Ok(())
        }
    }

    fn make_state(
        pool: PgPool,
        storage: Arc<dyn ObjectStoragePort>,
    ) -> Result<ExamState, reqwest::Error> {
        let http = ServiceClient::build_http_client()?;
        let client = ServiceClient::new(http.clone(), "prov".to_owned(), Duration::from_secs(2));
        Ok(ExamState {
            pool,
            tz: jakarta_tz(),
            access_code_secret: "x".repeat(32),
            allowed_origins: vec!["https://exam.example".to_owned()],
            bulk_request_timeout: Duration::from_secs(60),
            identity: Arc::new(HttpIdentityClient::new(
                http.clone(),
                "http://127.0.0.1:1",
                "prov".to_owned(),
                IdentityCacheConfig::default(),
            )),
            audit_log: Arc::new(HttpAuditLogClient::new(
                http.clone(),
                "http://127.0.0.1:1",
                "prov".to_owned(),
                Duration::from_secs(2),
            )),
            storage,
            academic: Arc::new(HttpAcademicLookup::new(
                client.clone(),
                "http://127.0.0.1:1".to_owned(),
            )),
            employee: Arc::new(HttpEmployeeLookup::new(
                client.clone(),
                "http://127.0.0.1:1".to_owned(),
            )),
            student: Arc::new(HttpStudentLookup::new(
                client.clone(),
                "http://127.0.0.1:1".to_owned(),
            )),
            identity_directory: Arc::new(HttpIdentityDirectory::new(
                client,
                "http://127.0.0.1:1".to_owned(),
            )),
            score_publisher: Arc::new(HttpScorePublisher::new(
                http,
                "http://127.0.0.1:1",
                "prov".to_owned(),
                Duration::from_secs(2),
            )),
            my_exams_cache: Arc::new(TtlCache::new(
                MY_EXAMS_CACHE_TTL,
                MY_EXAMS_CACHE_MAX_ENTRIES,
            )),
            excel_parse_semaphore: Arc::new(Semaphore::new(1)),
        })
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn upload_cleans_up_s3_object_when_db_insert_fails(pool: PgPool) -> TestResult {
        sqlx::query(
            "CREATE FUNCTION fail_exam_files_insert() RETURNS trigger AS $$ \
             BEGIN RAISE EXCEPTION 'forced db failure'; END; $$ LANGUAGE plpgsql",
        )
        .execute(&pool)
        .await?;
        sqlx::query(
            "CREATE TRIGGER trg_fail_exam_files BEFORE INSERT ON exam_files \
             FOR EACH ROW EXECUTE FUNCTION fail_exam_files_insert()",
        )
        .execute(&pool)
        .await?;

        let storage = Arc::new(TrackingStorage::default());
        let state = make_state(pool, storage.clone())?;
        let png = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x01];

        let res = upload_exam_image(&state, png, "soal.png", Uuid::new_v4()).await;
        assert!(res.is_err());
        assert_eq!(*storage.put_count.lock().await, 1);
        assert_eq!(*storage.delete_count.lock().await, 1);
        assert!(storage.objects.lock().await.is_empty());
        Ok(())
    }
}
