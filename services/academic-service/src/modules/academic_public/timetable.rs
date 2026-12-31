use std::collections::BTreeMap;

use jiff::civil::Time;
use uuid::Uuid;

use super::domain::classroom_label;
use super::lists::{AcademicPublicDayDto, AcademicPublicSlotDto, AcademicPublicTimetableDto};
use super::subject_groups::cmp_name;
use crate::shared::day::Day;
use crate::shared::time_format::format_hh_mm;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Period {
    pub start: Time,
    pub end: Time,
    pub name: String,
}

#[derive(Debug, Clone)]
pub(crate) struct RawLesson {
    pub classroom_id: Uuid,
    pub classroom_code: String,
    pub classroom_name: Option<String>,
    pub grade_name: String,
    pub grade_level: i32,
    pub day: Day,
    pub period: Period,
}

#[derive(Debug, Clone)]
pub(crate) struct RawBreak {
    pub days: Vec<String>,
    pub period: Period,
}

struct ClassTimetable {
    grade_level: i32,
    label: String,
    days: BTreeMap<Day, Vec<Period>>,
}

fn overlaps(left: &Period, right: &Period) -> bool {
    left.start < right.end && right.start < left.end
}

fn breaks_of(day: Day, breaks: &[RawBreak]) -> Vec<&Period> {
    breaks
        .iter()
        .filter(|item| item.days.is_empty() || item.days.iter().any(|name| name == day.as_str()))
        .map(|item| &item.period)
        .collect()
}

fn build_day(day: Day, lessons: &[Period], breaks: &[RawBreak]) -> AcademicPublicDayDto {
    let breaks = breaks_of(day, breaks);
    let mut periods: Vec<(&Period, bool)> = lessons
        .iter()
        .filter(|lesson| !breaks.iter().any(|item| overlaps(lesson, item)))
        .map(|lesson| (lesson, true))
        .collect();
    periods.extend(breaks.iter().map(|item| (*item, false)));
    periods.sort();
    let slots = (1..)
        .zip(periods)
        .map(|(order, (period, is_lesson))| AcademicPublicSlotDto {
            order,
            start_time: format_hh_mm(period.start),
            end_time: format_hh_mm(period.end),
            name: period.name.clone(),
            is_lesson,
        })
        .collect();
    AcademicPublicDayDto { day, slots }
}

pub(crate) fn build_timetable(
    lessons: Vec<RawLesson>,
    breaks: &[RawBreak],
) -> Vec<AcademicPublicTimetableDto> {
    let mut by_class: BTreeMap<Uuid, ClassTimetable> = BTreeMap::new();
    for lesson in lessons {
        by_class
            .entry(lesson.classroom_id)
            .or_insert_with(|| ClassTimetable {
                grade_level: lesson.grade_level,
                label: classroom_label(
                    &lesson.classroom_code,
                    lesson.classroom_name.as_deref(),
                    &lesson.grade_name,
                ),
                days: BTreeMap::new(),
            })
            .days
            .entry(lesson.day)
            .or_default()
            .push(lesson.period);
    }
    let mut classes: Vec<ClassTimetable> = by_class.into_values().collect();
    classes.sort_by(|left, right| {
        left.grade_level
            .cmp(&right.grade_level)
            .then_with(|| cmp_name(&left.label, &right.label))
    });
    classes
        .into_iter()
        .map(|class| AcademicPublicTimetableDto {
            classroom_name: class.label,
            days: class
                .days
                .iter()
                .map(|(day, periods)| build_day(*day, periods, breaks))
                .collect(),
        })
        .collect()
}
