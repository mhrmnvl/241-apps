use std::collections::HashSet;

use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use uuid::Uuid;

use super::super::domain::{
    CredentialDto, CredentialHolderDto, CredentialWithCodeDto, ListCredentialsFilter,
};
use super::super::repo;
use super::resolve_single_holder;
use crate::state::PresenceState;

const MAX_PRINT_USER_IDS: usize = 200;

fn parse_print_user_ids(pairs: &[(String, String)]) -> Result<Vec<Uuid>, AppError> {
    let mut parsed = Vec::new();
    for (key, val) in pairs {
        if key != "userIds" {
            continue;
        }
        let trimmed_val = val.trim();
        if trimmed_val.is_empty() {
            continue;
        }
        for part in trimmed_val.split(',') {
            let uuid = Uuid::parse_str(part.trim()).map_err(|_| {
                AppError::bad_request_code(
                    "INVALID_USER_IDS",
                    "Parameter userIds harus berisi daftar UUID yang valid",
                )
            })?;
            parsed.push(uuid);
        }
    }
    if parsed.is_empty() || parsed.len() > MAX_PRINT_USER_IDS {
        return Err(AppError::bad_request_code(
            "INVALID_USER_IDS",
            format!("Parameter userIds wajib berisi 1 hingga {MAX_PRINT_USER_IDS} UUID"),
        ));
    }
    let mut seen = HashSet::with_capacity(parsed.len());
    parsed.retain(|id| seen.insert(*id));
    Ok(parsed)
}

pub(crate) struct CredentialPage {
    pub items: Vec<CredentialDto>,
    pub total: i64,
}

async fn map_rows(
    state: &PresenceState,
    rows: Vec<repo::CredentialRow>,
) -> Result<Vec<CredentialDto>, AppError> {
    let user_ids: Vec<Uuid> = rows.iter().map(|row| row.user_id).collect();
    let profiles = state.profile_lookup.resolve_profiles(&user_ids).await?;
    rows.into_iter()
        .map(|row| {
            let holder = CredentialHolderDto::from_profile(row.user_id, profiles.get(&row.user_id));
            row.into_dto(holder)
        })
        .collect()
}

pub(crate) async fn list(
    state: &PresenceState,
    filter: &ListCredentialsFilter,
    page: NormalizedPagination,
) -> Result<CredentialPage, AppError> {
    let search = filter
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);
    if let Some(needle) = search {
        let rows = repo::queries::list_filtered(
            &state.pool,
            filter.subject_type,
            filter.status,
            filter.user_id,
        )
        .await?;
        let all = map_rows(state, rows).await?;
        let filtered: Vec<CredentialDto> = all
            .into_iter()
            .filter(|item| {
                item.holder
                    .display_name
                    .as_deref()
                    .is_some_and(|name| name.to_lowercase().contains(&needle))
            })
            .collect();
        let total = i64::try_from(filtered.len())
            .map_err(|_| AppError::internal("Credential result count overflow"))?;
        let offset = usize::try_from(page.offset).unwrap_or(usize::MAX);
        let limit = usize::try_from(page.limit).unwrap_or(20);
        let items = filtered.into_iter().skip(offset).take(limit).collect();
        return Ok(CredentialPage { items, total });
    }
    let (rows, total) = repo::queries::list_paged(
        &state.pool,
        filter.subject_type,
        filter.status,
        filter.user_id,
        page,
    )
    .await?;
    let items = map_rows(state, rows).await?;
    Ok(CredentialPage { items, total })
}

pub(crate) async fn get(state: &PresenceState, id: Uuid) -> Result<CredentialDto, AppError> {
    let row = repo::queries::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Kartu presensi tidak ditemukan"))?;
    let holder = resolve_single_holder(state.profile_lookup.as_ref(), row.user_id).await?;
    row.into_dto(holder)
}

pub(crate) async fn print(
    state: &PresenceState,
    query_pairs: &[(String, String)],
) -> Result<Vec<CredentialWithCodeDto>, AppError> {
    let user_ids = parse_print_user_ids(query_pairs)?;
    let rows = repo::queries::list_active_for_print(&state.pool, &user_ids).await?;
    let row_user_ids: Vec<Uuid> = rows.iter().map(|row| row.user_id).collect();
    let profiles = state.profile_lookup.resolve_profiles(&row_user_ids).await?;
    rows.into_iter()
        .map(|row| {
            let holder = CredentialHolderDto::from_profile(row.user_id, profiles.get(&row.user_id));
            row.into_with_code_dto(holder)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_print_user_ids_accepts_csv_repeated_and_deduplicates() {
        let u1 = Uuid::new_v4();
        let u2 = Uuid::new_v4();
        let pairs = vec![
            ("userIds".to_owned(), format!("{u1},{u2}")),
            ("userIds".to_owned(), u1.to_string()),
        ];
        assert_eq!(parse_print_user_ids(&pairs).ok(), Some(vec![u1, u2]));
        assert!(parse_print_user_ids(&[]).is_err());
        assert!(parse_print_user_ids(&[("userIds".to_owned(), "bad".to_owned())]).is_err());
    }
}
