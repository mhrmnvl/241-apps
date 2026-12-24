use async_trait::async_trait;
use platform_core::error::AppError;
pub use service_clients::presence::{MonthlyPresenceSummary, PresenceClient as HttpPresenceLookup};
use uuid::Uuid;

fn has_valid_counts(month: &MonthlyPresenceSummary) -> bool {
    [
        month.present_days,
        month.absent_days,
        month.late_count,
        month.late_minutes,
        month.early_leave_count,
        month.leave_days,
        month.official_duty_days,
    ]
    .into_iter()
    .all(|count| count >= 0)
}

#[async_trait]
pub trait PresenceLookupPort: Send + Sync {
    async fn is_period_closed(&self, year: i32, month: i32) -> Result<bool, AppError>;
    async fn summarize_month(
        &self,
        user_ids: &[Uuid],
        year: i32,
        month: i32,
    ) -> Result<Vec<MonthlyPresenceSummary>, AppError>;
}

#[async_trait]
impl PresenceLookupPort for HttpPresenceLookup {
    async fn is_period_closed(&self, year: i32, month: i32) -> Result<bool, AppError> {
        Self::is_period_closed(self, year, month).await
    }

    async fn summarize_month(
        &self,
        user_ids: &[Uuid],
        year: i32,
        month: i32,
    ) -> Result<Vec<MonthlyPresenceSummary>, AppError> {
        let rows = self.month_of_users(user_ids, year, month).await?;
        if rows.iter().all(has_valid_counts) {
            return Ok(rows);
        }
        tracing::error!("presence monthly summary contained negative count");
        Err(AppError::service_unavailable("PRESENCE_UNAVAILABLE"))
    }
}
