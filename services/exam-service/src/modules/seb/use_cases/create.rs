use platform_core::error::AppError;
use platform_core::storage::delete_or_log;
use serde_json::json;
use uuid::Uuid;

use crate::modules::seb::domain::builder::{build_seb_settings, seb_config_key, seb_file};
use crate::modules::seb::domain::{
    SebConfigRecord, build_seb_storage_key, validate_config_key, validate_origin,
    validate_quit_password, validate_seb_file_bytes, validate_seb_filename, validate_seb_name,
};
use crate::modules::seb::repo::{self, NewSebConfig};
use crate::modules::seb::use_cases::audit_seb_mutation;
use crate::state::ExamState;

const SEB_CONTENT_TYPE: &str = "application/seb";

pub(crate) struct CreateSebConfigInput {
    pub name: String,
    pub config_key: String,
    pub original_name: String,
    pub bytes: Vec<u8>,
}

async fn store_new_config(
    state: &ExamState,
    actor_id: Uuid,
    name: &str,
    config_key: &str,
    bytes: Vec<u8>,
) -> Result<SebConfigRecord, AppError> {
    if repo::find_by_config_key(&state.pool, config_key)
        .await?
        .is_some()
    {
        return Err(AppError::conflict("CONFIG_KEY_EXISTS"));
    }

    let id = Uuid::new_v4();
    let storage_key = build_seb_storage_key(id);
    state
        .storage
        .put(&storage_key, bytes, SEB_CONTENT_TYPE)
        .await?;

    let new_row = NewSebConfig {
        id,
        name,
        config_key,
        storage_key: &storage_key,
        is_active: true,
        created_by_id: actor_id,
    };
    match repo::insert(&state.pool, &new_row).await {
        Ok(record) => Ok(record),
        Err(err) => {
            delete_or_log(
                state.storage.as_ref(),
                &storage_key,
                "unsaved SEB configuration",
            )
            .await;
            Err(err)
        }
    }
}

pub(crate) async fn create(
    state: &ExamState,
    actor_id: Uuid,
    input: CreateSebConfigInput,
) -> Result<SebConfigRecord, AppError> {
    let name = validate_seb_name(&input.name)?;
    let config_key = validate_config_key(&input.config_key)?;
    validate_seb_filename(&input.original_name)?;
    validate_seb_file_bytes(&input.bytes)?;

    let created = store_new_config(state, actor_id, &name, &config_key, input.bytes).await?;
    audit_seb_mutation(
        state,
        actor_id,
        "exam-settings.create-seb-config",
        created.id,
        json!({ "name": created.name, "configKey": created.config_key }),
    )
    .await;
    Ok(created)
}

pub(crate) async fn generate(
    state: &ExamState,
    actor_id: Uuid,
    origin: Option<&str>,
    name: String,
    quit_password: Option<String>,
) -> Result<SebConfigRecord, AppError> {
    let allowed_origin = validate_origin(origin, &state.allowed_origins)?;
    let validated_name = validate_seb_name(&name)?;
    let validated_password = validate_quit_password(quit_password.as_deref())?;
    let has_quit_password = validated_password.is_some();
    let start_url = format!("{allowed_origin}/my-exams");

    let (config_key, file_bytes) = tokio::task::spawn_blocking(move || {
        let settings = build_seb_settings(&start_url, validated_password.as_deref());
        let key = seb_config_key(&settings);
        let bytes = seb_file(&settings)?;
        Ok::<(String, Vec<u8>), AppError>((key, bytes))
    })
    .await
    .map_err(|err| AppError::internal(format!("seb generator join error: {err}")))??;

    validate_seb_file_bytes(&file_bytes)?;
    let created =
        store_new_config(state, actor_id, &validated_name, &config_key, file_bytes).await?;
    audit_seb_mutation(
        state,
        actor_id,
        "exam-settings.generate-seb-config",
        created.id,
        json!({
            "name": created.name,
            "configKey": created.config_key,
            "hasQuitPassword": has_quit_password,
        }),
    )
    .await;
    Ok(created)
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
    use crate::clients::academic::HttpAcademicLookup;
    use crate::clients::assessment::HttpScorePublisher;
    use crate::clients::employee::HttpEmployeeLookup;
    use crate::clients::identity::HttpIdentityDirectory;
    use crate::clients::student::HttpStudentLookup;
    use crate::modules::seb::use_cases::mutate;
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
                ServiceClient::new(http, "prov".to_owned(), Duration::from_secs(2)),
                "http://127.0.0.1:1",
            )),
            my_exams_cache: Arc::new(TtlCache::new(
                MY_EXAMS_CACHE_TTL,
                MY_EXAMS_CACHE_MAX_ENTRIES,
            )),
            excel_parse_semaphore: Arc::new(Semaphore::new(1)),
        })
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn create_cleans_up_s3_on_db_insert_failure(pool: PgPool) -> TestResult {
        sqlx::query(
            "CREATE FUNCTION fail_seb_insert() RETURNS trigger AS $$ \
             BEGIN RAISE EXCEPTION 'forced db failure'; END; $$ LANGUAGE plpgsql",
        )
        .execute(&pool)
        .await?;
        sqlx::query(
            "CREATE TRIGGER trg_fail_seb_insert BEFORE INSERT ON seb_configs \
             FOR EACH ROW EXECUTE FUNCTION fail_seb_insert()",
        )
        .execute(&pool)
        .await?;

        let storage = Arc::new(TrackingStorage::default());
        let state = make_state(pool, storage.clone())?;
        let res = create(
            &state,
            Uuid::new_v4(),
            CreateSebConfigInput {
                name: "Lab".to_owned(),
                config_key: "a".repeat(64),
                original_name: "lab.seb".to_owned(),
                bytes: b"seb-bytes".to_vec(),
            },
        )
        .await;
        assert!(res.is_err());
        assert_eq!(*storage.put_count.lock().await, 1);
        assert_eq!(*storage.delete_count.lock().await, 1);
        assert!(storage.objects.lock().await.is_empty());
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn delete_preserves_s3_when_db_delete_fails(pool: PgPool) -> TestResult {
        let storage = Arc::new(TrackingStorage::default());
        let state = make_state(pool.clone(), storage.clone())?;
        let created = create(
            &state,
            Uuid::new_v4(),
            CreateSebConfigInput {
                name: "Lab".to_owned(),
                config_key: "b".repeat(64),
                original_name: "lab.seb".to_owned(),
                bytes: b"seb-bytes".to_vec(),
            },
        )
        .await?;

        sqlx::query(
            "CREATE FUNCTION fail_seb_delete() RETURNS trigger AS $$ \
             BEGIN RAISE EXCEPTION 'forced delete failure'; END; $$ LANGUAGE plpgsql",
        )
        .execute(&pool)
        .await?;
        sqlx::query(
            "CREATE TRIGGER trg_fail_seb_delete BEFORE DELETE ON seb_configs \
             FOR EACH ROW EXECUTE FUNCTION fail_seb_delete()",
        )
        .execute(&pool)
        .await?;

        let res = mutate::delete(&state, Uuid::new_v4(), created.id).await;
        assert!(res.is_err());
        assert_eq!(*storage.delete_count.lock().await, 0);
        assert!(
            storage
                .objects
                .lock()
                .await
                .contains_key(&created.storage_key)
        );
        Ok(())
    }
}
