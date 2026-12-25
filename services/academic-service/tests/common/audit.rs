#![allow(dead_code, reason = "shared across integration tests")]

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;

#[derive(Default)]
pub(crate) struct RecordedAuditLog(Mutex<Vec<AuditLogEntry>>);

impl RecordedAuditLog {
    pub(crate) fn shared() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub(crate) fn entries(&self) -> Result<Vec<AuditLogEntry>, AppError> {
        self.0
            .lock()
            .map(|entries| entries.clone())
            .map_err(|_| AppError::internal("poisoned"))
    }

    pub(crate) fn take(&self) -> Result<Vec<AuditLogEntry>, AppError> {
        self.0
            .lock()
            .map(|mut entries| std::mem::take(&mut *entries))
            .map_err(|_| AppError::internal("poisoned"))
    }
}

#[async_trait]
impl AuditLogClient for RecordedAuditLog {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        self.0
            .lock()
            .map_err(|_| AppError::internal("poisoned"))?
            .push(entry);
        Ok(())
    }
}
