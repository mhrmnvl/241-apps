use std::time::Duration;

use async_trait::async_trait;
use platform_core::cache::TtlCache;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use service_clients::employee::EmployeeClient;
pub use service_clients::employee::EmployeeRef;
use uuid::Uuid;

pub const EMPLOYEE_CACHE_TTL: Duration = Duration::from_secs(600);
pub const EMPLOYEE_CACHE_MAX_ENTRIES: usize = 5_000;

#[async_trait]
pub trait EmployeeLookupPort: Send + Sync {
    async fn find_employee_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn employee_exists(&self, id: Uuid) -> Result<bool, AppError>;
    async fn employees_by_ids(&self, ids: &[Uuid]) -> Result<Vec<EmployeeRef>, AppError>;
}

pub struct HttpEmployeeLookup {
    employee: EmployeeClient,
    employee_ids: TtlCache<Uuid, Option<Uuid>>,
}

impl HttpEmployeeLookup {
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
            employee: EmployeeClient::new(client, base_url),
            employee_ids: TtlCache::new(ttl, max_entries),
        }
    }
}

#[async_trait]
impl EmployeeLookupPort for HttpEmployeeLookup {
    async fn find_employee_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        self.employee_ids
            .get_or_fetch(user_id, self.employee.employee_id_of_user(user_id))
            .await
    }

    async fn employee_exists(&self, id: Uuid) -> Result<bool, AppError> {
        self.employee.employee_exists(id).await
    }

    async fn employees_by_ids(&self, ids: &[Uuid]) -> Result<Vec<EmployeeRef>, AppError> {
        self.employee.employees_by_ids(ids).await
    }
}
