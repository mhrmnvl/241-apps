use std::time::Duration;

use async_trait::async_trait;
use platform_core::cache::TtlCache;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
pub use service_clients::hr::EmployeeRef;
use service_clients::hr::HrClient;
use uuid::Uuid;

pub const EMPLOYEE_CACHE_TTL: Duration = Duration::from_secs(600);
pub const EMPLOYEE_CACHE_MAX_ENTRIES: usize = 5_000;

#[async_trait]
pub trait HrLookupPort: Send + Sync {
    async fn find_employee_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn employee_exists(&self, id: Uuid) -> Result<bool, AppError>;
    async fn employees_by_ids(&self, ids: &[Uuid]) -> Result<Vec<EmployeeRef>, AppError>;
}

pub struct HttpHrLookup {
    hr: HrClient,
    employee_ids: TtlCache<Uuid, Option<Uuid>>,
}

impl HttpHrLookup {
    pub fn new(client: ServiceClient, base_url: String) -> Self {
        Self::with_cache(
            client,
            base_url,
            EMPLOYEE_CACHE_TTL,
            EMPLOYEE_CACHE_MAX_ENTRIES,
        )
    }

    pub fn with_cache(
        client: ServiceClient,
        base_url: String,
        ttl: Duration,
        max_entries: usize,
    ) -> Self {
        Self {
            hr: HrClient::new(client, base_url),
            employee_ids: TtlCache::new(ttl, max_entries),
        }
    }
}

#[async_trait]
impl HrLookupPort for HttpHrLookup {
    async fn find_employee_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        self.employee_ids
            .get_or_fetch(user_id, self.hr.employee_id_of_user(user_id))
            .await
    }

    async fn employee_exists(&self, id: Uuid) -> Result<bool, AppError> {
        self.hr.employee_exists(id).await
    }

    async fn employees_by_ids(&self, ids: &[Uuid]) -> Result<Vec<EmployeeRef>, AppError> {
        self.hr.employees_by_ids(ids).await
    }
}
