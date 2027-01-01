use service_kit::error::AppError;
use service_kit::pagination::NormalizedPagination;
use uuid::Uuid;

use crate::modules::schedules::domain::schedule_dto::{
    MySchedulesDto, PagedSchedules, ScheduleDto,
};
use crate::modules::schedules::domain::schedule_inputs::ScheduleListFilter;
use crate::modules::schedules::repo::{ScheduleRow, schedule_queries};
use crate::shared::active_period::resolve_active_semester_id;
use crate::shared::person_refs::resolve_employee_refs;
use crate::state::AcademicState;

pub(super) async fn enrich_many(
    state: &AcademicState,
    rows: Vec<ScheduleRow>,
) -> Result<Vec<ScheduleDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let emp_ids: Vec<Uuid> = rows.iter().map(|r| r.employee_id).collect();
    let employees = resolve_employee_refs(
        &emp_ids,
        state.employee_lookup.as_ref(),
        state.profile_lookup.as_ref(),
    )
    .await?;
    rows.into_iter()
        .map(|row| {
            let emp = employees.get(&row.employee_id).cloned();
            row.into_dto(emp)
        })
        .collect()
}

pub(super) async fn enrich_one(
    state: &AcademicState,
    row: ScheduleRow,
) -> Result<ScheduleDto, AppError> {
    enrich_many(state, vec![row])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::not_found("SCHEDULE_NOT_FOUND"))
}

async fn enrich_my_pair(
    state: &AcademicState,
    cls_rows: Vec<ScheduleRow>,
    emp_rows: Vec<ScheduleRow>,
) -> Result<MySchedulesDto, AppError> {
    let emp_ids: Vec<Uuid> = cls_rows
        .iter()
        .chain(emp_rows.iter())
        .map(|row| row.employee_id)
        .collect();
    let employees = resolve_employee_refs(
        &emp_ids,
        state.employee_lookup.as_ref(),
        state.profile_lookup.as_ref(),
    )
    .await?;
    let classroom = cls_rows
        .into_iter()
        .map(|row| {
            let emp = employees.get(&row.employee_id).cloned();
            row.into_dto(emp)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let teaching = emp_rows
        .into_iter()
        .map(|row| {
            let emp = employees.get(&row.employee_id).cloned();
            row.into_dto(emp)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(MySchedulesDto {
        classroom,
        teaching,
    })
}

pub(crate) async fn list_paged(
    state: &AcademicState,
    filter: &ScheduleListFilter,
    page: NormalizedPagination,
) -> Result<PagedSchedules, AppError> {
    let resolved_semester = match (filter.semester_id, filter.teaching_assignment_id) {
        (Some(id), _) => Some(id),
        (None, Some(_)) => None,
        (None, None) => resolve_active_semester_id(&state.pool).await?,
    };
    let (rows, total) =
        schedule_queries::list_paged(&state.pool, filter, resolved_semester, page).await?;
    let items = enrich_many(state, rows).await?;
    Ok(PagedSchedules { items, total })
}

pub(crate) async fn get_mine(
    state: &AcademicState,
    user_id: Uuid,
) -> Result<MySchedulesDto, AppError> {
    let (student_id, employee_id) = tokio::try_join!(
        state.student_lookup.find_student_id_by_user_id(user_id),
        state.employee_lookup.find_employee_id_by_user_id(user_id),
    )?;
    let classroom_id = match student_id {
        Some(sid) => state.student_lookup.find_active_classroom_id(sid).await?,
        None => None,
    };
    if classroom_id.is_none() && employee_id.is_none() {
        return Ok(MySchedulesDto {
            classroom: Vec::new(),
            teaching: Vec::new(),
        });
    }
    let Some(active_sem) = resolve_active_semester_id(&state.pool).await? else {
        return Ok(MySchedulesDto {
            classroom: Vec::new(),
            teaching: Vec::new(),
        });
    };
    let cls_rows = match classroom_id {
        Some(cid) => {
            schedule_queries::find_by_classroom_and_semester(&state.pool, cid, active_sem).await?
        }
        None => Vec::new(),
    };
    let emp_rows = match employee_id {
        Some(eid) => {
            schedule_queries::find_by_employee_and_semester(&state.pool, eid, active_sem).await?
        }
        None => Vec::new(),
    };
    enrich_my_pair(state, cls_rows, emp_rows).await
}

pub(crate) async fn list_by_classroom(
    state: &AcademicState,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<Vec<ScheduleDto>, AppError> {
    let semester = match semester_id {
        Some(id) => Some(id),
        None => resolve_active_semester_id(&state.pool).await?,
    };
    let Some(id) = semester else {
        return Ok(Vec::new());
    };
    let rows =
        schedule_queries::find_by_classroom_and_semester(&state.pool, classroom_id, id).await?;
    enrich_many(state, rows).await
}

pub(crate) async fn get_by_id(state: &AcademicState, id: Uuid) -> Result<ScheduleDto, AppError> {
    let row = schedule_queries::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("SCHEDULE_NOT_FOUND"))?;
    enrich_one(state, row).await
}
