use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::issuance::IssueBillInTxInput;
use crate::modules::accounts::find_account_by_code_tx;
use crate::modules::bills::domain::{BillIssuanceItemDraft, NetAssetAccountIds};
use crate::modules::bills::repo::summary_reader::find_monthly_billed_payer_user_ids;
use crate::modules::funds::{FundRow, find_funds_by_ids_tx};
use crate::modules::ledger::acquire_advisory_locks_tx;
use crate::shared::enums::FundRestriction;
use crate::shared::lock_keys::monthly_bill_lock_key;

pub(super) async fn lock_and_check_monthly_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &IssueBillInTxInput<'_>,
) -> Result<(), AppError> {
    let (Some(year), Some(month)) = (input.period_year, input.period_month) else {
        return Ok(());
    };
    let mut fee_type_ids: Vec<Uuid> = input.items.iter().map(|i| i.fee_type_id).collect();
    fee_type_ids.sort();
    fee_type_ids.dedup();
    let lock_keys: Vec<String> = fee_type_ids
        .iter()
        .map(|&ft_id| monthly_bill_lock_key(input.payer_user_id, ft_id, year, month))
        .collect();
    acquire_advisory_locks_tx(tx, &lock_keys).await?;
    for ft_id in fee_type_ids {
        let existing = find_monthly_billed_payer_user_ids(
            &mut **tx,
            ft_id,
            year,
            month,
            &[input.payer_user_id],
        )
        .await?;
        if existing.contains(&input.payer_user_id) {
            return Err(AppError::Conflict {
                code: None,
                message: "Tagihan untuk pembayar, jenis biaya, dan periode ini sudah ada"
                    .to_owned(),
            });
        }
    }
    Ok(())
}

pub(super) async fn load_funds_map_tx(
    tx: &mut Transaction<'_, Postgres>,
    items: &[BillIssuanceItemDraft],
) -> Result<HashMap<Uuid, FundRow>, AppError> {
    let mut fund_ids: Vec<Uuid> = items.iter().map(|i| i.fund_id).collect();
    fund_ids.sort();
    fund_ids.dedup();
    let loaded = find_funds_by_ids_tx(&mut **tx, &fund_ids).await?;
    Ok(loaded.into_iter().map(|f| (f.id, f)).collect())
}

pub(super) async fn resolve_net_asset_ids_tx(
    tx: &mut Transaction<'_, Postgres>,
    is_opening_balance: bool,
    funds_by_id: &HashMap<Uuid, FundRow>,
) -> Result<NetAssetAccountIds, AppError> {
    if !is_opening_balance {
        return Ok(NetAssetAccountIds {
            unrestricted_id: None,
            restricted_id: None,
        });
    }
    let needs_unrestricted = funds_by_id
        .values()
        .any(|f| f.restriction == FundRestriction::Unrestricted);
    let needs_restricted = funds_by_id
        .values()
        .any(|f| f.restriction == FundRestriction::Restricted);
    let unrestricted_id = if needs_unrestricted {
        find_account_by_code_tx(&mut **tx, "3101")
            .await?
            .map(|a| a.id)
    } else {
        None
    };
    let restricted_id = if needs_restricted {
        find_account_by_code_tx(&mut **tx, "3201")
            .await?
            .map(|a| a.id)
    } else {
        None
    };
    Ok(NetAssetAccountIds {
        unrestricted_id,
        restricted_id,
    })
}
