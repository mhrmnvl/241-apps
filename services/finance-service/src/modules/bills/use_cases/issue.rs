use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::issuance::{IssueBillInTxInput, issue_bill_in_tx};
use super::issue_resolver::{resolve_bill_items_tx, resolve_payer};
use super::write_bill_audit;
use crate::modules::bills::domain::{BillRow, validate_optional_note, validate_optional_period};
use crate::modules::bills::dto::{IssueBillRequest, StudentBillDto};
use crate::modules::fee_configs::list_active_concessions;
use crate::shared::money::assert_positive_rupiah;
use crate::state::FinanceState;

pub(in crate::modules::bills) async fn execute(
    state: &FinanceState,
    req: IssueBillRequest,
    actor_id: Uuid,
) -> Result<StudentBillDto, AppError> {
    validate_issue_request(&req)?;
    let (period_year, period_month) = validate_optional_period(req.period_year, req.period_month)?;
    let note = validate_optional_note(req.note.as_deref())?;

    let payer = resolve_payer(state, req.payer_kind, req.payer_user_id).await?;
    let concessions = if req.is_opening_balance {
        Vec::new()
    } else {
        list_active_concessions(&state.pool, Some(req.payer_user_id), None).await?
    };

    let mut tx = state.pool.begin().await?;
    let resolved = resolve_bill_items_tx(&mut tx, &req, period_year, period_month).await?;
    let created = issue_bill_in_tx(
        &mut tx,
        IssueBillInTxInput {
            payer_user_id: req.payer_user_id,
            payer_kind: req.payer_kind,
            payer_name_snapshot: payer.payer_name_snapshot,
            payer_code_snapshot: payer.payer_code_snapshot,
            admission_application_id: payer.admission_application_id,
            student_id: payer.student_id,
            academic_year_id: req.academic_year_id,
            semester_id: req.semester_id,
            period_year,
            period_month,
            issue_date: req.issue_date,
            due_date: req.due_date,
            is_opening_balance: req.is_opening_balance,
            fee_package_id: resolved.fee_package_id,
            max_installment_semesters: resolved.max_installment_semesters,
            note,
            actor_id,
            items: resolved.items,
            concessions: &concessions,
        },
    )
    .await?;
    tx.commit().await?;

    audit_created_bill(state, actor_id, &created).await;
    Ok(StudentBillDto::from(created))
}

fn validate_issue_request(req: &IssueBillRequest) -> Result<(), AppError> {
    if req.fee_type_id.is_some() == req.fee_package_id.is_some() {
        return Err(AppError::bad_request(
            "Isi tepat salah satu dari feeTypeId atau feePackageId",
        ));
    }
    if req.fee_package_id.is_some() && req.amount.is_some() {
        return Err(AppError::bad_request(
            "Nominal kustom hanya didukung untuk penerbitan dengan feeTypeId",
        ));
    }
    if let Some(amt) = req.amount {
        assert_positive_rupiah(amt, "amount")?;
    }
    Ok(())
}

async fn audit_created_bill(state: &FinanceState, actor_id: Uuid, created: &BillRow) {
    write_bill_audit(
        state,
        actor_id,
        "finance-bills.create",
        Some(created.id),
        json!({
            "billNumber": created.bill_number,
            "payerUserId": created.payer_user_id,
            "payerKind": created.payer_kind.as_str(),
            "isOpeningBalance": created.is_opening_balance,
            "issueDate": created.issue_date.to_string(),
            "totalAmount": created.total_amount,
            "waivedAmount": created.waived_amount,
            "status": created.status.as_str(),
        }),
    )
    .await;
}
