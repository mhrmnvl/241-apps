use async_trait::async_trait;
use platform_core::error::AppError;
pub use service_clients::assessment::{
    AssessmentClient as HttpReportCardLookup, ReportCardAverage,
};
use uuid::Uuid;

#[async_trait]
pub trait ReportCardLookupPort: Send + Sync {
    async fn find_averages_by_enrollment_ids(
        &self,
        enrollment_ids: &[Uuid],
    ) -> Result<Vec<ReportCardAverage>, AppError>;
}

#[async_trait]
impl ReportCardLookupPort for HttpReportCardLookup {
    async fn find_averages_by_enrollment_ids(
        &self,
        enrollment_ids: &[Uuid],
    ) -> Result<Vec<ReportCardAverage>, AppError> {
        self.report_card_averages(enrollment_ids).await
    }
}
