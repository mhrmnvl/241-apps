mod import_models;
mod import_rules;
mod inputs;
mod models;
mod projections;
mod validation;

pub(crate) use import_models::{
    BulkImportEmployeeRowDto, BulkImportEmployeeRowResultDto, BulkImportEmployeesResponseDto,
    BulkImportRowStatus, ExportEmployeesFilter, ResolveBulkImportAction,
    ResolveBulkImportConflictDto, ResolveBulkImportConflictsDto, ResolveBulkImportErrorDto,
    ResolveBulkImportResponseDto,
};
pub(crate) use import_rules::{
    normalize_optional, to_export_row, validate_import_row, validate_resolve_request,
};
pub(crate) use inputs::{
    CreateEmployeeInput, EmployeeIdsInput, ListEmployeesFilter, UpdateEmployeeInput,
    UpdateEmployeeProfileInput, ValidatedCreateEmployee, ValidatedUpdateEmployee,
};
#[expect(
    unused_imports,
    reason = "re-exported for OpenAPI component registration"
)]
pub(crate) use models::EmployeePublicLeadershipDto;
pub(crate) use models::{
    EmployeeAccountStatusDto, EmployeeDirectoryDto, EmployeeDto, EmployeeExistsDto,
    EmployeeIdByUserDto, EmployeeNumbersDto, EmployeeProfileRefDto, EmployeePublicSummaryDto,
    EmployeeRecord, EmployeeRefDto, EmployeeSummaryDto, EmployeeUserDto, NamedTotalDto,
    ProfileResponseDto, PublicSummaryPositionRow, attach_user, user_from_profile,
};
pub(crate) use projections::{build_public_summary, filter_and_sort_employees};
pub(crate) use validation::{
    validate_by_ids, validate_create, validate_update, validate_update_profile,
};
