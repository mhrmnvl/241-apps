use std::collections::HashSet;

use service_kit::audit_log::audit;
use service_kit::auth::AuthenticatedUser;
use service_kit::change_log::mark_change_recorded;
use service_kit::error::AppError;
use uuid::Uuid;

use super::dto::{
    AssignmentSemesterDto, EmptyTeachingAssignmentDto, EmptyTeachingAssignmentListDto,
};
use super::repo::{self, Closure};
use crate::clients::enrollment_lookup::EnrollmentSearchQuery;
use crate::shared::classroom_lock::{CLASS_ROSTER_LIMIT, load_class_scope};
use crate::state::AssessmentState;

fn refused() -> AppError {
    AppError::conflict("ASSIGNMENT_REMOVAL_REFUSED")
}

fn require_complete(count: usize) -> Result<(), AppError> {
    if i64::try_from(count).unwrap_or(i64::MAX) >= CLASS_ROSTER_LIMIT {
        return Err(AppError::conflict("ASSIGNMENT_ROSTER_INCOMPLETE"));
    }
    Ok(())
}

async fn published_classes(
    state: &AssessmentState,
    semester: Uuid,
) -> Result<HashSet<Uuid>, AppError> {
    let roster = state
        .enrollments
        .search(&EnrollmentSearchQuery {
            semester_id: Some(semester),
            limit: Some(CLASS_ROSTER_LIMIT),
            ..Default::default()
        })
        .await?;
    require_complete(roster.len())?;
    let (ids, classes): (Vec<_>, Vec<_>) =
        roster.into_iter().map(|e| (e.id, e.classroom_id)).unzip();
    repo::published_classes(&state.pool, &ids, &classes).await
}

async fn candidates(
    state: &AssessmentState,
    semester: Uuid,
) -> Result<Vec<EmptyTeachingAssignmentDto>, AppError> {
    let (pending, mut rows) = tokio::try_join!(
        repo::pending(&state.pool, semester),
        state.academic.unscheduled_assignments(semester),
    )?;
    let waiting: HashSet<_> = pending.iter().map(|r| r.id).collect();
    let mut result: Vec<_> = pending
        .into_iter()
        .map(|r| EmptyTeachingAssignmentDto::new(r.0, true))
        .collect();
    rows.retain(|row| row.semester_id == semester && !waiting.contains(&row.id));
    if rows.is_empty() {
        return Ok(result);
    }
    let (used, locked) = tokio::try_join!(
        repo::with_history(&state.pool, &rows, semester),
        published_classes(state, semester),
    )?;
    result.extend(
        rows.into_iter()
            .filter(|row| !used.contains(&row.id) && !locked.contains(&row.classroom_id))
            .map(|r| EmptyTeachingAssignmentDto::new(r, false)),
    );
    Ok(result)
}

pub(super) async fn list(
    state: &AssessmentState,
    selected: Option<Uuid>,
) -> Result<EmptyTeachingAssignmentListDto, AppError> {
    let mut semesters: Vec<_> = state
        .academic
        .semesters_for_cleanup()
        .await?
        .into_iter()
        .map(|s| AssignmentSemesterDto {
            id: s.id,
            name: s.display_name(),
            is_active: s.is_active,
        })
        .collect();
    semesters.sort_by_key(|s| !s.is_active);
    let semester_id = selected
        .filter(|id| semesters.iter().any(|s| s.id == *id))
        .or_else(|| semesters.first().map(|s| s.id));
    let assignments = match semester_id {
        Some(id) => candidates(state, id).await?,
        None => Vec::new(),
    };
    Ok(EmptyTeachingAssignmentListDto {
        semesters,
        semester_id,
        assignments,
    })
}

async fn start(
    state: &AssessmentState,
    actor: Uuid,
    id: Uuid,
    semester: Uuid,
    version: &str,
) -> Result<Closure, AppError> {
    if let Some(closure) = repo::find_closure(&state.pool, id).await? {
        return Ok(closure);
    }
    let row = state
        .academic
        .unscheduled_assignments(semester)
        .await?
        .into_iter()
        .find(|row| row.id == id && row.semester_id == semester && row.version == version)
        .ok_or_else(refused)?;
    let class = load_class_scope(state.enrollments.as_ref(), row.classroom_id, semester).await?;
    require_complete(class.roster.len())?;
    repo::close(&state.pool, &row, &class, actor).await
}

pub(super) async fn remove(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    id: Uuid,
    semester: Uuid,
    version: &str,
) -> Result<(), AppError> {
    let closure = start(state, user.user_uuid()?, id, semester, version).await?;
    if closure.semester_id != semester || closure.version != version {
        return Err(refused());
    }
    mark_change_recorded();
    if closure.completed {
        return Ok(());
    }
    let removed = state
        .academic
        .remove_empty_assignment(
            id,
            closure.classroom_id,
            semester,
            version,
            closure.has_other_assignment,
        )
        .await
        .map_err(|_| AppError::service_unavailable("ASSIGNMENT_REMOVAL_PENDING"))?;
    let actor = repo::finish(&state.pool, id, version, removed).await?;
    if !removed {
        return Err(refused());
    }
    if let Some(actor) = actor {
        audit(
            state.audit_log.as_ref(),
            Some(actor.to_string()),
            "teaching-assignments.delete",
            Some(id.to_string()),
            None,
        )
        .await;
    }
    Ok(())
}
