use std::collections::{HashMap, HashSet};

use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, Refusal};
use uuid::Uuid;

use crate::modules::exam_activities::domain::{
    ActivityReadiness, ExamDeliveryMode, NamedActivity, ReadinessCheck, ReadinessKey,
    parse_jakarta_day_range,
};
use crate::modules::exam_activities::dtos::ActivityReadinessQuery;
use crate::modules::exam_activities::repo;
use crate::modules::exam_activities::repo::readiness::EventRoomsSnapshot;
use crate::platform::academic::ClassroomDetail;
use crate::state::ExamState;

use super::read::list_named_with_semester;
use super::readiness_rooms::{evaluate_room_checks, package_check, schedules_check};

async fn load_grade_students(
    state: &ExamState,
    semester_id: Uuid,
    grade_rooms: &[Uuid],
    roster_cache: &mut HashMap<Uuid, Vec<Uuid>>,
) -> Result<HashSet<Uuid>, AppError> {
    let mut students = HashSet::new();
    for &cid in grade_rooms {
        if let Some(ids) = roster_cache.get(&cid) {
            students.extend(ids.iter().copied());
        } else {
            let ids: Vec<Uuid> = state
                .student
                .list_active_enrollments_by_classroom(cid, semester_id)
                .await?
                .into_iter()
                .map(|e| e.student_id)
                .collect();
            students.extend(ids.iter().copied());
            roster_cache.insert(cid, ids);
        }
    }
    Ok(students)
}

async fn load_cached_event<'a>(
    state: &ExamState,
    event_id: Uuid,
    event_cache: &'a mut HashMap<Uuid, EventRoomsSnapshot>,
) -> Result<&'a EventRoomsSnapshot, AppError> {
    if let std::collections::hash_map::Entry::Vacant(slot) = event_cache.entry(event_id) {
        let loaded = repo::readiness::load_event_rooms(&state.pool, event_id).await?;
        slot.insert(loaded);
    }
    event_cache
        .get(&event_id)
        .ok_or_else(|| AppError::internal("missing cached event snapshot"))
}

async fn build_checks(
    state: &ExamState,
    row: &NamedActivity,
    semester_id: Uuid,
    grade_classrooms: &[Uuid],
    roster_cache: &mut HashMap<Uuid, Vec<Uuid>>,
    event_cache: &mut HashMap<Uuid, EventRoomsSnapshot>,
) -> Result<Vec<ReadinessCheck>, AppError> {
    let activity = &row.activity;
    let mut checks = Vec::new();
    if activity.delivery_mode == ExamDeliveryMode::Online {
        checks.push(package_check(state, activity.package_id).await?);
    }
    checks.push(schedules_check(state, activity.id, grade_classrooms).await?);
    if let Some(event_id) = activity.event_id {
        let students =
            load_grade_students(state, semester_id, grade_classrooms, roster_cache).await?;
        let event = load_cached_event(state, event_id, event_cache).await?;
        let room_set: HashSet<Uuid> = grade_classrooms.iter().copied().collect();
        checks.extend(
            evaluate_room_checks(
                state,
                activity.starts_at,
                semester_id,
                &room_set,
                &students,
                event,
            )
            .await,
        );
    }
    checks.push(ReadinessCheck {
        key: ReadinessKey::LateTolerance,
        ok: true,
        detail: Refusal::new("LATE_TOLERANCE")
            .with("minutes", activity.policy.late_tolerance_minutes),
    });
    Ok(checks)
}

async fn evaluate_row(
    state: &ExamState,
    row: NamedActivity,
    semester_id: Uuid,
    classrooms: &[ClassroomDetail],
    roster_cache: &mut HashMap<Uuid, Vec<Uuid>>,
    event_cache: &mut HashMap<Uuid, EventRoomsSnapshot>,
) -> Result<ActivityReadiness, AppError> {
    let grade_rooms: Vec<Uuid> = classrooms
        .iter()
        .filter(|c| c.grade_id == row.activity.grade_id)
        .map(|c| c.id)
        .collect();
    let checks = build_checks(
        state,
        &row,
        semester_id,
        &grade_rooms,
        roster_cache,
        event_cache,
    )
    .await?;
    Ok(ActivityReadiness {
        activity_id: row.activity.id,
        subject_name: row.subject_name,
        grade_name: row.grade_name,
        starts_at: row.activity.starts_at,
        delivery_mode: row.activity.delivery_mode,
        checks,
    })
}

pub(crate) async fn get_activity_readiness(
    state: &ExamState,
    user: &AuthenticatedUser,
    query: ActivityReadinessQuery,
) -> Result<Vec<ActivityReadiness>, AppError> {
    let (from, to_exclusive) = parse_jakarta_day_range(&query.date, &state.tz)?;
    let Some((semester, named)) = list_named_with_semester(state, user, None).await? else {
        return Ok(Vec::new());
    };
    let rows: Vec<NamedActivity> = named
        .into_iter()
        .filter(|row| {
            row.activity.starts_at >= from
                && row.activity.starts_at < to_exclusive
                && (query.event_id.is_none() || row.activity.event_id == query.event_id)
        })
        .collect();
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let classrooms = state
        .academic
        .classrooms_of_year(semester.academic_year_id)
        .await?;
    let mut roster_cache: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    let mut event_cache: HashMap<Uuid, EventRoomsSnapshot> = HashMap::new();
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(
            evaluate_row(
                state,
                row,
                semester.id,
                &classrooms,
                &mut roster_cache,
                &mut event_cache,
            )
            .await?,
        );
    }
    Ok(out)
}
