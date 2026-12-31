use service_kit::error::AppError;
use sqlx::{PgExecutor, Postgres, Transaction};
use uuid::Uuid;

use crate::clients::enrollment_lookup::EnrollmentLookupPort;
use crate::state::AssessmentState;

pub(crate) const CLASS_ROSTER_LIMIT: i64 = 2_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassScope {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub roster: Vec<Uuid>,
}

pub(crate) fn class_locked() -> AppError {
    AppError::conflict("CLASS_LOCKED")
}

async fn has_published_card(
    executor: impl PgExecutor<'_>,
    enrollment_ids: &[Uuid],
) -> Result<bool, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS( \
             SELECT 1 FROM report_cards \
             WHERE enrollment_id = ANY($1) \
               AND is_published = TRUE \
               AND deleted_at IS NULL \
         )",
    )
    .bind(enrollment_ids)
    .fetch_one(executor)
    .await?)
}

pub(crate) async fn load_class_scope(
    enrollments: &dyn EnrollmentLookupPort,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<ClassScope, AppError> {
    let roster = enrollments
        .list_by_classroom(classroom_id, Some(semester_id), Some(CLASS_ROSTER_LIMIT))
        .await?;
    Ok(ClassScope {
        classroom_id,
        semester_id,
        roster: roster.into_iter().map(|e| e.id).collect(),
    })
}

pub(crate) async fn lock_assignment_items_tx(
    tx: &mut Transaction<'_, Postgres>,
    teaching_assignment_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1)::bigint)")
        .bind(teaching_assignment_id.to_string())
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(crate) async fn guard_class_tx(
    tx: &mut Transaction<'_, Postgres>,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("score-class:{classroom_id}:{semester_id}"))
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(crate) async fn is_class_locked_tx(
    tx: &mut Transaction<'_, Postgres>,
    class: &ClassScope,
) -> Result<bool, AppError> {
    guard_class_tx(tx, class.classroom_id, class.semester_id).await?;
    has_published_card(&mut **tx, &class.roster).await
}

pub(crate) async fn ensure_class_unlocked_tx(
    tx: &mut Transaction<'_, Postgres>,
    class: &ClassScope,
) -> Result<(), AppError> {
    if is_class_locked_tx(tx, class).await? {
        return Err(class_locked());
    }
    Ok(())
}

pub(crate) async fn is_classroom_locked(
    state: &AssessmentState,
    enrollment_ids: &[Uuid],
) -> Result<bool, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(false);
    }
    has_published_card(&state.pool, enrollment_ids).await
}

pub(crate) async fn ensure_enrollments_unlocked(
    state: &AssessmentState,
    enrollment_ids: &[Uuid],
) -> Result<(), AppError> {
    if is_classroom_locked(state, enrollment_ids).await? {
        return Err(class_locked());
    }
    Ok(())
}

pub(crate) async fn ensure_classroom_unlocked(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<(), AppError> {
    let class = load_class_scope(state.enrollments.as_ref(), classroom_id, semester_id).await?;
    ensure_enrollments_unlocked(state, &class.roster).await
}

pub(crate) async fn ensure_assignment_unlocked(
    state: &AssessmentState,
    teaching_assignment_id: Uuid,
) -> Result<(), AppError> {
    let closed: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM teaching_assignment_closures WHERE teaching_assignment_id = $1)",
    ).bind(teaching_assignment_id).fetch_one(&state.pool).await?;
    if closed {
        return Err(AppError::conflict("ASSIGNMENT_CLOSED"));
    }
    let assignments = state
        .academic
        .list_teaching_assignments(&[teaching_assignment_id])
        .await?;
    let Some(ta) = assignments.first() else {
        return Ok(());
    };
    ensure_classroom_unlocked(state, ta.classroom_id, ta.semester_id).await
}
