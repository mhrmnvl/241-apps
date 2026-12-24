use utoipa::OpenApi;

use crate::modules::employee_positions::domain::{
    CreateEmployeePositionInput, EmployeePositionDto, UpdateEmployeePositionInput,
};
use crate::modules::employee_positions::http as ep_http;
use crate::modules::employees::BulkImportEmployeesForm;
use crate::modules::employees::domain::{
    BulkImportEmployeeRowDto, BulkImportEmployeeRowResultDto, BulkImportEmployeesResponseDto,
    BulkImportRowStatus, CreateEmployeeInput, EmployeeDirectoryDto, EmployeeDto, EmployeeExistsDto,
    EmployeeIdByUserDto, EmployeeIdsInput, EmployeeNumbersDto, EmployeeOptionDto,
    EmployeeProfileRefDto, EmployeePublicLeadershipDto, EmployeePublicSummaryDto, EmployeeRefDto,
    EmployeeSummaryDto, EmployeeUserDto, NamedTotalDto, OfficialDto, PersonalDto,
    ResolveBulkImportAction, ResolveBulkImportConflictDto, ResolveBulkImportConflictsDto,
    ResolveBulkImportErrorDto, ResolveBulkImportResponseDto, UpdateEmployeeInput,
    UpdateEmployeeProfileInput,
};
use crate::modules::employees::http::{
    crud as emp_crud, import_export as emp_io, internal as emp_internal, me as emp_me,
    officials as emp_officials, options as emp_options,
};
use crate::modules::employment_types::domain::{
    CreateEmploymentTypeInput, EmploymentTypeDto, UpdateEmploymentTypeInput,
};
use crate::modules::employment_types::http as et_http;
use crate::modules::position_categories::domain::{
    CreatePositionCategoryInput, PositionCategoryDto, UpdatePositionCategoryInput,
};
use crate::modules::position_categories::http as pc_http;
use crate::modules::positions::domain::{
    CreatePositionInput, OfficialCode, PositionDto, UpdatePositionInput,
};
use crate::modules::positions::http as pos_http;
use crate::platform::account_provisioning::{AccountProfile, AccountRecord};

#[derive(OpenApi)]
#[openapi(
    paths(
        et_http::handle_list_employment_types,
        et_http::handle_get_employment_type,
        et_http::handle_create_employment_type,
        et_http::handle_update_employment_type,
        et_http::handle_delete_employment_type,
        pc_http::handle_list_position_categories,
        pc_http::handle_get_position_category,
        pc_http::handle_create_position_category,
        pc_http::handle_update_position_category,
        pc_http::handle_delete_position_category,
        pos_http::handle_list_positions,
        pos_http::handle_get_position,
        pos_http::handle_create_position,
        pos_http::handle_update_position,
        pos_http::handle_delete_position,
        ep_http::handle_list_employee_positions,
        ep_http::handle_assign_employee_position,
        ep_http::handle_update_employee_position,
        ep_http::handle_remove_employee_position,
        emp_crud::handle_list_employees,
        emp_options::handle_employee_options,
        emp_officials::handle_officials,
        emp_crud::handle_get_employee,
        emp_crud::handle_create_employee,
        emp_crud::handle_update_employee,
        emp_crud::handle_delete_employee,
        emp_me::handle_get_my_employee,
        emp_me::handle_get_employee_summary,
        emp_me::handle_update_employee_profile,
        emp_me::handle_toggle_employee_active,
        emp_internal::handle_public_summary,
        emp_internal::handle_directory,
        emp_internal::handle_by_ids,
        emp_internal::handle_numbers_by_user,
        emp_internal::handle_by_user,
        emp_internal::handle_exists,
        emp_io::handle_export_employees,
        emp_io::handle_import_template,
        emp_io::handle_bulk_import,
        emp_io::handle_resolve_bulk_import,
    ),
    components(schemas(
        EmploymentTypeDto,
        CreateEmploymentTypeInput,
        UpdateEmploymentTypeInput,
        PositionCategoryDto,
        CreatePositionCategoryInput,
        UpdatePositionCategoryInput,
        PositionDto,
        CreatePositionInput,
        UpdatePositionInput,
        EmployeePositionDto,
        CreateEmployeePositionInput,
        UpdateEmployeePositionInput,
        AccountRecord,
        AccountProfile,
        EmployeeProfileRefDto,
        PersonalDto,
        EmployeeUserDto,
        EmployeeDto,
        NamedTotalDto,
        EmployeeSummaryDto,
        EmployeePublicLeadershipDto,
        EmployeePublicSummaryDto,
        EmployeeOptionDto,
        OfficialDto,
        OfficialCode,
        EmployeeDirectoryDto,
        EmployeeRefDto,
        EmployeeNumbersDto,
        EmployeeIdByUserDto,
        EmployeeExistsDto,
        CreateEmployeeInput,
        UpdateEmployeeInput,
        UpdateEmployeeProfileInput,
        EmployeeIdsInput,
        BulkImportRowStatus,
        BulkImportEmployeeRowDto,
        BulkImportEmployeeRowResultDto,
        BulkImportEmployeesResponseDto,
        ResolveBulkImportAction,
        ResolveBulkImportConflictDto,
        ResolveBulkImportConflictsDto,
        ResolveBulkImportErrorDto,
        ResolveBulkImportResponseDto,
        BulkImportEmployeesForm,
    ))
)]
pub(super) struct EmployeesOpenApi;
