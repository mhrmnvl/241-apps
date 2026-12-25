use std::collections::HashMap;

use async_trait::async_trait;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use tokio::sync::Mutex;
use uuid::Uuid;

#[derive(Default)]
pub(crate) struct FakeStorage {
    pub objects: Mutex<HashMap<String, StoredObject>>,
    pub deleted_keys: Mutex<Vec<String>>,
}

impl FakeStorage {
    pub(crate) async fn contains(&self, key: &str) -> bool {
        self.objects.lock().await.contains_key(key)
    }

    pub(crate) async fn deleted_keys(&self) -> Vec<String> {
        self.deleted_keys.lock().await.clone()
    }
}

#[async_trait]
impl ObjectStoragePort for FakeStorage {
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
        self.deleted_keys.lock().await.push(key.to_owned());
        self.objects.lock().await.remove(key);
        Ok(())
    }
}

pub(crate) fn staff_name(user_id: Uuid) -> String {
    format!("Staff {user_id}")
}

#[derive(Default)]
pub(crate) struct FakeAuditLog {
    pub entries: Mutex<Vec<AuditLogEntry>>,
}

impl FakeAuditLog {
    pub(crate) async fn actions(&self) -> Vec<(String, String)> {
        self.entries
            .lock()
            .await
            .iter()
            .map(|entry| (entry.action.clone(), entry.resource.clone()))
            .collect()
    }
}

#[async_trait]
impl AuditLogClient for FakeAuditLog {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        self.entries.lock().await.push(entry);
        Ok(())
    }
}
