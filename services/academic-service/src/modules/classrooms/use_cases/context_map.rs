use std::collections::HashMap;

use uuid::Uuid;

use crate::modules::classrooms::domain::context::{
    ClassroomBasicRefDto, ClassroomContextClassroomRefDto, ClassroomContextSemesterRefDto,
    ClassroomContextStructureDto, ClassroomContextSubjectDto, ClassroomContextSubjectRefDto,
    ClassroomContextSupervisorDto,
};
use crate::modules::classrooms::domain::{ClassroomAcademicYearRefDto, ClassroomGradeRefDto};
use crate::modules::classrooms::repo::context_queries::{
    ContextStructureRow, ContextSubjectRow, ContextSupervisorRow,
};
use crate::shared::person_refs::{EmployeePersonRef, StudentPersonRef};

macro_rules! semester_ref {
    ($row:expr) => {
        ClassroomContextSemesterRefDto {
            id: $row.semester_id,
            academic_year_id: $row.s_academic_year_id,
            type_id: $row.s_type_id,
            start_date: $row.s_start_date.map(jiff_sqlx::Date::to_jiff),
            end_date: $row.s_end_date.map(jiff_sqlx::Date::to_jiff),
            is_active: $row.s_is_active,
            academic_year: ClassroomAcademicYearRefDto {
                id: $row.ay_id,
                name: $row.ay_name,
                is_active: $row.ay_is_active,
            },
        }
    };
}

macro_rules! basic_classroom {
    ($row:expr) => {
        ClassroomBasicRefDto {
            id: $row.classroom_id,
            grade_id: $row.c_grade_id,
            academic_year_id: $row.c_academic_year_id,
            code: $row.c_code,
            name: $row.c_name,
            capacity: $row.c_capacity,
            is_active: $row.c_is_active,
        }
    };
}

pub(crate) fn map_structure(
    row: ContextStructureRow,
    students: &HashMap<Uuid, StudentPersonRef>,
) -> ClassroomContextStructureDto {
    let president = row.president_id.and_then(|id| students.get(&id).cloned());
    let vice_president = row
        .vice_president_id
        .and_then(|id| students.get(&id).cloned());
    let secretary = row.secretary_id.and_then(|id| students.get(&id).cloned());
    let treasurer = row.treasurer_id.and_then(|id| students.get(&id).cloned());
    ClassroomContextStructureDto {
        id: row.id,
        classroom_id: row.classroom_id,
        semester_id: row.semester_id,
        president_id: row.president_id,
        vice_president_id: row.vice_president_id,
        secretary_id: row.secretary_id,
        treasurer_id: row.treasurer_id,
        classroom: basic_classroom!(row),
        semester: semester_ref!(row),
        president,
        vice_president,
        secretary,
        treasurer,
    }
}

pub(crate) fn map_supervisor(
    row: ContextSupervisorRow,
    employees: &HashMap<Uuid, EmployeePersonRef>,
) -> ClassroomContextSupervisorDto {
    let employee = employees.get(&row.employee_id).cloned();
    ClassroomContextSupervisorDto {
        id: row.id,
        classroom_id: row.classroom_id,
        employee_id: row.employee_id,
        semester_id: row.semester_id,
        classroom: basic_classroom!(row),
        semester: semester_ref!(row),
        employee,
    }
}

pub(crate) fn map_subject(
    row: ContextSubjectRow,
    employees: &HashMap<Uuid, EmployeePersonRef>,
) -> ClassroomContextSubjectDto {
    let employee = employees.get(&row.employee_id).cloned();
    ClassroomContextSubjectDto {
        id: row.id,
        employee_id: row.employee_id,
        subject_id: row.subject_id,
        classroom_id: row.classroom_id,
        semester_id: row.semester_id,
        passing_score: row.passing_score,
        employee,
        subject: ClassroomContextSubjectRefDto {
            id: row.subject_id,
            code: row.subj_code,
            name: row.subj_name,
        },
        classroom: ClassroomContextClassroomRefDto {
            id: row.classroom_id,
            code: row.c_code,
            name: row.c_name,
            grade_id: row.c_grade_id,
            academic_year_id: row.c_academic_year_id,
            capacity: row.c_capacity,
            grade: ClassroomGradeRefDto {
                id: row.c_grade_id,
                level: row.g_level,
                name: row.g_name,
                is_active: row.g_is_active,
            },
        },
        semester: semester_ref!(row),
    }
}
