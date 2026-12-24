use std::time::Duration;

use async_trait::async_trait;
use platform_core::cache::TtlCache;
use platform_core::service_client::ServiceClient;
pub use service_clients::hr::EmployeeDirectoryRow;
use service_clients::hr::HrClient;

use crate::platform::{LookupOutcome, answer_or_default, normalize_optional_url};

#[async_trait]
pub trait HrLookupPort: Send + Sync {
    async fn list_employees(&self) -> LookupOutcome<Vec<EmployeeDirectoryRow>>;
}

pub struct HttpHrLookup {
    hr: Option<HrClient>,
    directory: TtlCache<(), Vec<EmployeeDirectoryRow>>,
}

impl HttpHrLookup {
    pub fn new(client: ServiceClient, base_url: Option<String>, ttl: Duration) -> Self {
        Self {
            hr: normalize_optional_url(base_url).map(|url| HrClient::new(client, url)),
            directory: TtlCache::new(ttl, 1),
        }
    }
}

#[async_trait]
impl HrLookupPort for HttpHrLookup {
    async fn list_employees(&self) -> LookupOutcome<Vec<EmployeeDirectoryRow>> {
        let answer = self
            .hr
            .as_ref()
            .map(|hr| self.directory.get_or_fetch((), hr.directory()));
        answer_or_default("hr", answer).await
    }
}
