use utoipa::OpenApi;

use crate::modules::budgets::dto::{
    BudgetLineDto, BudgetLineInputDto, BudgetPlanDto, BudgetRealizationDto,
    BudgetRealizationLineDto, BudgetRealizationTotalsDto, CreateBudgetPlanRequest,
    UpdateBudgetPlanRequest,
};
use crate::modules::budgets::http::{plans as bud_plans, realization as bud_real};
use crate::modules::cashier_deposits::dto::{
    CashierDepositDetailDto, CashierDepositDto, CashierDepositItemDto,
    CashierDepositSourceItemRequest, CreateCashierDepositRequest, RejectCashierDepositRequest,
    UnremittedCashReceiptDto, UpdateCashierDepositRequest,
};
use crate::modules::cashier_deposits::http::{read as dep_read, write as dep_write};
use crate::modules::integrations::dto::{
    AdmissionPaymentIntegrationItemDto, PayrollRunIntegrationItemDto, PostAdmissionPaymentsRequest,
    PostAdmissionPaymentsResponseDto, PostPayrollRunAllocationRequest, PostPayrollRunRequest,
    PostPayrollRunResponseDto,
};
use crate::modules::integrations::http as int_http;
use crate::modules::me_finance::dto::{
    MeFinanceSummaryDto, MeSavingsListResponse, MeSavingsMetaDto,
};
use crate::modules::me_finance::http as me_http;
use crate::modules::transfer_confirmations::dto::{
    ApproveTransferConfirmationRequest, CreateMeTransferConfirmationForm, MeBankAccountDto,
    RejectTransferConfirmationRequest, TransferConfirmationDto, TransferConfirmationItemDto,
    TransferConfirmationItemInputDto, TransferConfirmationProofFileDto,
};
use crate::modules::transfer_confirmations::http::{admin as tc_admin, me as tc_me};

#[derive(OpenApi)]
#[openapi(
    paths(
        tc_admin::handle_list_transfer_confirmations,
        tc_admin::handle_download_transfer_confirmation_proof,
        tc_admin::handle_approve_transfer_confirmation,
        tc_admin::handle_reject_transfer_confirmation,
        tc_me::handle_list_bank_accounts,
        tc_me::handle_list_me_transfer_confirmations,
        tc_me::handle_create_me_transfer_confirmation,
        tc_me::handle_download_me_transfer_confirmation_proof,
        dep_read::handle_list_unremitted_cash_receipts,
        dep_read::handle_list_cashier_deposits,
        dep_read::handle_get_cashier_deposit,
        dep_write::handle_create_cashier_deposit,
        dep_write::handle_update_cashier_deposit,
        dep_write::handle_submit_cashier_deposit,
        dep_write::handle_receive_cashier_deposit,
        dep_write::handle_reject_cashier_deposit,
        me_http::handle_me_finance_summary,
        me_http::handle_list_me_bills,
        me_http::handle_list_me_payments,
        me_http::handle_get_me_payment_receipt,
        me_http::handle_get_me_savings,
        bud_plans::handle_list_budget_plans,
        bud_plans::handle_get_budget_plan,
        bud_plans::handle_create_budget_plan,
        bud_plans::handle_update_budget_plan,
        bud_plans::handle_approve_budget_plan,
        bud_plans::handle_revise_budget_plan,
        bud_real::handle_get_budget_realization,
        bud_real::handle_export_budget_realization,
        int_http::handle_list_admission_payments,
        int_http::handle_post_admission_payments,
        int_http::handle_list_payroll_runs,
        int_http::handle_post_payroll_run,
    ),
    components(schemas(
        TransferConfirmationItemInputDto,
        CreateMeTransferConfirmationForm,
        ApproveTransferConfirmationRequest,
        RejectTransferConfirmationRequest,
        MeBankAccountDto,
        TransferConfirmationProofFileDto,
        TransferConfirmationItemDto,
        TransferConfirmationDto,
        CashierDepositSourceItemRequest,
        CreateCashierDepositRequest,
        UpdateCashierDepositRequest,
        RejectCashierDepositRequest,
        UnremittedCashReceiptDto,
        CashierDepositItemDto,
        CashierDepositDto,
        CashierDepositDetailDto,
        MeFinanceSummaryDto,
        MeSavingsMetaDto,
        MeSavingsListResponse,
        BudgetLineInputDto,
        CreateBudgetPlanRequest,
        UpdateBudgetPlanRequest,
        BudgetLineDto,
        BudgetPlanDto,
        BudgetRealizationLineDto,
        BudgetRealizationTotalsDto,
        BudgetRealizationDto,
        PostAdmissionPaymentsRequest,
        PostPayrollRunAllocationRequest,
        PostPayrollRunRequest,
        AdmissionPaymentIntegrationItemDto,
        PostAdmissionPaymentsResponseDto,
        PayrollRunIntegrationItemDto,
        PostPayrollRunResponseDto,
    ))
)]
pub(super) struct CollectionsOpenApi;
