use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::bills::domain::BillIssuanceItemDraft;
use crate::modules::bills::dto::IssueBillRequest;
use crate::modules::fee_configs::{find_fee_type_by_id, find_fee_types_by_ids, find_package_by_id};
use crate::shared::enums::PayerKind;
use crate::shared::money::assert_positive_rupiah;
use crate::state::FinanceState;

pub(super) struct ResolvedPayer {
    pub payer_name_snapshot: String,
    pub payer_code_snapshot: String,
    pub admission_application_id: Option<Uuid>,
    pub student_id: Option<Uuid>,
}

pub(super) struct ResolvedBillItems {
    pub items: Vec<BillIssuanceItemDraft>,
    pub fee_package_id: Option<Uuid>,
    pub max_installment_semesters: Option<i32>,
}

pub(super) async fn resolve_payer(
    state: &FinanceState,
    payer_kind: PayerKind,
    payer_user_id: Uuid,
) -> Result<ResolvedPayer, AppError> {
    match payer_kind {
        PayerKind::Student => resolve_student_payer(state, payer_user_id).await,
        PayerKind::Applicant => resolve_applicant_payer(state, payer_user_id).await,
    }
}

async fn resolve_student_payer(
    state: &FinanceState,
    payer_user_id: Uuid,
) -> Result<ResolvedPayer, AppError> {
    let student_id = state
        .student_lookup
        .find_student_id_by_user_id(payer_user_id)
        .await?
        .ok_or_else(|| AppError::not_found("Santri tidak ditemukan untuk payerUserId"))?;
    let students = state.student_lookup.list_by_ids(&[student_id]).await?;
    let student = students
        .into_iter()
        .next()
        .ok_or_else(|| AppError::not_found("Santri tidak ditemukan untuk payerUserId"))?;
    let name = student
        .full_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&student.nis)
        .to_owned();
    Ok(ResolvedPayer {
        student_id: Some(student.id),
        admission_application_id: None,
        payer_code_snapshot: student.nis,
        payer_name_snapshot: name,
    })
}

async fn resolve_applicant_payer(
    state: &FinanceState,
    payer_user_id: Uuid,
) -> Result<ResolvedPayer, AppError> {
    let apps = state
        .admission_lookup
        .find_by_user_ids(&[payer_user_id])
        .await?;
    let app = apps
        .into_iter()
        .next()
        .ok_or_else(|| AppError::not_found("Pendaftar PPDB tidak ditemukan untuk payerUserId"))?;
    let trimmed = app.full_name.trim();
    let name = if trimmed.is_empty() {
        app.registration_number.clone()
    } else {
        trimmed.to_owned()
    };
    Ok(ResolvedPayer {
        student_id: None,
        admission_application_id: Some(app.id),
        payer_code_snapshot: app.registration_number,
        payer_name_snapshot: name,
    })
}

pub(super) async fn resolve_bill_items_tx(
    tx: &mut Transaction<'_, Postgres>,
    req: &IssueBillRequest,
    period_year: Option<i32>,
    period_month: Option<i32>,
) -> Result<ResolvedBillItems, AppError> {
    if let Some(ft_id) = req.fee_type_id {
        return resolve_single_fee_type_tx(tx, ft_id, req.amount, period_year, period_month).await;
    }
    let pkg_id = req
        .fee_package_id
        .ok_or_else(|| AppError::bad_request("feePackageId wajib diisi"))?;
    resolve_package_items_tx(tx, pkg_id).await
}

async fn resolve_single_fee_type_tx(
    tx: &mut Transaction<'_, Postgres>,
    fee_type_id: Uuid,
    override_amount: Option<i64>,
    period_year: Option<i32>,
    period_month: Option<i32>,
) -> Result<ResolvedBillItems, AppError> {
    let ft = find_fee_type_by_id(&mut **tx, fee_type_id)
        .await?
        .ok_or_else(|| AppError::not_found("Jenis biaya tidak ditemukan"))?;
    if !ft.is_active {
        return Err(AppError::bad_request_code(
            "INVALID_FEE_CONFIGURATION",
            format!("Jenis biaya {} sedang tidak aktif", ft.code),
        ));
    }
    let amount = assert_positive_rupiah(override_amount.unwrap_or(ft.default_amount), "amount")?;
    let description = match (period_year, period_month) {
        (Some(y), Some(m)) => format!("{} ({m:02}/{y})", ft.name),
        _ => ft.name,
    };
    Ok(ResolvedBillItems {
        fee_package_id: None,
        max_installment_semesters: None,
        items: vec![BillIssuanceItemDraft {
            fee_type_id: ft.id,
            fund_id: ft.fund_id,
            category_id: ft.category_id,
            receivable_coa_id: ft.receivable_coa_id,
            revenue_coa_id: ft.revenue_coa_id,
            description,
            amount,
        }],
    })
}

async fn resolve_package_items_tx(
    tx: &mut Transaction<'_, Postgres>,
    package_id: Uuid,
) -> Result<ResolvedBillItems, AppError> {
    let pkg = find_package_by_id(&mut **tx, package_id)
        .await?
        .ok_or_else(|| AppError::not_found("Paket biaya tidak ditemukan"))?;
    if !pkg.is_active {
        return Err(AppError::bad_request_code(
            "INVALID_FEE_CONFIGURATION",
            format!("Paket biaya {} sedang tidak aktif", pkg.code),
        ));
    }
    if pkg.items.is_empty() {
        return Err(AppError::bad_request_code(
            "INVALID_FEE_CONFIGURATION",
            "Paket biaya tidak memiliki item",
        ));
    }
    let ft_ids: Vec<Uuid> = pkg.items.iter().map(|i| i.fee_type_id).collect();
    let fee_types = find_fee_types_by_ids(&mut **tx, &ft_ids).await?;
    let by_id: HashMap<Uuid, _> = fee_types.into_iter().map(|ft| (ft.id, ft)).collect();
    let mut items = Vec::with_capacity(pkg.items.len());
    for pkg_item in &pkg.items {
        let ft = by_id
            .get(&pkg_item.fee_type_id)
            .ok_or_else(|| AppError::not_found("Jenis biaya tidak ditemukan"))?;
        if !ft.is_active {
            return Err(AppError::bad_request_code(
                "INVALID_FEE_CONFIGURATION",
                format!("Jenis biaya {} sedang tidak aktif", ft.code),
            ));
        }
        assert_positive_rupiah(pkg_item.amount, "amount")?;
        items.push(BillIssuanceItemDraft {
            fee_type_id: ft.id,
            fund_id: ft.fund_id,
            category_id: ft.category_id,
            receivable_coa_id: ft.receivable_coa_id,
            revenue_coa_id: ft.revenue_coa_id,
            description: ft.name.clone(),
            amount: pkg_item.amount,
        });
    }
    Ok(ResolvedBillItems {
        fee_package_id: Some(pkg.id),
        max_installment_semesters: Some(pkg.max_installment_semesters),
        items,
    })
}
