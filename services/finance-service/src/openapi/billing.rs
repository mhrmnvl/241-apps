use utoipa::OpenApi;

use crate::modules::bills::dto::{
    AdjustBillRequest, BillAdjustmentDto, BillItemDto, BillSortBy, BulkSppRequest, BulkSppResponse,
    IssueBillRequest, StudentBillDto, VoidBillRequest,
};
use crate::modules::bills::http::{crud as bill_crud, workflow as bill_wf};
use crate::modules::fee_configs::dto::{
    CreateFeePackageRequest, CreateFeeTypeRequest, CreateStudentFeeConcessionRequest,
    FeePackageDto, FeePackageItemDto, FeePackageItemInput, FeeTypeDto, StudentFeeConcessionDto,
    UpdateFeePackageRequest, UpdateFeeTypeRequest, UpdateStudentFeeConcessionRequest,
};
use crate::modules::fee_configs::http::{
    concessions as fc_conc, packages as fc_pkg, types as fc_types,
};
use crate::modules::payments::dto::{
    CreatePaymentRequest, PaymentAllocationRequest, PaymentProofFileDto, PaymentReceiptBillDto,
    PaymentReceiptDto, PaymentReceiptItemDto, PaymentSortBy, StudentPaymentAllocationDto,
    StudentPaymentDto, UploadPaymentProofForm, VoidPaymentRequest,
};
use crate::modules::payments::http::{crud as pay_crud, proof as pay_proof, workflow as pay_wf};
use crate::modules::savings::dto::{
    DepositSavingsRequest, SavingsAccountSortBy, SavingsTxSortBy, StudentSavingsAccountDto,
    StudentSavingsAccountListMetaDto, StudentSavingsAccountListResponse,
    StudentSavingsTransactionDto, StudentSavingsTransactionListResponse,
    StudentSavingsTransactionsMetaDto, VoidSavingsTransactionRequest, WithdrawSavingsRequest,
};
use crate::modules::savings::http as sav_http;

#[derive(OpenApi)]
#[openapi(
    paths(
        fc_types::handle_list_fee_types,
        fc_types::handle_create_fee_type,
        fc_types::handle_update_fee_type,
        fc_pkg::handle_list_fee_packages,
        fc_pkg::handle_create_fee_package,
        fc_pkg::handle_update_fee_package,
        fc_conc::handle_list_concessions,
        fc_conc::handle_create_concession,
        fc_conc::handle_update_concession,
        bill_crud::handle_list_bills,
        bill_crud::handle_get_bill,
        bill_crud::handle_issue_bill,
        bill_crud::handle_bulk_spp,
        bill_wf::handle_adjust_bill,
        bill_wf::handle_void_bill,
        pay_crud::handle_list_payments,
        pay_crud::handle_get_payment,
        pay_crud::handle_get_payment_receipt,
        pay_crud::handle_create_payment,
        pay_wf::handle_void_payment,
        pay_proof::handle_download_payment_proof,
        pay_proof::handle_upload_payment_proof,
        sav_http::handle_list_savings_accounts,
        sav_http::handle_list_savings_transactions,
        sav_http::handle_deposit_savings,
        sav_http::handle_withdraw_savings,
        sav_http::handle_void_savings_transaction,
    ),
    components(schemas(
        CreateFeeTypeRequest,
        UpdateFeeTypeRequest,
        FeeTypeDto,
        FeePackageItemInput,
        CreateFeePackageRequest,
        UpdateFeePackageRequest,
        FeePackageItemDto,
        FeePackageDto,
        CreateStudentFeeConcessionRequest,
        UpdateStudentFeeConcessionRequest,
        StudentFeeConcessionDto,
        BillSortBy,
        IssueBillRequest,
        BulkSppRequest,
        AdjustBillRequest,
        VoidBillRequest,
        BillItemDto,
        BillAdjustmentDto,
        StudentBillDto,
        BulkSppResponse,
        PaymentSortBy,
        PaymentAllocationRequest,
        CreatePaymentRequest,
        VoidPaymentRequest,
        UploadPaymentProofForm,
        PaymentProofFileDto,
        StudentPaymentAllocationDto,
        StudentPaymentDto,
        PaymentReceiptItemDto,
        PaymentReceiptBillDto,
        PaymentReceiptDto,
        SavingsAccountSortBy,
        SavingsTxSortBy,
        DepositSavingsRequest,
        WithdrawSavingsRequest,
        VoidSavingsTransactionRequest,
        StudentSavingsAccountDto,
        StudentSavingsAccountListMetaDto,
        StudentSavingsAccountListResponse,
        StudentSavingsTransactionDto,
        StudentSavingsTransactionsMetaDto,
        StudentSavingsTransactionListResponse,
    ))
)]
pub(super) struct BillingOpenApi;
