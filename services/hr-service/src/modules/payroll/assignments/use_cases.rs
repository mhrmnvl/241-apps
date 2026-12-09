use platform_core::error::AppError;
use uuid::Uuid;

use super::repo::{self, AssignmentRecord, InsertAssignmentParams};
use super::{CreateSalaryAssignmentInput, SalaryAssignmentDto, SalaryAssignmentHolderDto};
use crate::modules::payroll::error::PayrollHttpError;
use crate::shared::date::parse_flexible_date;
use crate::state::HrState;

fn to_dto(rec: AssignmentRecord, display_name: Option<String>) -> SalaryAssignmentDto {
    SalaryAssignmentDto {
        id: rec.id,
        user_id: rec.user_id,
        component_id: rec.component_id,
        amount: rec.amount,
        rate: rec.rate,
        effective_from: rec.effective_from,
        effective_to: rec.effective_to,
        created_by: rec.created_by,
        component: rec.component,
        holder: SalaryAssignmentHolderDto {
            id: rec.user_id,
            display_name,
        },
    }
}

async fn enrich_records(
    state: &HrState,
    records: Vec<AssignmentRecord>,
) -> Result<Vec<SalaryAssignmentDto>, AppError> {
    let user_ids: Vec<Uuid> = records.iter().map(|r| r.user_id).collect();
    let profiles = state.profile_lookup.find_by_user_ids(&user_ids).await?;
    Ok(records
        .into_iter()
        .map(|rec| {
            let name = profiles.get(&rec.user_id).map(|p| p.name.clone());
            to_dto(rec, name)
        })
        .collect())
}

async fn enrich_one(
    state: &HrState,
    record: AssignmentRecord,
) -> Result<SalaryAssignmentDto, AppError> {
    let profiles = state
        .profile_lookup
        .find_by_user_ids(&[record.user_id])
        .await?;
    let name = profiles.get(&record.user_id).map(|p| p.name.clone());
    Ok(to_dto(record, name))
}

pub(super) async fn list(
    state: &HrState,
    user_id: Option<Uuid>,
) -> Result<Vec<SalaryAssignmentDto>, AppError> {
    let records = repo::list(&state.pool, user_id).await?;
    enrich_records(state, records).await
}

pub(super) async fn create(
    state: &HrState,
    input: CreateSalaryAssignmentInput,
    created_by: Uuid,
) -> Result<SalaryAssignmentDto, PayrollHttpError> {
    let effective_from = parse_flexible_date(&input.effective_from)?;
    let day_before = effective_from
        .pred_opt()
        .ok_or_else(|| AppError::bad_request_code("INVALID_DATE", "effectiveFrom out of range"))?;
    let record = repo::insert(
        &state.pool,
        InsertAssignmentParams {
            user_id: input.user_id,
            component_id: input.component_id,
            amount: input.amount,
            rate: input.rate,
            effective_from,
            day_before,
            created_by,
        },
    )
    .await?;
    Ok(enrich_one(state, record).await?)
}

pub(super) async fn delete(state: &HrState, id: Uuid) -> Result<SalaryAssignmentDto, AppError> {
    let record = repo::soft_delete(&state.pool, id).await?;
    enrich_one(state, record).await
}
