use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_rooms::domain::{AssignSeatInput, ExamRoom};
use crate::modules::exam_rooms::dtos::{
    GenerateSeatRulesInput, GenerateSeatStudentInput, GenerateSeatsMode, GenerateSeatsRequest,
    GenerateSeatsResponseDto,
};
use crate::modules::exam_rooms::repo;
use crate::modules::exam_rooms::seat_generate::{
    PlanRoom, PlanStudent, SeatPlan, SeatRules, generate_seat_plan_with_layouts,
};
use crate::state::ExamState;

use super::directory::{
    StudentDirectoryEntry, resolve_classroom_levels, resolve_student_directory,
};

const MAX_GENERATE_STUDENTS: usize = 1_000;

fn parse_rules(
    event_id: Uuid,
    input: Option<GenerateSeatRulesInput>,
) -> Result<SeatRules, AppError> {
    let mut rules = SeatRules::defaults_with_seed(event_id.to_string());
    let Some(req) = input else {
        return Ok(rules);
    };
    rules.order = req.order.unwrap_or(rules.order);
    rules.separate_gender = req.separate_gender.unwrap_or(rules.separate_gender);
    rules.spread_grades = req.spread_grades.unwrap_or(rules.spread_grades);
    rules.spread_classrooms = req.spread_classrooms.unwrap_or(rules.spread_classrooms);
    if let Some(lanes) = req.lanes_per_side {
        if !(1..=10).contains(&lanes) {
            return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
                .with("field", "lanesPerSide")
                .with("min", 1)
                .with("max", 10));
        }
        rules.lanes_per_side = usize::try_from(lanes).unwrap_or(4);
    }
    if let Some(seed) = req.seed {
        if !(1..=100).contains(&seed.chars().count()) {
            return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
                .with("field", "seed")
                .with("min", 1)
                .with("max", 100));
        }
        rules.seed = seed;
    }
    Ok(rules)
}

fn partition_students(
    inputs: Vec<GenerateSeatStudentInput>,
    refs: &HashMap<Uuid, StudentDirectoryEntry>,
    levels: &HashMap<Uuid, i32>,
    held_elsewhere: &HashSet<Uuid>,
) -> (Vec<PlanStudent>, Vec<PlanStudent>) {
    let (mut placeable, mut unplaceable) = (Vec::new(), Vec::new());
    for item in inputs {
        let info = refs.get(&item.student_id);
        let level = levels.get(&item.classroom_id).copied();
        let entry = PlanStudent {
            student_id: item.student_id,
            classroom_id: item.classroom_id,
            grade_level: level.unwrap_or(0),
            gender: info.and_then(|e| e.gender),
            name: info.and_then(|e| e.name.clone()).unwrap_or_default(),
        };
        if info.is_none() || level.is_none() || held_elsewhere.contains(&item.student_id) {
            unplaceable.push(entry);
        } else {
            placeable.push(entry);
        }
    }
    (placeable, unplaceable)
}

async fn load_picked_rooms(
    state: &ExamState,
    event_id: Uuid,
    room_ids: Option<&[Uuid]>,
) -> Result<Vec<ExamRoom>, AppError> {
    if repo::events::find_event_by_id(&state.pool, event_id)
        .await?
        .is_none()
    {
        return Err(AppError::not_found("EXAM_EVENT_NOT_FOUND"));
    }
    let all_rooms = repo::rooms::list_rooms_by_event(&state.pool, event_id).await?;
    let picked: Vec<ExamRoom> = match room_ids {
        Some(filter) => all_rooms
            .into_iter()
            .filter(|r| filter.contains(&r.id))
            .collect(),
        None => all_rooms,
    };
    if picked.is_empty() {
        return Err(AppError::not_found("EXAM_ROOM_NOT_FOUND"));
    }
    Ok(picked)
}

async fn persist_if_applied(
    state: &ExamState,
    event_id: Uuid,
    picked_ids: &[Uuid],
    plan: &SeatPlan,
    replace_existing: bool,
) -> Result<(), AppError> {
    let to_write: Vec<AssignSeatInput> = plan
        .seats
        .iter()
        .map(|s| AssignSeatInput {
            room_id: s.room_id,
            event_id,
            student_id: s.student_id,
            classroom_id: s.classroom_id,
            seat_number: i32::try_from(s.desk).unwrap_or(i32::MAX),
        })
        .collect();
    repo::seats::replace_seats_checked(
        &state.pool,
        event_id,
        picked_ids,
        &to_write,
        replace_existing,
    )
    .await
}

async fn run_seat_planner(
    picked: &[ExamRoom],
    placeable: Vec<PlanStudent>,
    unplaceable: Vec<PlanStudent>,
    rules: SeatRules,
) -> Result<
    (
        SeatPlan,
        Vec<crate::modules::exam_rooms::seat_layout::SeatLayout>,
    ),
    AppError,
> {
    let plan_rooms: Vec<PlanRoom> = picked
        .iter()
        .map(|r| PlanRoom {
            room_id: r.id,
            code: r.code.clone(),
            capacity: usize::try_from(r.capacity).unwrap_or(0),
        })
        .collect();
    let (mut plan, layouts) = tokio::task::spawn_blocking(move || {
        generate_seat_plan_with_layouts(&placeable, &plan_rooms, &rules)
    })
    .await
    .map_err(|err| AppError::internal(format!("seat planner task failed: {err}")))?;
    plan.unseated.extend(unplaceable);
    Ok((plan, layouts))
}

pub(crate) async fn generate_seats(
    state: &ExamState,
    event_id: Uuid,
    req: GenerateSeatsRequest,
) -> Result<GenerateSeatsResponseDto, AppError> {
    if req.students.len() > MAX_GENERATE_STUDENTS {
        return Err(
            AppError::bad_request("TOO_MANY_STUDENTS_TO_SEAT").with("max", MAX_GENERATE_STUDENTS)
        );
    }
    let rules = parse_rules(event_id, req.rules)?;
    let picked = load_picked_rooms(state, event_id, req.room_ids.as_deref()).await?;
    let picked_ids: Vec<Uuid> = picked.iter().map(|r| r.id).collect();
    let held_elsewhere: HashSet<Uuid> = repo::seats::list_seats_by_event(&state.pool, event_id)
        .await?
        .into_iter()
        .filter(|s| !picked_ids.contains(&s.room_id))
        .map(|s| s.student_id)
        .collect();
    let s_ids: Vec<Uuid> = req.students.iter().map(|s| s.student_id).collect();
    let c_ids: Vec<Uuid> = req.students.iter().map(|s| s.classroom_id).collect();
    let (refs, levels) = tokio::try_join!(
        resolve_student_directory(state, &s_ids),
        resolve_classroom_levels(state, &c_ids)
    )?;
    let (placeable, unplaceable) =
        partition_students(req.students, &refs, &levels, &held_elsewhere);
    let (plan, layouts) = run_seat_planner(&picked, placeable, unplaceable, rules).await?;
    let applied = req.mode == GenerateSeatsMode::Apply;
    if applied {
        persist_if_applied(
            state,
            event_id,
            &picked_ids,
            &plan,
            req.replace_existing.unwrap_or(false),
        )
        .await?;
    }
    Ok(GenerateSeatsResponseDto::from_plan(
        applied, picked, layouts, plan,
    ))
}
