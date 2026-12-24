use utoipa::OpenApi;

use crate::modules::leave::domain::{LeaveRequestStatus, LeaveTreatment};
use crate::modules::leave::http::balances as leave_balances;
use crate::modules::leave::http::dto::{
    CreateLeaveRequestInput, CreateLeaveTypeInput, CreateStudentAbsenceInput, LeaveActorDto,
    LeaveBalanceDto, LeaveRequestDto, LeaveRequestTypeSummaryDto, LeaveTypeDto,
    RejectLeaveRequestInput, UpdateLeaveTypeInput,
};
use crate::modules::leave::http::requests as leave_requests;
use crate::modules::leave::http::types as leave_types;
use crate::modules::work_patterns::http::assignments_holidays as wp_assign_http;
use crate::modules::work_patterns::http::dto::{
    BulkNonWorkingDayItemInput, BulkNonWorkingDaysInput, CreateWorkPatternAssignmentInput,
    CreateWorkPatternInput, HolidayDto, NonWorkingDayDto, NonWorkingDayImportDto,
    ReplaceWorkPatternDaysInput, UpdateNonWorkingDayInput, UpdateWorkPatternInput,
    WorkPatternAssignmentDto, WorkPatternAssignmentHolderDto, WorkPatternDayDto,
    WorkPatternDayInput, WorkPatternDto, WorkPatternWithDaysDto,
};
use crate::modules::work_patterns::http::patterns as wp_http;

#[derive(OpenApi)]
#[openapi(
    paths(
        wp_http::handle_list_patterns,
        wp_http::handle_create_pattern,
        wp_http::handle_update_pattern,
        wp_http::handle_delete_pattern,
        wp_http::handle_replace_pattern_days,
        wp_assign_http::handle_list_assignments,
        wp_assign_http::handle_assign_pattern,
        wp_assign_http::handle_list_non_working_days,
        wp_assign_http::handle_bulk_non_working_days,
        wp_assign_http::handle_update_non_working_day,
        wp_assign_http::handle_delete_non_working_day,
        leave_types::handle_list_leave_types,
        leave_types::handle_create_leave_type,
        leave_types::handle_update_leave_type,
        leave_types::handle_delete_leave_type,
        leave_requests::handle_list_leave_requests,
        leave_requests::handle_get_my_leave_requests,
        leave_requests::handle_submit_leave_request,
        leave_requests::handle_approve_leave_request,
        leave_requests::handle_reject_leave_request,
        leave_requests::handle_withdraw_leave_request,
        leave_balances::handle_record_student_absence,
        leave_balances::handle_get_my_leave_balances,
        leave_balances::handle_get_user_leave_balances,
    ),
    components(schemas(
        WorkPatternDto,
        WorkPatternDayDto,
        WorkPatternWithDaysDto,
        CreateWorkPatternInput,
        UpdateWorkPatternInput,
        WorkPatternDayInput,
        ReplaceWorkPatternDaysInput,
        WorkPatternAssignmentHolderDto,
        WorkPatternAssignmentDto,
        CreateWorkPatternAssignmentInput,
        HolidayDto,
        NonWorkingDayDto,
        NonWorkingDayImportDto,
        BulkNonWorkingDayItemInput,
        BulkNonWorkingDaysInput,
        UpdateNonWorkingDayInput,
        LeaveTreatment,
        LeaveRequestStatus,
        LeaveTypeDto,
        CreateLeaveTypeInput,
        UpdateLeaveTypeInput,
        LeaveActorDto,
        LeaveRequestTypeSummaryDto,
        LeaveRequestDto,
        CreateLeaveRequestInput,
        RejectLeaveRequestInput,
        CreateStudentAbsenceInput,
        LeaveBalanceDto,
    ))
)]
pub(super) struct PatternsLeaveOpenApi;
