use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::BuildHasher;

use uuid::Uuid;

use crate::shared::day::Day;

pub const TEACHING_DAYS: [Day; 6] = [
    Day::Monday,
    Day::Tuesday,
    Day::Wednesday,
    Day::Thursday,
    Day::Friday,
    Day::Saturday,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimetablePeriod {
    pub id: Uuid,
    pub start_minutes: u32,
    pub end_minutes: u32,
    pub is_lesson: bool,
    pub days: Vec<Day>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassAssignmentInput {
    pub id: Uuid,
    pub employee_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassTimetableInput {
    pub classroom_id: Uuid,
    pub assignments: Vec<ClassAssignmentInput>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimetableRow {
    pub assignment_id: Uuid,
    pub day: Day,
    pub time_slot_id: Uuid,
}

fn happens_on(period: &TimetablePeriod, day: Day) -> bool {
    period.days.is_empty() || period.days.contains(&day)
}

fn overlaps(a: &TimetablePeriod, b: &TimetablePeriod) -> bool {
    a.start_minutes < b.end_minutes && b.start_minutes < a.end_minutes
}

pub fn blocked_lesson_periods(
    periods: &[TimetablePeriod],
    days: &[Day],
) -> HashMap<Day, HashSet<Uuid>> {
    let lessons: Vec<&TimetablePeriod> = periods.iter().filter(|p| p.is_lesson).collect();
    let interruptions: Vec<&TimetablePeriod> = periods.iter().filter(|p| !p.is_lesson).collect();

    days.iter()
        .map(|&day| {
            let blocked: HashSet<Uuid> = lessons
                .iter()
                .filter(|lesson| {
                    happens_on(lesson, day)
                        && interruptions
                            .iter()
                            .any(|other| happens_on(other, day) && overlaps(lesson, other))
                })
                .map(|lesson| lesson.id)
                .collect();
            (day, blocked)
        })
        .collect()
}

pub fn plan_teaching(
    classroom_ids: &[Uuid],
    subject_ids: &[Uuid],
    employee_ids: &[Uuid],
) -> BTreeMap<(Uuid, Uuid), Uuid> {
    let mut plan = BTreeMap::new();
    if classroom_ids.is_empty() || subject_ids.is_empty() || employee_ids.is_empty() {
        return plan;
    }
    let mut staff_by_subject: Vec<Vec<Uuid>> = vec![Vec::new(); subject_ids.len()];
    for (index, &employee_id) in employee_ids.iter().enumerate() {
        if let Some(bucket) = staff_by_subject.get_mut(index % subject_ids.len()) {
            bucket.push(employee_id);
        }
    }
    for (&subject_id, staff) in subject_ids.iter().zip(&staff_by_subject) {
        if staff.is_empty() {
            continue;
        }
        for (index, &classroom_id) in classroom_ids.iter().enumerate() {
            if let Some(&employee_id) = staff.get(index % staff.len()) {
                plan.insert((classroom_id, subject_id), employee_id);
            }
        }
    }
    plan
}

fn pick_candidate(
    assignments: &[ClassAssignmentInput],
    taught: &HashMap<Uuid, usize>,
    placed_today: &HashSet<Uuid>,
    employee_busy: &HashSet<(Uuid, Day, Uuid)>,
    day: Day,
    slot_id: Uuid,
) -> Option<(Uuid, Uuid)> {
    assignments
        .iter()
        .filter(|a| !placed_today.contains(&a.id))
        .filter(|a| !employee_busy.contains(&(a.employee_id, day, slot_id)))
        .min_by(|a, b| {
            let count_a = taught.get(&a.id).copied().unwrap_or(0);
            let count_b = taught.get(&b.id).copied().unwrap_or(0);
            count_a.cmp(&count_b).then_with(|| a.id.cmp(&b.id))
        })
        .map(|a| (a.id, a.employee_id))
}

pub fn build_timetable<S1: BuildHasher, S2: BuildHasher>(
    classes: &[ClassTimetableInput],
    days: &[Day],
    lesson_slot_ids: &[Uuid],
    blocked_by_day: &HashMap<Day, HashSet<Uuid, S2>, S1>,
) -> Vec<TimetableRow> {
    let mut rows = Vec::new();
    let mut employee_busy: HashSet<(Uuid, Day, Uuid)> = HashSet::new();

    for cls in classes {
        let mut taught: HashMap<Uuid, usize> =
            cls.assignments.iter().map(|a| (a.id, 0usize)).collect();
        let mut placed_by_day: HashMap<Day, HashSet<Uuid>> =
            days.iter().map(|&d| (d, HashSet::new())).collect();

        for &slot_id in lesson_slot_ids {
            for &day in days {
                if blocked_by_day
                    .get(&day)
                    .is_some_and(|set| set.contains(&slot_id))
                {
                    continue;
                }
                let Some(today) = placed_by_day.get_mut(&day) else {
                    continue;
                };
                let Some((assignment_id, employee_id)) = pick_candidate(
                    &cls.assignments,
                    &taught,
                    today,
                    &employee_busy,
                    day,
                    slot_id,
                ) else {
                    continue;
                };
                rows.push(TimetableRow {
                    assignment_id,
                    day,
                    time_slot_id: slot_id,
                });
                *taught.entry(assignment_id).or_insert(0) += 1;
                today.insert(assignment_id);
                employee_busy.insert((employee_id, day, slot_id));
            }
        }
    }

    rows
}

pub fn dedup_preserve_order(ids: &[Uuid]) -> Vec<Uuid> {
    let mut seen = HashSet::with_capacity(ids.len());
    ids.iter().copied().filter(|id| seen.insert(*id)).collect()
}

pub fn parse_employee_ids(raw: &str) -> Result<Vec<Uuid>, String> {
    let mut ids = Vec::new();
    for token in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let id = Uuid::parse_str(token)
            .map_err(|_| format!("invalid UUID in SEED_EMPLOYEE_IDS: {token}"))?;
        ids.push(id);
    }
    let unique = dedup_preserve_order(&ids);
    if unique.is_empty() {
        return Err("SEED_EMPLOYEE_IDS must contain at least one employee UUID".to_owned());
    }
    Ok(unique)
}

pub fn employee_ids_from_env() -> Result<Vec<Uuid>, Box<dyn std::error::Error>> {
    let raw = std::env::var("SEED_EMPLOYEE_IDS")
        .map_err(|_| "SEED_EMPLOYEE_IDS must be set to a comma-separated list of employee UUIDs")?;
    parse_employee_ids(&raw).map_err(Into::into)
}
