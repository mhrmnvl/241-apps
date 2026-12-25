use jiff::civil::Date;
use platform_core::error::AppError;
use serde::Deserialize;
use uuid::Uuid;

use super::AcademicClient;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchoolHoliday {
    pub id: Uuid,
    pub title: String,
    pub start_date: Date,
    pub end_date: Date,
}

impl AcademicClient {
    pub async fn school_holidays(
        &self,
        from: Date,
        to: Date,
    ) -> Result<Vec<SchoolHoliday>, AppError> {
        let path = format!("/academic-calendars/holidays?fromDate={from}&toDate={to}");
        self.provider.get(&path).await
    }
}
