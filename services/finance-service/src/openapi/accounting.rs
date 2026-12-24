use utoipa::OpenApi;

use crate::modules::accounts::dto::{
    AccountDto, CreateAccountRequest, SetAccountStatusRequest, UpdateAccountRequest,
};
use crate::modules::accounts::http as acc_http;
use crate::modules::cash_accounts::dto::{
    CashAccountDto, CreateCashAccountRequest, SetCashAccountStatusRequest, UpdateCashAccountRequest,
};
use crate::modules::cash_accounts::http as cash_acc_http;
use crate::modules::cash_transactions::dto::{
    ApproveCashTransactionRequest, CashTransactionDto, CashTransactionSortBy,
    CreateCashTransactionRequest, FinanceProofFileDto, RejectCashTransactionRequest,
    UpdateCashTransactionRequest, UploadProofForm, VoidCashTransactionRequest,
};
use crate::modules::cash_transactions::http::{
    crud as ct_crud, proof as ct_proof, workflow as ct_wf,
};
use crate::modules::fiscal_periods::dto::{FiscalPeriodDto, ReopenFiscalPeriodRequest};
use crate::modules::fiscal_periods::http as fp_http;
use crate::modules::funds::dto::{
    CreateCategoryRequest, CreateFundRequest, FundDto, SetCategoryStatusRequest,
    SetFundStatusRequest, TransactionCategoryDto, UpdateCategoryRequest, UpdateFundRequest,
};
use crate::modules::funds::http::{categories as cat_http, funds as fund_http};
use crate::modules::journals::dto::{
    JournalEntryDto, JournalLineDto, JournalSortBy, ManualJournalLineRequest,
    OpeningBalanceLineRequest, PostManualJournalRequest, PostOpeningBalanceRequest,
    ReverseJournalRequest,
};
use crate::modules::journals::http::handlers as jr_http;
use crate::modules::transfers::dto::{
    CashTransferDto, CreateCashTransferRequest, CreateFundTransferRequest, FundTransferDto,
    TransferSortBy, VoidTransferRequest,
};
use crate::modules::transfers::http::{cash as tr_cash, fund as tr_fund};

#[derive(OpenApi)]
#[openapi(
    paths(
        acc_http::handle_list_accounts,
        acc_http::handle_create_account,
        acc_http::handle_update_account,
        acc_http::handle_set_account_status,
        acc_http::handle_delete_account,
        cash_acc_http::handle_list_cash_accounts,
        cash_acc_http::handle_create_cash_account,
        cash_acc_http::handle_update_cash_account,
        cash_acc_http::handle_set_cash_account_status,
        fund_http::handle_list_funds,
        fund_http::handle_create_fund,
        fund_http::handle_update_fund,
        fund_http::handle_set_fund_status,
        fund_http::handle_delete_fund,
        cat_http::handle_list_all_categories,
        cat_http::handle_list_categories,
        cat_http::handle_create_category,
        cat_http::handle_update_category,
        cat_http::handle_set_category_status,
        fp_http::handle_list_fiscal_periods,
        fp_http::handle_close_fiscal_period,
        fp_http::handle_reopen_fiscal_period,
        jr_http::handle_list_journals,
        jr_http::handle_get_journal,
        jr_http::handle_post_manual_journal,
        jr_http::handle_post_opening_balance,
        jr_http::handle_reverse_journal,
        ct_crud::handle_list_cash_transactions,
        ct_crud::handle_get_cash_transaction,
        ct_crud::handle_create_cash_transaction,
        ct_crud::handle_update_cash_transaction,
        ct_wf::handle_submit_cash_transaction,
        ct_wf::handle_approve_cash_transaction,
        ct_wf::handle_reject_cash_transaction,
        ct_wf::handle_void_cash_transaction,
        ct_proof::handle_download_cash_transaction_proof,
        ct_proof::handle_upload_cash_transaction_proof,
        tr_cash::handle_list_cash_transfers,
        tr_cash::handle_create_cash_transfer,
        tr_cash::handle_void_cash_transfer,
        tr_fund::handle_list_fund_transfers,
        tr_fund::handle_create_fund_transfer,
        tr_fund::handle_void_fund_transfer,
    ),
    components(schemas(
        CreateAccountRequest,
        UpdateAccountRequest,
        SetAccountStatusRequest,
        AccountDto,
        CreateCashAccountRequest,
        UpdateCashAccountRequest,
        SetCashAccountStatusRequest,
        CashAccountDto,
        CreateFundRequest,
        UpdateFundRequest,
        SetFundStatusRequest,
        FundDto,
        CreateCategoryRequest,
        UpdateCategoryRequest,
        SetCategoryStatusRequest,
        TransactionCategoryDto,
        ReopenFiscalPeriodRequest,
        FiscalPeriodDto,
        JournalSortBy,
        ManualJournalLineRequest,
        PostManualJournalRequest,
        OpeningBalanceLineRequest,
        PostOpeningBalanceRequest,
        ReverseJournalRequest,
        JournalLineDto,
        JournalEntryDto,
        CashTransactionSortBy,
        CreateCashTransactionRequest,
        UpdateCashTransactionRequest,
        ApproveCashTransactionRequest,
        RejectCashTransactionRequest,
        VoidCashTransactionRequest,
        UploadProofForm,
        FinanceProofFileDto,
        CashTransactionDto,
        TransferSortBy,
        CreateCashTransferRequest,
        CreateFundTransferRequest,
        VoidTransferRequest,
        CashTransferDto,
        FundTransferDto,
    ))
)]
pub(super) struct AccountingOpenApi;
