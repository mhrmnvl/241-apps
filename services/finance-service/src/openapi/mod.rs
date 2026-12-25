mod accounting;
mod analytics;
mod billing;
mod collections;

use platform_core::error::ErrorEnvelope;
use platform_core::health::{HealthInfo, HealthResponse, HealthStatusDetail};
use platform_core::pagination::SortOrder;
use platform_core::response::PaginationMeta;
use utoipa::OpenApi;
use utoipa::openapi::content::ContentBuilder;
use utoipa::openapi::path::{HttpMethod, OperationBuilder, PathItem, PathItemBuilder};
use utoipa::openapi::response::{ResponseBuilder, ResponsesBuilder};
use utoipa::openapi::schema::Ref;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::openapi::{Components, OpenApi as OpenApiDoc, RefOr};

use crate::platform::academic_lookup::{AcademicYearRef, ClassroomRef, GradeRef, SemesterRef};
use crate::platform::admission_lookup::{AdmissionApplicationRef, AdmissionStatusFilter};
use crate::platform::admission_payments::{
    AdmissionPaymentBankAccountRef, AdmissionPaymentRef, AdmissionPaymentStatus,
};
use crate::platform::identity_lookup::SchoolProfileRef;
use crate::platform::payroll_runs::{
    PayrollRunKind, PayrollRunRef, PayrollRunStatus, PayrollRunTotalsRef,
};
use crate::platform::student_types::{
    StudentEnrollmentRef, StudentLookupRef, StudentRef, StudentStatusFilter,
};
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
        ErrorEnvelope,
        PaginationMeta,
        SortOrder,
        HealthResponse,
        HealthInfo,
        HealthStatusDetail,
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
        StudentRef,
        StudentEnrollmentRef,
    ))
)]
pub struct FinanceOpenApi;

fn register_security_schemes(doc: &mut OpenApiDoc) {
    let components = doc.components.get_or_insert_with(Components::new);
    components.add_security_scheme(
        "bearerAuth",
        SecurityScheme::Http(
            HttpBuilder::new()
                .scheme(HttpAuthScheme::Bearer)
                .bearer_format("JWT")
                .build(),
        ),
    );
}

fn health_response(description: &str) -> utoipa::openapi::response::Response {
    ResponseBuilder::new()
        .description(description)
        .content(
            "application/json",
            ContentBuilder::new()
                .schema(Some(RefOr::Ref(Ref::from_schema_name("HealthResponse"))))
                .build(),
        )
        .build()
}

fn health_path_item() -> PathItem {
    let op = OperationBuilder::new()
        .tag("Health")
        .operation_id(Some("health_check"))
        .responses(
            ResponsesBuilder::new()
                .response("200", health_response("Service and database are healthy"))
                .response("503", health_response("Database health check failed"))
                .build(),
        )
        .build();
    PathItemBuilder::new()
        .operation(HttpMethod::Get, op)
        .build()
}

pub fn build_openapi_document() -> OpenApiDoc {
    let mut doc = FinanceOpenApi::openapi();
    register_security_schemes(&mut doc);
    doc.paths
        .paths
        .insert("/health".to_owned(), health_path_item());
    doc.merge(accounting::AccountingOpenApi::openapi());
    doc.merge(billing::BillingOpenApi::openapi());
    doc.merge(collections::CollectionsOpenApi::openapi());
    doc.merge(analytics::AnalyticsOpenApi::openapi());
    env!("CARGO_PKG_VERSION").clone_into(&mut doc.info.version);
    doc
}
