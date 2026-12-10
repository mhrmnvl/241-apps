use platform_core::error::AppError;
use uuid::Uuid;

use super::enrich_cashier_deposits;
use crate::modules::cashier_deposits::domain::DEFAULT_SCHOOL_NAME;
use crate::modules::cashier_deposits::dto::{CashierDepositDetailDto, CashierDepositDto};
use crate::modules::cashier_deposits::repo::reader;
use crate::platform::identity_lookup::SchoolProfileRef;
use crate::state::FinanceState;

pub(in crate::modules::cashier_deposits) async fn execute(
    state: &FinanceState,
    id: Uuid,
) -> Result<CashierDepositDetailDto, AppError> {
    let deposit = reader::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Setoran kasir tidak ditemukan"))?;
    let mut enriched = enrich_cashier_deposits(state, vec![deposit]).await;
    let resolved = enriched
        .pop()
        .ok_or_else(|| AppError::internal("Setoran kasir gagal dimuat"))?;
    let school = load_school_profile_fail_soft(state).await;

    Ok(CashierDepositDetailDto {
        school,
        deposit: CashierDepositDto::from(resolved),
    })
}

async fn load_school_profile_fail_soft(state: &FinanceState) -> SchoolProfileRef {
    let profile = match state.identity_lookup.get_school_profile().await {
        Ok(p) => p,
        Err(err) => {
            tracing::warn!(error = %err, "school profile lookup failed for deposit; using default");
            None
        }
    };
    let name = profile
        .as_ref()
        .map(|p| p.name.trim())
        .filter(|n| !n.is_empty())
        .unwrap_or(DEFAULT_SCHOOL_NAME)
        .to_owned();
    SchoolProfileRef {
        name,
        email: profile.as_ref().and_then(|p| p.email.clone()),
        phone: profile.as_ref().and_then(|p| p.phone.clone()),
        nsm: profile.as_ref().and_then(|p| p.nsm.clone()),
        npsn: profile.as_ref().and_then(|p| p.npsn.clone()),
        address: profile.as_ref().and_then(|p| p.address.clone()),
    }
}
