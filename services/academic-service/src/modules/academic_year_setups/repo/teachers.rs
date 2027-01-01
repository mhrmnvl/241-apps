use service_kit::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::Teachers;
use crate::modules::{
    academic_year_setups::domain::{SetupCopyResultDto, SetupPart, SetupRefusalDto},
    classrooms::copy_supervisor_tx,
    teaching_assignments::copy_assignment_tx,
};
use std::collections::HashMap;

#[derive(sqlx::FromRow)]
struct TeacherRow {
    code: String,
    classroom: Option<Uuid>,
    employee: Uuid,
    assigned: Option<Uuid>,
    subject: Option<Uuid>,
    subject_name: Option<String>,
    deleted: bool,
    allowed: bool,
    score: Option<i32>,
}

const HOMEROOMS:&str="SELECT c.code,d.id AS classroom,h.employee_id AS employee,current_teacher.employee_id AS assigned,
    NULL::uuid AS subject,NULL::text AS subject_name,false AS deleted,true AS allowed,NULL::int AS score
    FROM classroom_supervisors h JOIN classrooms c ON c.id=h.classroom_id
    JOIN semesters src ON src.id=h.semester_id AND src.academic_year_id=c.academic_year_id
    JOIN semesters dst ON dst.id=$2
    LEFT JOIN classrooms d ON d.academic_year_id=dst.academic_year_id AND d.grade_id=c.grade_id AND d.code=c.code AND d.deleted_at IS NULL
    LEFT JOIN classroom_supervisors current_teacher ON current_teacher.classroom_id=d.id AND current_teacher.semester_id=$2 AND current_teacher.deleted_at IS NULL
    WHERE h.semester_id=$1 AND h.deleted_at IS NULL AND c.deleted_at IS NULL
    ORDER BY c.code,h.id FOR SHARE OF h,c";

const ASSIGNMENTS:&str="SELECT c.code,d.id AS classroom,a.employee_id AS employee,current_teacher.employee_id AS assigned,
    s.id AS subject,s.name AS subject_name,s.deleted_at IS NOT NULL AS deleted,a.passing_score AS score,
    (curr.id IS NULL OR cs.id IS NOT NULL) AS allowed
    FROM teaching_assignments a JOIN classrooms c ON c.id=a.classroom_id JOIN subjects s ON s.id=a.subject_id
    JOIN semesters src ON src.id=a.semester_id AND src.academic_year_id=c.academic_year_id
    JOIN semesters dst ON dst.id=$2
    LEFT JOIN classrooms d ON d.academic_year_id=dst.academic_year_id AND d.grade_id=c.grade_id AND d.code=c.code AND d.deleted_at IS NULL
    LEFT JOIN grade_academic_years g ON g.grade_id=d.grade_id AND g.academic_year_id=dst.academic_year_id
    LEFT JOIN curricula curr ON curr.id=g.curriculum_id AND curr.deleted_at IS NULL
    LEFT JOIN curriculum_subjects cs ON cs.curriculum_id=curr.id AND cs.subject_id=s.id AND cs.deleted_at IS NULL
    LEFT JOIN LATERAL (SELECT t.employee_id FROM teaching_assignments t
        WHERE t.classroom_id=d.id AND t.semester_id=$2 AND t.subject_id=s.id AND t.deleted_at IS NULL
        ORDER BY (t.employee_id=a.employee_id) DESC,t.id LIMIT 1) current_teacher ON true
    WHERE a.semester_id=$1 AND a.deleted_at IS NULL AND c.deleted_at IS NULL
    ORDER BY c.code,s.name,a.id FOR SHARE OF a,c,s";

impl TeacherRow {
    fn refusal(&self, active: bool) -> Option<&'static str> {
        if self.classroom.is_none() {
            return Some("CLASSROOM_MISSING");
        }
        if self.assigned.is_some() {
            return Some("SUBJECT_HAS_TEACHER");
        }
        if self.deleted {
            return Some("SUBJECT_DELETED");
        }
        if !active {
            return Some("TEACHER_NOT_ACTIVE");
        }
        if !self.allowed {
            return Some("SUBJECT_NOT_IN_CURRICULUM");
        }
        None
    }
}

pub(super) async fn copy(
    tx: &mut Transaction<'_, Postgres>,
    source: Uuid,
    target: Uuid,
    part: SetupPart,
    people: &Teachers,
) -> Result<SetupCopyResultDto, AppError> {
    let sql = if part == SetupPart::HomeroomTeachers {
        HOMEROOMS
    } else {
        ASSIGNMENTS
    };
    let rows: Vec<TeacherRow> = sqlx::query_as(sql)
        .bind(source)
        .bind(target)
        .fetch_all(&mut **tx)
        .await?;
    let mut result = SetupCopyResultDto::default();
    let mut added = HashMap::new();
    for mut row in rows {
        let key = (row.classroom, row.subject);
        row.assigned = row.assigned.or_else(|| added.get(&key).copied());
        if row
            .assigned
            .is_some_and(|id| row.subject.is_none() || id == row.employee)
        {
            result.skipped += 1;
            continue;
        }
        let user = people.get(&row.employee);
        if let Some(reason) = row.refusal(user.is_some_and(|u| u.is_active)) {
            result.refused.push(SetupRefusalDto {
                reason,
                classroom_code: row.code,
                subject_name: row.subject_name,
                teacher_name: user.map(|u| u.name.clone()),
                ..Default::default()
            });
        } else if let Some(classroom) = row.classroom {
            let created = if let Some(subject) = row.subject {
                added.insert(key, row.employee);
                copy_assignment_tx(tx, classroom, row.employee, target, subject, row.score).await?
            } else {
                copy_supervisor_tx(tx, classroom, row.employee, target).await?
            };
            result.record(created);
        }
    }
    Ok(result)
}
