pub(crate) mod commands;
pub(crate) mod empty_assignments;
pub(crate) mod internal_queries;
pub(crate) mod queries;
mod scope;
pub(super) mod year_copy;

use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::teaching_assignments::domain::{
    TeachingAssignmentAcademicYearRefDto, TeachingAssignmentClassroomRefDto,
    TeachingAssignmentDetailDto, TeachingAssignmentDto, TeachingAssignmentEmployeeDto,
    TeachingAssignmentGradeRefDto, TeachingAssignmentSemesterRefDto,
    TeachingAssignmentSubjectRefDto,
};

pub(super) const TEACHING_ASSIGNMENT_COLUMNS: &str = "
        ta.id, ta.employee_id, ta.subject_id, ta.classroom_id, ta.semester_id, ta.passing_score,
        subj.code AS subj_code, subj.name AS subj_name,
        c.code AS c_code, c.name AS c_name, c.grade_id AS c_grade_id,
        c.academic_year_id AS c_academic_year_id, c.capacity AS c_capacity,
        cur.name AS c_curriculum_name,
        g.level AS g_level, g.name AS g_name, g.is_active AS g_is_active,
        s.academic_year_id AS s_academic_year_id, s.type_id AS s_type_id,
        s.start_date AS s_start_date, s.end_date AS s_end_date, s.is_active AS s_is_active,
        ay.id AS ay_id, ay.name AS ay_name, ay.is_active AS ay_is_active
    FROM teaching_assignments ta
    JOIN subjects subj ON subj.id = ta.subject_id
    JOIN classrooms c ON c.id = ta.classroom_id
    JOIN grades g ON g.id = c.grade_id
    JOIN semesters s ON s.id = ta.semester_id
    JOIN academic_years ay ON ay.id = s.academic_year_id
    LEFT JOIN grade_academic_years gay
        ON gay.grade_id = c.grade_id AND gay.academic_year_id = c.academic_year_id
    LEFT JOIN curricula cur
        ON cur.id = gay.curriculum_id AND cur.deleted_at IS NULL
";

pub(super) const DETAIL_SELECT: &str = "
    SELECT
        ta.id, ta.employee_id, ta.classroom_id, ta.subject_id, ta.semester_id,
        subj.code AS subject_code, subj.name AS subject_name,
        c.code AS classroom_code, c.name AS classroom_name,
        c.grade_id AS classroom_grade_id, c.academic_year_id AS classroom_academic_year_id,
        ta.passing_score
    FROM teaching_assignments ta
    JOIN subjects subj ON subj.id = ta.subject_id
    JOIN classrooms c ON c.id = ta.classroom_id
    JOIN grades g ON g.id = c.grade_id
";

#[derive(FromRow)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The query projects independent grade, semester, year, and assignment flags"
)]
pub(crate) struct TeachingAssignmentRow {
    pub id: Uuid,
    pub can_change_scope: bool,
    pub employee_id: Uuid,
    pub subject_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub passing_score: Option<i32>,
    pub subj_code: Option<String>,
    pub subj_name: String,
    pub c_code: String,
    pub c_name: Option<String>,
    pub c_grade_id: Uuid,
    pub c_academic_year_id: Uuid,
    pub c_capacity: i32,
    pub c_curriculum_name: Option<String>,
    pub g_level: i32,
    pub g_name: String,
    pub g_is_active: bool,
    pub s_academic_year_id: Uuid,
    pub s_type_id: Uuid,
    pub s_start_date: Option<jiff_sqlx::Date>,
    pub s_end_date: Option<jiff_sqlx::Date>,
    pub s_is_active: bool,
    pub ay_id: Uuid,
    pub ay_name: String,
    pub ay_is_active: bool,
}

impl TeachingAssignmentRow {
    pub(crate) fn into_dto(
        self,
        employee: Option<TeachingAssignmentEmployeeDto>,
    ) -> TeachingAssignmentDto {
        TeachingAssignmentDto {
            id: self.id,
            can_change_scope: self.can_change_scope,
            employee_id: self.employee_id,
            subject_id: self.subject_id,
            classroom_id: self.classroom_id,
            semester_id: self.semester_id,
            passing_score: self.passing_score,
            employee,
            subject: TeachingAssignmentSubjectRefDto {
                id: self.subject_id,
                code: self.subj_code,
                name: self.subj_name,
            },
            classroom: TeachingAssignmentClassroomRefDto {
                id: self.classroom_id,
                code: self.c_code,
                name: self.c_name,
                grade_id: self.c_grade_id,
                academic_year_id: self.c_academic_year_id,
                capacity: self.c_capacity,
                curriculum_name: self.c_curriculum_name,
                grade: TeachingAssignmentGradeRefDto {
                    id: self.c_grade_id,
                    level: self.g_level,
                    name: self.g_name,
                    is_active: self.g_is_active,
                },
            },
            semester: TeachingAssignmentSemesterRefDto {
                id: self.semester_id,
                academic_year_id: self.s_academic_year_id,
                type_id: self.s_type_id,
                start_date: self.s_start_date.map(jiff_sqlx::Date::to_jiff),
                end_date: self.s_end_date.map(jiff_sqlx::Date::to_jiff),
                is_active: self.s_is_active,
                academic_year: TeachingAssignmentAcademicYearRefDto {
                    id: self.ay_id,
                    name: self.ay_name,
                    is_active: self.ay_is_active,
                },
            },
        }
    }
}

#[derive(FromRow)]
pub(crate) struct TeachingAssignmentDetailRow {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub classroom_id: Uuid,
    pub subject_id: Uuid,
    pub semester_id: Uuid,
    pub subject_code: Option<String>,
    pub subject_name: String,
    pub classroom_code: String,
    pub classroom_name: Option<String>,
    pub classroom_grade_id: Uuid,
    pub classroom_academic_year_id: Uuid,
    pub passing_score: Option<i32>,
}

impl TeachingAssignmentDetailRow {
    pub(crate) fn into_dto(self, employee_user_id: Option<Uuid>) -> TeachingAssignmentDetailDto {
        TeachingAssignmentDetailDto {
            id: self.id,
            employee_id: self.employee_id,
            classroom_id: self.classroom_id,
            subject_id: self.subject_id,
            semester_id: self.semester_id,
            subject_code: self.subject_code,
            subject_name: self.subject_name,
            classroom_code: self.classroom_code,
            classroom_name: self.classroom_name,
            classroom_grade_id: self.classroom_grade_id,
            classroom_academic_year_id: self.classroom_academic_year_id,
            passing_score: self.passing_score,
            employee_user_id,
        }
    }
}
