use async_trait::async_trait;
use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

pub use service_clients::presence::{
    GateSuggestion, PresenceClient as HttpPresenceLookup, PresenceDayStatus,
};

#[async_trait]
pub trait PresenceLookupPort: Send + Sync {
    async fn find_by_users_and_date(
        &self,
        user_ids: &[Uuid],
        date: Timestamp,
    ) -> Result<Vec<GateSuggestion>, AppError>;
}

#[async_trait]
impl PresenceLookupPort for HttpPresenceLookup {
    async fn find_by_users_and_date(
        &self,
        user_ids: &[Uuid],
        date: Timestamp,
    ) -> Result<Vec<GateSuggestion>, AppError> {
        self.day_of_users(user_ids, date).await
    }
}
