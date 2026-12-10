use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::funds::domain::{
    FundRow, FundSystemPatch, MAX_FUND_CODE_LEN, MAX_FUND_NAME_LEN, apply_description_patch,
    assert_fund_mutable_on_system, validate_required_text, validate_sort_order,
};
use crate::modules::funds::dto::{FundDto, UpdateFundRequest};
use crate::modules::funds::repo::{FundWriteInput, fund_repo};
use crate::modules::ledger::read_balances_snapshot;
use crate::shared::enums::{FundKind, FundRestriction};
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    id: Uuid,
    input: UpdateFundRequest,
) -> Result<FundDto, AppError> {
    let Some(existing) = fund_repo::find_fund_by_id_tx(&state.pool, id).await? else {
        return Err(AppError::not_found("Dana tidak ditemukan"));
    };

    let code = input
        .code
        .as_deref()
        .map(|raw| validate_required_text(raw, "Kode dana", MAX_FUND_CODE_LEN))
        .transpose()?;
    let name = input
        .name
        .as_deref()
        .map(|raw| validate_required_text(raw, "Nama dana", MAX_FUND_NAME_LEN))
        .transpose()?;
    let sort_order = input.sort_order.map(validate_sort_order).transpose()?;

    assert_fund_update_rules(&state.pool, &existing, code.as_deref(), &input).await?;

    let description = apply_description_patch(existing.description, input.description)?;
    let updated = fund_repo::update(
        &state.pool,
        id,
        &FundWriteInput {
            code: code.unwrap_or(existing.code),
            name: name.unwrap_or(existing.name),
            restriction: input.restriction.unwrap_or(existing.restriction),
            kind: input.kind.unwrap_or(existing.kind),
            description,
            sort_order: sort_order.unwrap_or(existing.sort_order),
            is_active: input.is_active.unwrap_or(existing.is_active),
        },
    )
    .await?;

    let balance = read_balances_snapshot(&state.pool, &[], &[updated.id])
        .await?
        .fund_cash_balances
        .get(&updated.id)
        .copied()
        .unwrap_or(0);
    Ok(FundDto::from_row(updated, balance))
}

async fn assert_fund_update_rules(
    pool: &PgPool,
    existing: &FundRow,
    next_code: Option<&str>,
    input: &UpdateFundRequest,
) -> Result<(), AppError> {
    assert_fund_mutable_on_system(
        existing,
        &FundSystemPatch {
            code: next_code,
            kind: input.kind,
            restriction: input.restriction,
            is_active: input.is_active,
        },
    )?;
    if !existing.is_system && input.kind == Some(FundKind::Savings) {
        return Err(AppError::bad_request(
            "Dana operasional tidak dapat diubah menjadi SAVINGS",
        ));
    }
    if let Some(code) = next_code
        && code != existing.code
        && fund_repo::find_fund_by_code_tx(pool, code).await?.is_some()
    {
        return Err(AppError::Conflict {
            code: None,
            message: format!("Kode dana {code} sudah terdaftar"),
        });
    }
    assert_restriction_change_allowed(pool, existing, input.restriction).await
}

async fn assert_restriction_change_allowed(
    pool: &PgPool,
    existing: &FundRow,
    next_restriction: Option<FundRestriction>,
) -> Result<(), AppError> {
    let Some(restriction) = next_restriction else {
        return Ok(());
    };
    if restriction == existing.restriction {
        return Ok(());
    }
    let usage = fund_repo::get_usage(pool, existing.id).await?;
    if usage.has_journal_lines {
        return Err(AppError::Conflict {
            code: None,
            message: "Restriksi dana yang sudah memiliki jurnal tidak dapat diubah".to_owned(),
        });
    }
    Ok(())
}
