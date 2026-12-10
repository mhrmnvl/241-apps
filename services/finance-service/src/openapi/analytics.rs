use utoipa::OpenApi;

use crate::modules::dashboard::dto::{
    DashboardCashAccountDto, DashboardClassActivityRecapDto, DashboardDailyReceiptsDto,
    DashboardFundDto, DashboardMonthlyPointDto, DashboardResponseDto,
};
use crate::modules::dashboard::http as dash_http;
use crate::modules::references::dto::AcademicYearRefDto;
use crate::modules::references::http as ref_http;
use crate::modules::reports::domain::{ExportFormat, ReportType};
use crate::modules::reports::dto::{
    ActivityReportResponseDto, ArrearsPayerItemDto, ArrearsReportResponseDto,
    ArrearsReportTotalsDto, BalanceSheetReportResponseDto, BalanceSheetTotalsDto, CashFlowItemDto,
    CashFlowReportResponseDto, CashbookEntryDto, CashbookReportResponseDto,
    FundCashbookCategoryBreakdownDto, FundCashbookHeaderDto, FundCashbookReportResponseDto,
    GeneralLedgerAccountDto, GeneralLedgerEntryDto, GeneralLedgerReportResponseDto,
    Isak35AccountRowDto, PayerDirectoryEntryDto, SavingsCardReportResponseDto, SavingsRecapItemDto,
    SavingsRecapReportResponseDto, SavingsRecapTotalsDto, StudentBillsPaymentsSummaryDto,
    StudentBillsReportResponseDto, StudentBillsSummaryDto, StudentLedgerBillDto,
    TriColumnAmountDto, TrialBalanceReportResponseDto, TrialBalanceRowDto,
};
use crate::modules::reports::http::{
    accounting as rep_acc, billing_savings as rep_bs, cash as rep_cash, export as rep_exp,
};

#[derive(OpenApi)]
#[openapi(
    paths(
        dash_http::handle_get_dashboard,
        rep_cash::handle_get_cashbook,
        rep_cash::handle_get_fund_cashbook,
        rep_cash::handle_get_cash_flow,
        rep_acc::handle_get_general_ledger,
        rep_acc::handle_get_trial_balance,
        rep_acc::handle_get_activity,
        rep_acc::handle_get_balance_sheet,
        rep_bs::handle_get_arrears,
        rep_bs::handle_get_student_bills,
        rep_bs::handle_get_savings_recap,
        rep_bs::handle_get_savings_card,
        rep_exp::handle_export_report,
        ref_http::handle_list_academic_years,
        ref_http::handle_list_semesters,
        ref_http::handle_list_grades,
        ref_http::handle_list_classrooms,
        ref_http::handle_list_students,
        ref_http::handle_list_applicants,
    ),
    components(schemas(
        DashboardCashAccountDto,
        DashboardFundDto,
        DashboardMonthlyPointDto,
        DashboardDailyReceiptsDto,
        DashboardClassActivityRecapDto,
        DashboardResponseDto,
        ReportType,
        ExportFormat,
        GeneralLedgerEntryDto,
        GeneralLedgerAccountDto,
        GeneralLedgerReportResponseDto,
        TrialBalanceRowDto,
        TrialBalanceReportResponseDto,
        ArrearsPayerItemDto,
        ArrearsReportTotalsDto,
        ArrearsReportResponseDto,
        CashFlowItemDto,
        CashFlowReportResponseDto,
        CashbookEntryDto,
        CashbookReportResponseDto,
        FundCashbookHeaderDto,
        FundCashbookCategoryBreakdownDto,
        FundCashbookReportResponseDto,
        TriColumnAmountDto,
        Isak35AccountRowDto,
        ActivityReportResponseDto,
        BalanceSheetTotalsDto,
        BalanceSheetReportResponseDto,
        SavingsRecapItemDto,
        SavingsRecapTotalsDto,
        SavingsRecapReportResponseDto,
        SavingsCardReportResponseDto,
        PayerDirectoryEntryDto,
        StudentBillsSummaryDto,
        StudentLedgerBillDto,
        StudentBillsPaymentsSummaryDto,
        StudentBillsReportResponseDto,
        AcademicYearRefDto,
    ))
)]
pub(super) struct AnalyticsOpenApi;
