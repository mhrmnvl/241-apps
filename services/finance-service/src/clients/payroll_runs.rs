use async_trait::async_trait;
pub use service_clients::employee::{
    EmployeeClient as HttpPayrollRuns, PayrollRunKind, PayrollRunRef, PayrollRunStatus,
    PayrollRunTotalsRef, PayrollRunsQuery,
};
use service_kit::error::AppError;

#[async_trait]
pub trait PayrollRunsPort: Send + Sync {
    async fn list_runs(&self, query: &PayrollRunsQuery) -> Result<Vec<PayrollRunRef>, AppError>;
}

#[async_trait]
impl PayrollRunsPort for HttpPayrollRuns {
    async fn list_runs(&self, query: &PayrollRunsQuery) -> Result<Vec<PayrollRunRef>, AppError> {
        self.payroll_runs(query).await
    }
}
