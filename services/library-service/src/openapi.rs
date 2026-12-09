use utoipa::OpenApi;

use crate::modules::catalog::domain::{
    AcquisitionSource, BookCategory, BookCopy, BookTitle, CopyCondition, CopyStatus, TitleSortBy,
};
use crate::modules::catalog::{
    CreateCategoryInput, CreateCopyInput, CreateTitleInput, UpdateCategoryInput, UpdateCopyInput,
    UpdateTitleInput,
};
use crate::modules::circulation::domain::{
    BookLoan, FineReason, FineStatus, LoanFine, LoanSettlement, LoanSortBy, LoanStatus,
    ReturnCondition,
};
use crate::modules::circulation::{
    BorrowCopyInput, MarkLostInput, ReturnByCodeInput, ReturnLoanInput, WaiveFineInput,
};
use crate::modules::clearance::domain::{
    BorrowerClearance, ClassroomClearanceReport, ClassroomStudentClearance, ClearanceStatus,
};
use crate::modules::clearance::http::BatchClearanceInput;
use crate::modules::dashboard::http::{DashboardDto, TopBorrowedTitle};
use crate::modules::policy::domain::{BorrowerType, LibraryPolicy, UpdatePolicyInput};
use crate::modules::references::http::BorrowerSearchItem;
use crate::platform::academic_lookup::{ClassroomRef, SemesterRef};
use platform_core::error::ErrorEnvelope;
use platform_core::health::{HealthInfo, HealthResponse, HealthStatusDetail};
use platform_core::pagination::SortOrder;
use platform_core::response::PaginationMeta;

#[derive(OpenApi)]
#[openapi(
    info(title = "241 Library Service API"),
    paths(
        crate::modules::catalog::http::category_handlers::handle_list_categories,
        crate::modules::catalog::http::category_handlers::handle_create_category,
        crate::modules::catalog::http::category_handlers::handle_update_category,
        crate::modules::catalog::http::category_handlers::handle_delete_category,
        crate::modules::catalog::http::title_handlers::handle_list_titles,
        crate::modules::catalog::http::title_handlers::handle_get_title,
        crate::modules::catalog::http::title_handlers::handle_create_title,
        crate::modules::catalog::http::title_handlers::handle_update_title,
        crate::modules::catalog::http::title_handlers::handle_delete_title,
        crate::modules::catalog::http::copy_handlers::handle_list_copies,
        crate::modules::catalog::http::copy_handlers::handle_create_copy,
        crate::modules::catalog::http::copy_handlers::handle_find_copy_by_code,
        crate::modules::catalog::http::copy_handlers::handle_update_copy,
        crate::modules::catalog::http::copy_handlers::handle_delete_copy,
        crate::modules::policy::http::handle_list_policies,
        crate::modules::policy::http::handle_update_policy,
        crate::modules::circulation::http::loan_read_handlers::handle_list_loans,
        crate::modules::circulation::http::loan_read_handlers::handle_get_loan,
        crate::modules::circulation::http::loan_action_handlers::handle_borrow,
        crate::modules::circulation::http::loan_action_handlers::handle_return,
        crate::modules::circulation::http::loan_action_handlers::handle_return_by_code,
        crate::modules::circulation::http::loan_action_handlers::handle_renew,
        crate::modules::circulation::http::loan_action_handlers::handle_mark_lost,
        crate::modules::circulation::http::fine_handlers::handle_list_fines,
        crate::modules::circulation::http::fine_handlers::handle_pay_fine,
        crate::modules::circulation::http::fine_handlers::handle_waive_fine,
        crate::modules::clearance::http::handle_borrower_clearance,
        crate::modules::clearance::http::handle_classroom_clearance,
        crate::modules::clearance::http::handle_internal_batch_clearance,
        crate::modules::references::http::handle_search_borrowers,
        crate::modules::references::http::handle_list_semesters,
        crate::modules::references::http::handle_list_classrooms,
        crate::modules::me_library::http::handle_my_loans,
        crate::modules::me_library::http::handle_my_fines,
        crate::modules::dashboard::http::handle_dashboard,
    ),
    components(schemas(
        ErrorEnvelope,
        PaginationMeta,
        SortOrder,
        HealthResponse,
        HealthInfo,
        HealthStatusDetail,
        BorrowerType,
        LibraryPolicy,
        UpdatePolicyInput,
        BookCategory,
        CreateCategoryInput,
        UpdateCategoryInput,
        BookTitle,
        CreateTitleInput,
        UpdateTitleInput,
        TitleSortBy,
        BookCopy,
        CopyCondition,
        CopyStatus,
        AcquisitionSource,
        CreateCopyInput,
        UpdateCopyInput,
        BookLoan,
        LoanStatus,
        LoanSortBy,
        ReturnCondition,
        LoanFine,
        FineReason,
        FineStatus,
        LoanSettlement,
        BorrowCopyInput,
        ReturnLoanInput,
        ReturnByCodeInput,
        MarkLostInput,
        WaiveFineInput,
        ClearanceStatus,
        BorrowerClearance,
        ClassroomStudentClearance,
        ClassroomClearanceReport,
        BatchClearanceInput,
        BorrowerSearchItem,
        SemesterRef,
        ClassroomRef,
        DashboardDto,
        TopBorrowedTitle,
    ))
)]
pub struct LibraryOpenApi;

pub fn build_openapi_document() -> utoipa::openapi::OpenApi {
    let mut doc = LibraryOpenApi::openapi();
    env!("CARGO_PKG_VERSION").clone_into(&mut doc.info.version);
    doc
}
