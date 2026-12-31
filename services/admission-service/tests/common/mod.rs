use admission_service::clients::account_provisioning::{
    AccountLookupResult, AccountProvisioningPort, AccountSummary, ProvisionAccountInput,
    ProvisionedAccount,
};
use admission_service::clients::option_lists::{OptionListKey, OptionRef};
use admission_service::clients::reference_lookup::{
    AcademicTimeline, GradeRef, NamedRef, ReferenceLookupPort,
};
use admission_service::clients::region_lookup::{RegionLookupPort, RegionRef};
use admission_service::clients::student_enrollment::{
    EnrollStudentPayload, EnrollStudentResult, StudentEnrollmentPort, StudentNis,
};
use async_trait::async_trait;
use service_kit::error::AppError;
use uuid::Uuid;

pub(crate) struct StubPlatform;

#[async_trait]
impl AccountProvisioningPort for StubPlatform {
    async fn provision(&self, _: &ProvisionAccountInput) -> Result<ProvisionedAccount, AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }
    async fn deprovision(&self, _: Uuid) -> Result<(), AppError> {
        Ok(())
    }
    async fn take_back(&self, _: Uuid) -> Result<(), AppError> {
        Ok(())
    }
    async fn lookup(&self, _: &str) -> Result<AccountLookupResult, AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }
    async fn find_summary(&self, _: Uuid) -> Result<Option<AccountSummary>, AppError> {
        Ok(None)
    }
}

#[async_trait]
impl ReferenceLookupPort for StubPlatform {
    async fn list_academic_years(&self, _: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        Ok(Vec::new())
    }
    async fn first_semester_of(&self, _: Uuid) -> Result<Option<AcademicTimeline>, AppError> {
        Ok(None)
    }
    async fn list_occupations(&self, _: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        Ok(Vec::new())
    }
    async fn list_educations(&self, _: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        Ok(Vec::new())
    }
    async fn list_religions(&self, _: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        Ok(Vec::new())
    }
    async fn active_religions(&self) -> Result<Vec<OptionRef>, AppError> {
        Ok(Vec::new())
    }
    async fn active_grades(&self) -> Result<Vec<GradeRef>, AppError> {
        Ok(Vec::new())
    }
    async fn list_grades(&self, _: &[Uuid]) -> Result<Vec<GradeRef>, AppError> {
        Ok(Vec::new())
    }
    async fn active_options(&self, _: OptionListKey) -> Result<Vec<OptionRef>, AppError> {
        Ok(Vec::new())
    }
    async fn options_by_ids(
        &self,
        _: OptionListKey,
        _: &[Uuid],
    ) -> Result<Vec<OptionRef>, AppError> {
        Ok(Vec::new())
    }
}

#[async_trait]
impl RegionLookupPort for StubPlatform {
    async fn by_codes(&self, _: &[String]) -> Result<Vec<RegionRef>, AppError> {
        Ok(Vec::new())
    }
}

#[async_trait]
impl StudentEnrollmentPort for StubPlatform {
    async fn enroll(
        &self,
        _: &EnrollStudentPayload,
        _: &str,
    ) -> Result<EnrollStudentResult, AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }
    async fn save_nis(&self, _: &[StudentNis], _: &str) -> Result<Vec<Uuid>, AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }
}
