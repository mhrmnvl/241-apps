use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::dashboard::domain::{jakarta_month_bounds, resolve_semester_context};
use crate::modules::dashboard::dto::CounselingDashboardSummaryDto;
use crate::modules::dashboard::repo::{attention, summary as repo};
use crate::state::CounselingState;

pub(crate) async fn execute(
    state: &CounselingState,
    requested_semester_id: Option<Uuid>,
) -> Result<CounselingDashboardSummaryDto, AppError> {
    let semesters = state.academic_lookup.list_semesters().await?;
    let ctx = resolve_semester_context(&semesters, requested_semester_id);
    let (month_start, next_month_start, today) = jakarta_month_bounds(Timestamp::now(), &state.tz);

    let (counts, issued_letters_by_type, recent_activities, attention_students) = tokio::try_join!(
        repo::load_summary_counts(
            &state.pool,
            ctx.selected_semester_id,
            month_start,
            next_month_start,
            today,
        ),
        repo::load_issued_letters_by_type(&state.pool, ctx.selected_semester_id),
        repo::load_recent_activities(&state.pool),
        attention::load_attention_students(
            &state.pool,
            ctx.selected_semester_id,
            ctx.active_academic_year_label.as_deref(),
            &ctx.active_year_semester_ids,
        ),
    )?;

    let issued_letters_count = issued_letters_by_type.iter().map(|item| item.count).sum();

    Ok(CounselingDashboardSummaryDto {
        semester_id: ctx.selected_semester_id,
        academic_year_label: ctx.selected_academic_year_label,
        open_incidents_count: counts.open_incidents,
        monthly_tardiness_count: counts.monthly_tardiness,
        active_cases_count: counts.active_cases,
        issued_letters_count,
        issued_letters_by_type,
        students_currently_out_count: counts.students_currently_out,
        recent_activities,
        attention_students,
    })
}
