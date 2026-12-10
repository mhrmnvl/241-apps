use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use uuid::Uuid;

use super::super::domain::{DailyPresenceRow, PresenceDayStatus};
use super::super::http::dto::{DailyPresenceHolderDto, DailyPresenceListItemDto};
use super::super::repo;
use crate::modules::credentials::PresenceSubjectType;
use crate::shared::date::parse_flexible_date;
use crate::state::PresenceState;

pub(crate) struct ListDailyRecordsFilter {
    pub date: Option<String>,
    pub subject_type: Option<PresenceSubjectType>,
    pub user_id: Option<Uuid>,
    pub status: Option<PresenceDayStatus>,
}

pub(crate) struct DailyRecordPage {
    pub items: Vec<DailyPresenceListItemDto>,
    pub total: i64,
}

fn build_list_item(
    row: DailyPresenceRow,
    holder: DailyPresenceHolderDto,
    corrected: bool,
) -> DailyPresenceListItemDto {
    DailyPresenceListItemDto {
        id: row.id,
        user_id: row.user_id,
        subject_type: row.subject_type,
        date: row.date,
        check_in_at: row.check_in_at,
        check_out_at: row.check_out_at,
        check_in_source: row.check_in_source,
        check_out_source: row.check_out_source,
        status: row.status,
        status_source: row.status_source,
        late_minutes: row.late_minutes,
        early_leave_minutes: row.early_leave_minutes,
        work_pattern_id: row.work_pattern_id,
        leave_request_id: row.leave_request_id,
        note: row.note,
        created_at: row.created_at,
        updated_at: row.updated_at,
        holder,
        corrected,
    }
}

pub(crate) async fn execute(
    state: &PresenceState,
    filter: ListDailyRecordsFilter,
    page: NormalizedPagination,
) -> Result<DailyRecordPage, AppError> {
    let raw_date = filter
        .date
        .as_deref()
        .ok_or_else(|| AppError::bad_request_code("INVALID_DATE", "Parameter date wajib diisi"))?;
    let date = parse_flexible_date(raw_date)?;
    let rows = repo::queries::list_by_date_with_corrected(
        &state.pool,
        date,
        filter.subject_type,
        filter.user_id,
        filter.status,
    )
    .await?;
    if rows.is_empty() {
        return Ok(DailyRecordPage {
            items: Vec::new(),
            total: 0,
        });
    }
    let user_ids: Vec<Uuid> = rows.iter().map(|(row, _)| row.user_id).collect();
    let profiles = state.profile_lookup.resolve_profiles(&user_ids).await?;
    let mut items: Vec<DailyPresenceListItemDto> = rows
        .into_iter()
        .map(|(row, corrected)| {
            let holder =
                DailyPresenceHolderDto::from_profile(row.user_id, profiles.get(&row.user_id));
            build_list_item(row, holder, corrected)
        })
        .collect();
    items.sort_by(|a, b| {
        a.holder
            .identifier
            .cmp(&b.holder.identifier)
            .then_with(|| a.id.cmp(&b.id))
    });
    let total = i64::try_from(items.len())
        .map_err(|_| AppError::internal("Daily records result count overflow"))?;
    let offset = usize::try_from(page.offset).unwrap_or(usize::MAX);
    let limit = usize::try_from(page.limit).unwrap_or(50);
    let paged = items.into_iter().skip(offset).take(limit).collect();
    Ok(DailyRecordPage {
        items: paged,
        total,
    })
}
