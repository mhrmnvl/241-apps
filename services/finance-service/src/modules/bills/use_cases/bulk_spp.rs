use std::collections::HashSet;

use jiff::civil::Date;
use serde_json::json;
use service_kit::error::AppError;
use sqlx::{Acquire, Postgres, Transaction};
use uuid::Uuid;

use super::bulk_spp_targets::{TargetStudent, load_and_validate_spp_fee_type, resolve_targets};
use super::issuance::{IssueBillInTxInput, issue_bill_in_tx};
use super::write_bill_audit;
use crate::modules::bills::domain::{
    BillIssuanceItemDraft, validate_optional_note, validate_required_period,
};
use crate::modules::bills::dto::{BulkSppRequest, BulkSppResponse, StudentBillDto};
use crate::modules::bills::repo::summary_reader::find_monthly_billed_payer_user_ids;
use crate::modules::fee_configs::{ConcessionRow, FeeTypeRow, list_active_concessions};
use crate::shared::date::today_jakarta;
use crate::shared::enums::PayerKind;
use crate::state::FinanceState;

struct BulkSppContext<'a> {
    req: &'a BulkSppRequest,
    fee_type: &'a FeeTypeRow,
    issue_date: Date,
    item_desc: String,
    note: Option<&'a str>,
    concessions: &'a [ConcessionRow],
    actor_id: Uuid,
}

pub(in crate::modules::bills) async fn execute(
    state: &FinanceState,
    req: BulkSppRequest,
    actor_id: Uuid,
) -> Result<BulkSppResponse, AppError> {
    validate_required_period(req.period_year, req.period_month)?;
    if req.user_ids.as_ref().is_some_and(Vec::is_empty) {
        return Err(AppError::bad_request("NO_STUDENT_SELECTED"));
    }
    let note = validate_optional_note(req.note.as_deref())?;
    let fee_type = load_and_validate_spp_fee_type(state, req.fee_type_id).await?;
    let issue_date = req.issue_date.unwrap_or_else(|| today_jakarta(&state.tz));

    let (targets, concessions) = tokio::try_join!(
        resolve_targets(state, &req),
        list_active_concessions(&state.pool, None, Some(fee_type.id)),
    )?;
    if targets.is_empty() {
        return Ok(BulkSppResponse {
            created_count: 0,
            skipped_count: 0,
            bills: Vec::new(),
        });
    }

    let user_ids: Vec<Uuid> = targets.iter().map(|t| t.user_id).collect();
    let already_billed = find_monthly_billed_payer_user_ids(
        &state.pool,
        fee_type.id,
        req.period_year,
        req.period_month,
        &user_ids,
    )
    .await?;

    let ctx = BulkSppContext {
        req: &req,
        fee_type: &fee_type,
        issue_date,
        item_desc: format!(
            "{} ({:02}/{})",
            fee_type.name, req.period_month, req.period_year
        ),
        note: note.as_deref(),
        concessions: &concessions,
        actor_id,
    };
    let (bills, skipped_count) = issue_all_targets(state, &ctx, &targets, &already_billed).await?;
    let created_count = bills.len();
    audit_bulk_spp(state, &ctx, created_count, skipped_count).await;
    Ok(BulkSppResponse {
        created_count,
        skipped_count,
        bills,
    })
}

async fn audit_bulk_spp(
    state: &FinanceState,
    ctx: &BulkSppContext<'_>,
    created_count: usize,
    skipped_count: usize,
) {
    write_bill_audit(
        state,
        ctx.actor_id,
        "finance-bills.create-spp",
        None,
        json!({
            "feeTypeId": ctx.fee_type.id,
            "academicYearId": ctx.req.academic_year_id,
            "semesterId": ctx.req.semester_id,
            "periodYear": ctx.req.period_year,
            "periodMonth": ctx.req.period_month,
            "issueDate": ctx.issue_date.to_string(),
            "createdCount": created_count,
            "skippedCount": skipped_count,
        }),
    )
    .await;
}

async fn issue_all_targets(
    state: &FinanceState,
    ctx: &BulkSppContext<'_>,
    targets: &[TargetStudent],
    already_billed: &HashSet<Uuid>,
) -> Result<(Vec<StudentBillDto>, usize), AppError> {
    let mut skipped_count = 0usize;
    let mut created_bills = Vec::new();
    let mut tx = state.pool.begin().await?;
    for target in targets {
        if already_billed.contains(&target.user_id) {
            skipped_count += 1;
            continue;
        }
        match issue_single_spp(&mut tx, ctx, target).await {
            Ok(bill) => created_bills.push(bill),
            Err(AppError::Conflict(refusal)) if refusal.code == "DUPLICATE_BILL" => {
                skipped_count += 1;
            }
            Err(err) => return Err(err),
        }
    }
    tx.commit().await?;
    Ok((created_bills, skipped_count))
}

async fn issue_single_spp(
    run: &mut Transaction<'_, Postgres>,
    ctx: &BulkSppContext<'_>,
    target: &TargetStudent,
) -> Result<StudentBillDto, AppError> {
    let mut tx = run.begin().await?;
    let created = issue_bill_in_tx(
        &mut tx,
        IssueBillInTxInput {
            payer_user_id: target.user_id,
            payer_kind: PayerKind::Student,
            payer_name_snapshot: target.full_name.clone(),
            payer_code_snapshot: target.nis.clone(),
            admission_application_id: None,
            student_id: Some(target.student_id),
            academic_year_id: ctx.req.academic_year_id,
            semester_id: ctx.req.semester_id,
            period_year: Some(ctx.req.period_year),
            period_month: Some(ctx.req.period_month),
            issue_date: ctx.issue_date,
            due_date: ctx.req.due_date,
            is_opening_balance: false,
            fee_package_id: None,
            max_installment_semesters: None,
            note: ctx.note.map(str::to_owned),
            actor_id: ctx.actor_id,
            items: vec![BillIssuanceItemDraft {
                fee_type_id: ctx.fee_type.id,
                fund_id: ctx.fee_type.fund_id,
                category_id: ctx.fee_type.category_id,
                receivable_coa_id: ctx.fee_type.receivable_coa_id,
                revenue_coa_id: ctx.fee_type.revenue_coa_id,
                description: ctx.item_desc.clone(),
                amount: ctx.fee_type.default_amount,
            }],
            concessions: ctx.concessions,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(StudentBillDto::from(created))
}
