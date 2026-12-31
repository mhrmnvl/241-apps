mod pdf_name;
pub mod presign;
pub mod s3_client;
pub mod sigv4;
pub mod upload_guard;

pub use presign::{presign_get, presign_get_pdf};
pub use s3_client::{HttpS3Storage, ObjectStoragePort, S3StorageConfig, StoredObject};
pub use upload_guard::{UploadPolicy, ValidatedUpload, validate_upload};

pub async fn delete_or_log(storage: &dyn ObjectStoragePort, key: &str, what: &str) {
    if let Err(err) = storage.delete(key).await {
        tracing::warn!(storage_key = %key, what, error = %err, "failed to delete stored object");
    }
}
