mod accounting;
mod analytics;
mod billing;
mod collections;

use platform_core::openapi::document;
use utoipa::OpenApi;
use utoipa::openapi::OpenApi as OpenApiDoc;

use crate::clients::academic_lookup::{AcademicYearRef, ClassroomRef, GradeRef, SemesterRef};
use crate::clients::admission_lookup::{AdmissionApplicationRef, AdmissionStatusFilter};
use crate::clients::admission_payments::{
    AdmissionPaymentBankAccountRef, AdmissionPaymentRef, AdmissionPaymentStatus,
};
use crate::clients::identity_lookup::SchoolProfileRef;
use crate::clients::payroll_runs::{
    PayrollRunKind, PayrollRunRef, PayrollRunStatus, PayrollRunTotalsRef,
};
use crate::clients::student_types::{StudentEnrollmentRef, StudentLookupRef, StudentStatusFilter};
use crate::shared::enums::{
    AccountType, BillAdjustmentKind, BillScheduleStatus, BillStatus, BillingCycle,
    BudgetPlanStatus, CashAccountType, CashTransactionStatus, CashierDepositSourceType,
    CashierDepositStatus, CategoryDirection, CategoryScope, DiscountType, DocPrefix,
    FiscalPeriodStatus, FundKind, FundRestriction, JournalSourceType, JournalStatus, NormalBalance,
    PayerKind, PaymentMethod, PaymentStatus, SavingsTxStatus, SavingsTxType,
    TransferConfirmationStatus, TransferStatus,
};

#[derive(OpenApi)]
#[openapi(
    info(title = "241 Finance Service API"),
    components(schemas(
        AccountType,
        NormalBalance,
        FundRestriction,
        FundKind,
        CashAccountType,
        CategoryDirection,
        CategoryScope,
        FiscalPeriodStatus,
        JournalSourceType,
        JournalStatus,
        CashTransactionStatus,
        TransferStatus,
        DocPrefix,
        BillingCycle,
        PayerKind,
        DiscountType,
        BillStatus,
        BillScheduleStatus,
        BillAdjustmentKind,
        PaymentMethod,
        PaymentStatus,
        SavingsTxType,
        SavingsTxStatus,
        BudgetPlanStatus,
        TransferConfirmationStatus,
        CashierDepositStatus,
        CashierDepositSourceType,
        AcademicYearRef,
        SemesterRef,
        GradeRef,
        ClassroomRef,
        AdmissionStatusFilter,
        AdmissionApplicationRef,
        AdmissionPaymentStatus,
        AdmissionPaymentBankAccountRef,
        AdmissionPaymentRef,
        SchoolProfileRef,
        PayrollRunKind,
        PayrollRunStatus,
        PayrollRunTotalsRef,
        PayrollRunRef,
        StudentStatusFilter,
        StudentLookupRef,
        StudentEnrollmentRef,
    ))
)]
pub struct FinanceOpenApi;

pub fn build_openapi_document() -> OpenApiDoc {
    let mut doc = FinanceOpenApi::openapi();
    doc.merge(accounting::AccountingOpenApi::openapi());
    doc.merge(billing::BillingOpenApi::openapi());
    doc.merge(collections::CollectionsOpenApi::openapi());
    doc.merge(analytics::AnalyticsOpenApi::openapi());
    document(doc, env!("CARGO_PKG_VERSION"))
}
