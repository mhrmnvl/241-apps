use platform_core::error::AppError;

use crate::modules::funds::domain::{
    MAX_FUND_CODE_LEN, MAX_FUND_NAME_LEN, validate_description, validate_required_text,
    validate_sort_order,
};
use crate::modules::funds::dto::{CreateFundRequest, FundDto};
use crate::modules::funds::repo::{FundWriteInput, fund_repo};
use crate::shared::enums::FundKind;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    input: CreateFundRequest,
) -> Result<FundDto, AppError> {
    if input.kind == Some(FundKind::Savings) {
        return Err(AppError::bad_request(
            "Tidak dapat membuat dana SAVINGS; hanya dana sistem TABUNGAN yang diperbolehkan",
        ));
    }
    let code = validate_required_text(&input.code, "Kode dana", MAX_FUND_CODE_LEN)?;
    let name = validate_required_text(&input.name, "Nama dana", MAX_FUND_NAME_LEN)?;
    let description = validate_description(input.description.as_deref())?;
    let sort_order = validate_sort_order(input.sort_order.unwrap_or(0))?;

    if fund_repo::find_fund_by_code_tx(&state.pool, &code)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict {
            code: None,
            message: format!("Kode dana {code} sudah terdaftar"),
        });
    }

    let created = fund_repo::create(
        &state.pool,
        &FundWriteInput {
            code,
            name,
            restriction: input.restriction,
            kind: FundKind::Operational,
            description,
            sort_order,
            is_active: input.is_active.unwrap_or(true),
        },
    )
    .await?;
    Ok(FundDto::from_row(created, 0))
}
