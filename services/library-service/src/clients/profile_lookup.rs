use std::collections::HashMap;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::profiles::{NameProfile, ProfileBatchClient};
use uuid::Uuid;

#[async_trait]
pub trait ProfileLookupPort: Send + Sync {
    async fn resolve_names(&self, user_ids: &[Uuid]) -> Result<HashMap<Uuid, String>, AppError>;
}

pub type HttpProfileLookup = ProfileBatchClient<NameProfile>;

#[async_trait]
impl ProfileLookupPort for HttpProfileLookup {
    async fn resolve_names(&self, user_ids: &[Uuid]) -> Result<HashMap<Uuid, String>, AppError> {
        let rows = Self::find_by_user_ids(self, user_ids).await?;
        Ok(rows.into_iter().map(|(id, row)| (id, row.name)).collect())
    }
}
