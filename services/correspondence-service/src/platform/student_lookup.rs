use std::time::Duration;

use async_trait::async_trait;
use platform_core::cache::TtlCache;
use platform_core::service_client::ServiceClient;
use service_clients::student::StudentClient;
pub use service_clients::student::StudentDirectoryRow;

use crate::platform::{LookupOutcome, answer_or_default, normalize_optional_url};

#[async_trait]
pub trait StudentLookupPort: Send + Sync {
    async fn list_active_students(&self) -> LookupOutcome<Vec<StudentDirectoryRow>>;
}

pub struct HttpStudentLookup {
    student: Option<StudentClient>,
    directory: TtlCache<(), Vec<StudentDirectoryRow>>,
}

impl HttpStudentLookup {
    pub fn new(client: ServiceClient, base_url: Option<String>, ttl: Duration) -> Self {
        Self {
            student: normalize_optional_url(base_url).map(|url| StudentClient::new(client, url)),
            directory: TtlCache::new(ttl, 1),
        }
    }
}

#[async_trait]
impl StudentLookupPort for HttpStudentLookup {
    async fn list_active_students(&self) -> LookupOutcome<Vec<StudentDirectoryRow>> {
        let answer = self
            .student
            .as_ref()
            .map(|student| self.directory.get_or_fetch((), student.active_directory()));
        answer_or_default("student", answer).await
    }
}
