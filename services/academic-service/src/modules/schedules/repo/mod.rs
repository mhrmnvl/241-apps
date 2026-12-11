pub(crate) mod batch_repo;
mod batch_ta_repo;
pub(crate) mod internal_queries;
pub(crate) mod schedule_commands;
pub(crate) mod schedule_conflicts;
pub(crate) mod schedule_queries;
pub(crate) mod time_slot_repo;
pub(crate) mod time_slot_type_repo;

use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::schedules::domain::schedule_dtos::{
    ScheduleClassroomRefDto, ScheduleConflictInfo, ScheduleDto, ScheduleGradeRefDto,
    ScheduleSubjectRefDto, ScheduleTeachingAssignmentDto, ScheduleTimeSlotRefDto,
};
use crate::shared::day::Day;
use crate::shared::person_refs::EmployeePersonRef;
use crate::shared::time_format::format_hh_mm;

pub(super) const LIVE_SCHEDULE_PREDICATE: &str = "
    sch.deleted_at IS NULL
    AND ta.deleted_at IS NULL
    AND c.deleted_at IS NULL
    AND g.deleted_at IS NULL
    AND s.deleted_at IS NULL
    AND ay.deleted_at IS NULL
    AND subj.deleted_at IS NULL
    AND ts.deleted_at IS NULL
";

pub(super) const DAY_ORDER_SQL: &str = "
    CASE sch.day
        WHEN 'MONDAY' THEN 1
        WHEN 'TUESDAY' THEN 2
        WHEN 'WEDNESDAY' THEN 3
        WHEN 'THURSDAY' THEN 4
        WHEN 'FRIDAY' THEN 5
        WHEN 'SATURDAY' THEN 6
        ELSE 7
    END ASC, ts.\"order\" ASC, sch.id ASC
";

pub(super) const CONFLICT_SELECT: &str = "
    SELECT
        ta.employee_id, subj.name AS subject_name, c.code AS classroom_code,
        sch.day, ts.name AS time_slot_name
    FROM schedules sch
    JOIN teaching_assignments ta ON ta.id = sch.teaching_assignment_id
    JOIN subjects subj ON subj.id = ta.subject_id
    JOIN classrooms c ON c.id = ta.classroom_id
    JOIN grades g ON g.id = c.grade_id
    JOIN semesters s ON s.id = ta.semester_id
    JOIN academic_years ay ON ay.id = s.academic_year_id
    JOIN time_slots ts ON ts.id = sch.time_slot_id
";

pub(super) const SCHEDULE_SELECT: &str = "
    SELECT
        sch.id, sch.teaching_assignment_id, sch.time_slot_id, sch.day, sch.room,
        ta.employee_id, ta.classroom_id, ta.subject_id, ta.semester_id,
        subj.code AS subj_code, subj.name AS subj_name,
        c.code AS c_code, c.name AS c_name, c.grade_id AS c_grade_id,
        c.academic_year_id AS c_academic_year_id, c.capacity AS c_capacity,
        g.level AS g_level, g.name AS g_name, g.is_active AS g_is_active,
        ts.name AS ts_name, ts.start_time AS ts_start_time,
        ts.end_time AS ts_end_time, ts.\"order\" AS ts_order, ts.type_id AS ts_type_id
    FROM schedules sch
    JOIN teaching_assignments ta ON ta.id = sch.teaching_assignment_id
    JOIN subjects subj ON subj.id = ta.subject_id
    JOIN classrooms c ON c.id = ta.classroom_id
    JOIN grades g ON g.id = c.grade_id
    JOIN semesters s ON s.id = ta.semester_id
    JOIN academic_years ay ON ay.id = s.academic_year_id
    JOIN time_slots ts ON ts.id = sch.time_slot_id
";

#[derive(FromRow)]
pub(crate) struct ScheduleRow {
    pub id: Uuid,
    pub teaching_assignment_id: Uuid,
    pub time_slot_id: Uuid,
    pub day: String,
    pub room: Option<String>,
    pub employee_id: Uuid,
    pub classroom_id: Uuid,
    pub subject_id: Uuid,
    pub semester_id: Uuid,
    pub subj_code: Option<String>,
    pub subj_name: String,
    pub c_code: String,
    pub c_name: Option<String>,
    pub c_grade_id: Uuid,
    pub c_academic_year_id: Uuid,
    pub c_capacity: i32,
    pub g_level: i32,
    pub g_name: String,
    pub g_is_active: bool,
    pub ts_name: String,
    pub ts_start_time: jiff_sqlx::Time,
    pub ts_end_time: jiff_sqlx::Time,
    pub ts_order: i32,
    pub ts_type_id: Uuid,
}

impl ScheduleRow {
    pub(crate) fn into_dto(
        self,
        employee: Option<EmployeePersonRef>,
    ) -> Result<ScheduleDto, AppError> {
        let day = Day::from_db(&self.day)?;
        Ok(ScheduleDto {
            id: self.id,
            teaching_assignment_id: self.teaching_assignment_id,
            time_slot_id: self.time_slot_id,
            day,
            room: self.room,
            teaching_assignment: ScheduleTeachingAssignmentDto {
                id: self.teaching_assignment_id,
                employee_id: self.employee_id,
                classroom_id: self.classroom_id,
                subject_id: self.subject_id,
                semester_id: self.semester_id,
                subject: ScheduleSubjectRefDto {
                    id: self.subject_id,
                    code: self.subj_code,
                    name: self.subj_name,
                },
                classroom: ScheduleClassroomRefDto {
                    id: self.classroom_id,
                    code: self.c_code,
                    name: self.c_name,
                    grade_id: self.c_grade_id,
                    academic_year_id: self.c_academic_year_id,
                    capacity: self.c_capacity,
                    grade: ScheduleGradeRefDto {
                        id: self.c_grade_id,
                        level: self.g_level,
                        name: self.g_name,
                        is_active: self.g_is_active,
                    },
                },
                employee,
            },
            time_slot: ScheduleTimeSlotRefDto {
                id: self.time_slot_id,
                name: self.ts_name,
                start_time: format_hh_mm(self.ts_start_time.to_jiff()),
                end_time: format_hh_mm(self.ts_end_time.to_jiff()),
                order: self.ts_order,
                type_id: self.ts_type_id,
            },
        })
    }
}

#[derive(FromRow)]
pub(crate) struct ScheduleConflictRow {
    pub employee_id: Uuid,
    pub subject_name: String,
    pub classroom_code: String,
    pub day: String,
    pub time_slot_name: String,
}

impl ScheduleConflictRow {
    pub(crate) fn into_info(self) -> Result<ScheduleConflictInfo, AppError> {
        Ok(ScheduleConflictInfo {
            employee_id: self.employee_id,
            subject_name: self.subject_name,
            classroom_code: self.classroom_code,
            day: Day::from_db(&self.day)?,
            time_slot_name: self.time_slot_name,
        })
    }
}

#[expect(
    clippy::struct_field_names,
    reason = "fields map to SQL foreign keys employee_id, classroom_id, and semester_id"
)]
#[derive(FromRow)]
pub(crate) struct TeachingAssignmentBrief {
    pub employee_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
}
