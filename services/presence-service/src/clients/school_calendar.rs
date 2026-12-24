use std::time::Duration;

use async_trait::async_trait;
use jiff::civil::Date;
use platform_core::cache::TtlCache;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use service_clients::academic::AcademicClient;
pub use service_clients::academic::SchoolHoliday;

const KEPT_RANGES: usize = 24;
const LAST_KNOWN_TTL: Duration = Duration::from_hours(24);

#[async_trait]
pub trait SchoolCalendarPort: Send + Sync {
    async fn holidays(&self, from: Date, to: Date) -> Result<Vec<SchoolHoliday>, AppError>;
}

pub struct HttpSchoolCalendar {
    academic: AcademicClient,
    fresh: TtlCache<(Date, Date), Vec<SchoolHoliday>>,
    last_known: TtlCache<(Date, Date), Vec<SchoolHoliday>>,
}

impl HttpSchoolCalendar {
    pub fn new(client: ServiceClient, academic_url: impl Into<String>, ttl: Duration) -> Self {
        Self {
            academic: AcademicClient::new(client, academic_url),
            fresh: TtlCache::new(ttl, KEPT_RANGES),
            last_known: TtlCache::new(LAST_KNOWN_TTL, KEPT_RANGES),
        }
    }
}

#[async_trait]
impl SchoolCalendarPort for HttpSchoolCalendar {
    async fn holidays(&self, from: Date, to: Date) -> Result<Vec<SchoolHoliday>, AppError> {
        let range = (from, to);
        let read = self.academic.school_holidays(from, to);
        match self.fresh.get_or_fetch(range, read).await {
            Ok(holidays) => {
                self.last_known.insert(range, holidays.clone()).await;
                Ok(holidays)
            }
            Err(error) => {
                let known = self.last_known.get(&range).await.ok_or(error)?;
                tracing::warn!(%from, %to, "academic calendar unreachable, last known days used");
                Ok(known)
            }
        }
    }
}
