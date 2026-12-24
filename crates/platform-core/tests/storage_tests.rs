use std::sync::Mutex;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::storage::{ObjectStoragePort, StoredObject, delete_or_log};

#[derive(Default)]
struct BrokenStorage {
    asked: Mutex<Vec<String>>,
}

#[async_trait]
impl ObjectStoragePort for BrokenStorage {
    async fn put(&self, _: &str, _: Vec<u8>, _: &str) -> Result<(), AppError> {
        Err(AppError::internal("storage is down"))
    }

    async fn get(&self, _: &str) -> Result<StoredObject, AppError> {
        Err(AppError::internal("storage is down"))
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        self.asked
            .lock()
            .map_err(|_| AppError::internal("lock"))?
            .push(key.to_owned());
        Err(AppError::internal("storage is down"))
    }
}

#[tokio::test]
async fn a_failed_delete_does_not_stop_the_caller() -> Result<(), Box<dyn std::error::Error>> {
    let storage = BrokenStorage::default();
    delete_or_log(&storage, "avatars/old.webp", "replaced avatar").await;
    let asked = storage.asked.lock().map_err(|_| "lock")?;
    assert_eq!(*asked, ["avatars/old.webp"]);
    Ok(())
}
