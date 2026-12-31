use std::sync::Arc;

use jiff::Timestamp;
use service_kit::error::AppError;
use service_kit::pagination::PaginationParams;
use service_kit::response::PaginatedResponse;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::{
    CreateEmployeeMessageRequest, EmployeeMessageAdminDto, EmployeeMessageDto,
    EmployeeMessageListQuery, MessageEmployeeDto, UpdateEmployeeMessageRequest, show_to_visitors,
    validate_message,
};
use super::repo::{self, EmployeeMessageRow};
use crate::clients::employee_directory::EmployeePerson;
use crate::shared::content::kept::{KeptFilter, list_kept};
use crate::shared::content::lifecycle::{self, LifecycleStep};
use crate::shared::content::table::{ContentRow, find_by_id};
use crate::state::PortalState;

async fn require_people(state: &PortalState) -> Result<Arc<[EmployeePerson]>, AppError> {
    let people = state.employee_directory.people().await;
    people.ok_or_else(|| AppError::service_unavailable("EMPLOYEE_DIRECTORY_UNAVAILABLE"))
}

async fn name_employees(state: &PortalState, messages: &mut [EmployeeMessageAdminDto]) {
    let Some(people) = state.employee_directory.people().await else {
        return;
    };
    for message in messages {
        if let Some(person) = people.iter().find(|p| p.id == message.employee_id) {
            message.employee_name = Some(person.name.clone());
            message.employee_position.clone_from(&person.position);
        }
    }
}

async fn show_to_editor(state: &PortalState, row: EmployeeMessageRow) -> EmployeeMessageAdminDto {
    let mut message = [EmployeeMessageAdminDto::from(row)];
    name_employees(state, &mut message).await;
    let [message] = message;
    message
}

pub(super) async fn list_employees(
    state: &PortalState,
) -> Result<Vec<MessageEmployeeDto>, AppError> {
    let people = require_people(state).await?;
    let mut employees: Vec<MessageEmployeeDto> = people
        .iter()
        .map(|person| MessageEmployeeDto {
            id: person.id,
            name: person.name.clone(),
            position: person.position.clone(),
        })
        .collect();
    employees.sort_by_key(|employee| (employee.name.to_lowercase(), employee.id));
    Ok(employees)
}

pub(super) async fn list_messages(
    state: &PortalState,
    query: EmployeeMessageListQuery,
) -> Result<PaginatedResponse<EmployeeMessageAdminDto>, AppError> {
    let filter = KeptFilter {
        kind: None::<&'static str>,
        status: query.status,
        include_deleted: query.include_deleted.unwrap_or(false),
    };
    let pages = PaginationParams {
        page: query.page,
        limit: query.limit,
    };
    let mut page: PaginatedResponse<EmployeeMessageAdminDto> =
        list_kept::<EmployeeMessageRow, _, _>(&state.pool, filter, pages).await?;
    name_employees(state, &mut page.data).await;
    Ok(page)
}

pub(super) async fn get_message(
    state: &PortalState,
    id: Uuid,
) -> Result<EmployeeMessageAdminDto, AppError> {
    let row: EmployeeMessageRow = find_by_id(&state.pool, id).await?;
    if row.publication.is_deleted() {
        return Err(EmployeeMessageRow::TABLE.not_found());
    }
    Ok(show_to_editor(state, row).await)
}

pub(super) async fn create_message(
    state: &PortalState,
    actor_id: Uuid,
    input: CreateEmployeeMessageRequest,
) -> Result<EmployeeMessageAdminDto, AppError> {
    let message = validate_message(&input.message)?;
    let people = require_people(state).await?;
    if !people.iter().any(|person| person.id == input.employee_id) {
        return Err(AppError::not_found("EMPLOYEE_NOT_FOUND"));
    }
    let mut tx = state.pool.begin().await?;
    let id = repo::insert_message_tx(&mut tx, actor_id, input.employee_id, &message).await?;
    let created: EmployeeMessageRow = find_by_id(&mut *tx, id).await?;
    tx.commit().await?;
    Ok(show_to_editor(state, created).await)
}

pub(super) async fn update_message(
    state: &PortalState,
    id: Uuid,
    input: UpdateEmployeeMessageRequest,
) -> Result<EmployeeMessageAdminDto, AppError> {
    let message = validate_message(&input.message)?;
    let mut tx = state.pool.begin().await?;
    lifecycle::lock_version_tx(&mut tx, EmployeeMessageRow::TABLE, id, input.version).await?;
    repo::update_message_tx(&mut tx, id, &message).await?;
    let updated: EmployeeMessageRow = find_by_id(&mut *tx, id).await?;
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(show_to_editor(state, updated).await)
}

pub(super) async fn change_message(
    state: &PortalState,
    id: Uuid,
    step: LifecycleStep,
) -> Result<EmployeeMessageAdminDto, AppError> {
    let is_restore = matches!(step, LifecycleStep::Restore);
    let changed = lifecycle::take_step(state, id, step).await;
    let row: EmployeeMessageRow = changed.map_err(|err| match err {
        AppError::Conflict(_) if is_restore => repo::message_exists(),
        err => err,
    })?;
    Ok(show_to_editor(state, row).await)
}

pub(super) async fn list_public_messages(
    state: &PortalState,
) -> Result<Vec<EmployeeMessageDto>, AppError> {
    let load = || repo::list_published(&state.pool, Timestamp::now());
    let messages = state
        .public_cache
        .get_or_load("public:portal_employee_messages".to_owned(), load)
        .await?;
    if messages.is_empty() {
        return Ok(Vec::new());
    }
    let people = state.employee_directory.people().await;
    Ok(people.map_or_else(Vec::new, |people| show_to_visitors(messages, &people)))
}

pub(super) async fn normalize_due_scheduled(
    pool: &PgPool,
    now: Timestamp,
) -> Result<u64, AppError> {
    lifecycle::normalize_due_scheduled(pool, EmployeeMessageRow::TABLE, now).await
}
