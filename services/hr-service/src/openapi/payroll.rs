use utoipa::OpenApi;

use crate::modules::payroll::assignments::{
    CreateSalaryAssignmentInput, SalaryAssignmentComponentDto, SalaryAssignmentDto,
    SalaryAssignmentHolderDto, http as assign_http,
};
use crate::modules::payroll::components::{
    CreateSalaryComponentInput, SalaryComponentDto, UpdateSalaryComponentInput, http as comp_http,
};
use crate::modules::payroll::domain::{
    AttendanceDriver, PayrollRunKind, PayrollRunStatus, PayslipAttendance, PayslipNetChange,
    PreviousDraftComparison, SalaryComponentType,
};
use crate::modules::payroll::error::PayrollUnprocessableEnvelope;
use crate::modules::payroll::payslips::{
    LatestPayslipPeriodDto, PayslipDetailDto, PayslipEmployeeDto, PayslipLineDto, PayslipRunRefDto,
    PayslipSummaryDto, http as slip_http,
};
use crate::modules::payroll::runs::http::{
    handlers as run_handlers, internal as run_internal, lifecycle as run_lifecycle,
};
use crate::modules::payroll::runs::{
    CreatePayrollRunInput, PayrollActorDto, PayrollRunDto, PayrollRunTotalsDto,
    RecalculatedPayrollRunDto,
};

#[derive(OpenApi)]
#[openapi(
    paths(
        comp_http::handle_list_components,
        comp_http::handle_create_component,
        comp_http::handle_update_component,
        comp_http::handle_delete_component,
        assign_http::handle_list_assignments,
        assign_http::handle_list_user_assignments,
        assign_http::handle_create_assignment,
        assign_http::handle_delete_assignment,
        run_handlers::handle_list_runs,
        run_handlers::handle_get_run,
        run_handlers::handle_create_run,
        run_lifecycle::handle_recalculate_run,
        run_lifecycle::handle_submit_run,
        run_lifecycle::handle_approve_run,
        run_internal::handle_internal_list_runs,
        slip_http::handle_my_payslip,
        slip_http::handle_my_latest_period,
        slip_http::handle_get_payslip,
        slip_http::handle_list_run_payslips,
    ),
    components(schemas(
        SalaryComponentType,
        AttendanceDriver,
        PayrollRunStatus,
        PayrollRunKind,
        PayslipAttendance,
        PayslipNetChange,
        PreviousDraftComparison,
        PayrollUnprocessableEnvelope,
        SalaryComponentDto,
        CreateSalaryComponentInput,
        UpdateSalaryComponentInput,
        SalaryAssignmentComponentDto,
        SalaryAssignmentHolderDto,
        SalaryAssignmentDto,
        CreateSalaryAssignmentInput,
        PayrollActorDto,
        PayrollRunTotalsDto,
        PayrollRunDto,
        RecalculatedPayrollRunDto,
        CreatePayrollRunInput,
        PayslipLineDto,
        PayslipRunRefDto,
        PayslipEmployeeDto,
        PayslipDetailDto,
        PayslipSummaryDto,
        LatestPayslipPeriodDto,
    ))
)]
pub(super) struct PayrollOpenApi;
