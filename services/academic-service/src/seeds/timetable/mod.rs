pub mod algo;
mod runner;
mod schedule_sync;
mod teaching_plan;

pub use algo::{
    ClassAssignmentInput, ClassTimetableInput, TEACHING_DAYS, TimetablePeriod, TimetableRow,
    blocked_lesson_periods, build_timetable, employee_ids_from_env, parse_employee_ids,
    plan_teaching,
};
pub use runner::{TimetableSeedReport, run};
