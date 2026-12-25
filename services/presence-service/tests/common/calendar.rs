use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use async_trait::async_trait;
use jiff::civil::Date;
use platform_core::error::AppError;
use presence_service::clients::school_calendar::{SchoolCalendarPort, SchoolHoliday};
use serde_json::json;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::TEST_PROVISIONING_TOKEN;

#[derive(Default)]
pub(crate) struct MockSchoolCalendar {
    holidays: Mutex<Vec<SchoolHoliday>>,
    fail_503: AtomicBool,
    calls: AtomicUsize,
}

impl MockSchoolCalendar {
    pub(crate) fn set(&self, holidays: Vec<SchoolHoliday>) {
        *self.holidays.lock().unwrap_or_else(PoisonError::into_inner) = holidays;
    }

    pub(crate) fn call_count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    pub(crate) fn set_fail_503(&self, fail: bool) {
        self.fail_503.store(fail, Ordering::SeqCst);
    }
}

#[async_trait]
impl SchoolCalendarPort for MockSchoolCalendar {
    async fn holidays(&self, from: Date, to: Date) -> Result<Vec<SchoolHoliday>, AppError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.fail_503.load(Ordering::SeqCst) {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        let holidays = self.holidays.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(holidays
            .iter()
            .filter(|day| day.start_date <= to && day.end_date >= from)
            .cloned()
            .collect())
    }
}

pub(crate) async fn mock_empty_calendar(server: &MockServer) {
    Mock::given(method("GET"))
        .and(path("/academic-calendars/holidays"))
        .and(header("x-provisioning-token", TEST_PROVISIONING_TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(server)
        .await;
}
