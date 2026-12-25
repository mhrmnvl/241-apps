use std::time::Duration;

use async_trait::async_trait;
use platform_core::cache::TtlCache;
use platform_core::service_client::ServiceClient;
use service_clients::employee::EmployeeClient;
pub use service_clients::employee::EmployeeDirectoryRow;

use crate::clients::{LookupOutcome, answer_or_default, normalize_optional_url};

#[async_trait]
pub trait EmployeeLookupPort: Send + Sync {
    async fn list_employees(&self) -> LookupOutcome<Vec<EmployeeDirectoryRow>>;
}

pub struct HttpEmployeeLookup {
    employee: Option<EmployeeClient>,
    directory: TtlCache<(), Vec<EmployeeDirectoryRow>>,
}

impl HttpEmployeeLookup {
    pub fn new(client: ServiceClient, base_url: Option<String>, ttl: Duration) -> Self {
        Self {
            employee: normalize_optional_url(base_url).map(|url| EmployeeClient::new(client, url)),
            directory: TtlCache::new(ttl, 1),
        }
    }
}

#[async_trait]
impl EmployeeLookupPort for HttpEmployeeLookup {
    async fn list_employees(&self) -> LookupOutcome<Vec<EmployeeDirectoryRow>> {
        let answer = self
            .employee
            .as_ref()
            .map(|employee| self.directory.get_or_fetch((), employee.directory()));
        answer_or_default("employee", answer).await
    }
}
