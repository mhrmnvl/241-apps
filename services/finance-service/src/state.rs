use std::sync::Arc;
use std::time::Duration;

use jiff::tz::TimeZone;
use platform_core::audit_log::AuditLogClient;
use platform_core::auth::HasIdentityPort;
use platform_core::identity::IdentityPort;
use platform_core::storage::ObjectStoragePort;
use sqlx::PgPool;

use crate::clients::academic_lookup::AcademicLookupPort;
use crate::clients::admission_lookup::AdmissionLookupPort;
use crate::clients::admission_payments::AdmissionPaymentsPort;
use crate::clients::identity_lookup::IdentityLookupPort;
use crate::clients::payroll_runs::PayrollRunsPort;
use crate::clients::student_lookup::StudentLookupPort;

#[derive(Clone)]
pub struct FinanceState {
    pub pool: PgPool,
    pub tz: TimeZone,
    pub bulk_request_timeout: Duration,
    pub identity: Arc<dyn IdentityPort>,
    pub audit_log: Arc<dyn AuditLogClient>,
    pub storage: Arc<dyn ObjectStoragePort>,
    pub academic_lookup: Arc<dyn AcademicLookupPort>,
    pub student_lookup: Arc<dyn StudentLookupPort>,
    pub identity_lookup: Arc<dyn IdentityLookupPort>,
    pub payroll_runs: Arc<dyn PayrollRunsPort>,
    pub admission_lookup: Arc<dyn AdmissionLookupPort>,
    pub admission_payments: Arc<dyn AdmissionPaymentsPort>,
}

impl HasIdentityPort for FinanceState {
    fn identity_port(&self) -> Arc<dyn IdentityPort> {
        Arc::clone(&self.identity)
    }
}
