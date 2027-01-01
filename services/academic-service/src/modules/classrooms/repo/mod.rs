pub(crate) mod commands;
pub(crate) mod context_queries;
pub(crate) mod internal_queries;
pub(crate) mod queries;
pub(crate) mod structures_repo;
pub(crate) mod supervisor_queries;
pub(crate) mod supervisors_repo;
pub(super) mod year_copy;

use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::classrooms::domain::{
    ClassroomAcademicYearRefDto, ClassroomDetailDto, ClassroomDto, ClassroomGradeRefDto,
    ClassroomSummaryDto,
};
use crate::shared::classroom_display::classroom_display_name;

pub(crate) const CLASSROOM_JOINED_SELECT: &str = "
    SELECT
        c.id,
        c.grade_id,
        c.academic_year_id,
        c.code,
        c.name,
        c.capacity,
        c.is_active,
        g.level AS grade_level,
        g.name AS grade_name,
        g.is_active AS grade_is_active,
        ay.name AS academic_year_name,
        ay.is_active AS academic_year_is_active
    FROM classrooms c
    JOIN grades g ON g.id = c.grade_id
    JOIN academic_years ay ON ay.id = c.academic_year_id
";

pub(crate) const CLASSROOM_DETAIL_SELECT: &str = "
    SELECT
        c.id,
        c.code,
        c.name,
        c.grade_id,
        c.academic_year_id,
        c.capacity,
        g.level AS grade_level,
        g.name AS grade_name
    FROM classrooms c
    JOIN grades g ON g.id = c.grade_id
";

#[derive(FromRow)]
pub(crate) struct ClassroomJoinedRow {
    pub id: Uuid,
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    pub code: String,
    pub name: Option<String>,
    pub capacity: i32,
    pub is_active: bool,
    pub grade_level: i32,
    pub grade_name: String,
    pub grade_is_active: bool,
    pub academic_year_name: String,
    pub academic_year_is_active: bool,
}

impl From<ClassroomJoinedRow> for ClassroomDto {
    fn from(row: ClassroomJoinedRow) -> Self {
        let display_name =
            classroom_display_name(Some(&row.code), row.name.as_deref(), Some(&row.grade_name));
        Self {
            id: row.id,
            grade_id: row.grade_id,
            academic_year_id: row.academic_year_id,
            code: row.code,
            name: row.name,
            capacity: row.capacity,
            is_active: row.is_active,
            display_name,
            grade: ClassroomGradeRefDto {
                id: row.grade_id,
                level: row.grade_level,
                name: row.grade_name,
                is_active: row.grade_is_active,
            },
            academic_year: ClassroomAcademicYearRefDto {
                id: row.academic_year_id,
                name: row.academic_year_name,
                is_active: row.academic_year_is_active,
            },
            classroom_supervisors: Vec::new(),
        }
    }
}

#[derive(FromRow)]
pub(crate) struct SupervisorRow {
    pub id: Uuid,
    pub classroom_id: Uuid,
    pub employee_id: Uuid,
    pub semester_id: Uuid,
}

#[derive(FromRow)]
pub(crate) struct ClassroomDetailRow {
    pub id: Uuid,
    pub code: String,
    pub name: Option<String>,
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    pub capacity: i32,
    pub grade_level: Option<i32>,
    pub grade_name: Option<String>,
}

impl From<ClassroomDetailRow> for ClassroomDetailDto {
    fn from(row: ClassroomDetailRow) -> Self {
        let display_name = classroom_display_name(
            Some(&row.code),
            row.name.as_deref(),
            row.grade_name.as_deref(),
        );
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
            display_name,
            grade_id: row.grade_id,
            academic_year_id: row.academic_year_id,
            capacity: row.capacity,
            grade_level: row.grade_level,
            grade_name: row.grade_name,
        }
    }
}

#[derive(FromRow)]
pub(crate) struct ClassroomSummaryRow {
    pub id: Uuid,
    pub code: String,
    pub name: Option<String>,
}

impl From<ClassroomSummaryRow> for ClassroomSummaryDto {
    fn from(row: ClassroomSummaryRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
        }
    }
}
