use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::references::dto::{
    EmployeeReferenceDto, SearchStudentsQuery, StudentContextDto, StudentReferenceDto,
};
use crate::platform::student_lookup::{StudentPersonalDataPartyRef, StudentSearchQuery};
use crate::state::CounselingState;

fn clean_opt(raw: Option<String>) -> Option<String> {
    raw.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

fn clean_party_name(party: Option<StudentPersonalDataPartyRef>) -> Option<String> {
    party.and_then(|p| clean_opt(Some(p.name)))
}

pub(super) async fn search_students(
    state: &CounselingState,
    query: SearchStudentsQuery,
) -> Result<Vec<StudentReferenceDto>, AppError> {
    let limit = query.limit.unwrap_or(20).clamp(1, 50);
    let rows = state
        .student_lookup
        .search(StudentSearchQuery {
            search: query.search,
            limit: Some(limit),
        })
        .await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let (directory, classrooms) = tokio::try_join!(
        state.student_lookup.list_active_directory(),
        state.academic_lookup.list_classrooms(),
    )?;
    let dir_map: HashMap<Uuid, Uuid> = directory
        .into_iter()
        .filter_map(|d| d.active_classroom_id.map(|cid| (d.id, cid)))
        .collect();
    let cls_map: HashMap<Uuid, String> = classrooms
        .into_iter()
        .filter_map(|c| clean_opt(Some(c.name)).map(|n| (c.id, n)))
        .collect();
    Ok(rows
        .into_iter()
        .map(|row| {
            let classroom_id = dir_map.get(&row.id).copied();
            let classroom_name = classroom_id.and_then(|cid| cls_map.get(&cid).cloned());
            StudentReferenceDto {
                id: row.id,
                user_id: row.user_id,
                nis: row.nis,
                nisn: row.nisn,
                status: row.status,
                full_name: row.full_name,
                grade_id: row.grade_id,
                grade_name: row.grade_name,
                classroom_id,
                classroom_name,
            }
        })
        .collect())
}

fn extract_classroom(
    student_id: Uuid,
    directory: Vec<crate::platform::student_lookup::StudentDirectoryRef>,
    classrooms: Vec<crate::platform::academic_lookup::ClassroomRef>,
) -> (Option<Uuid>, Option<String>) {
    let classroom_id = directory
        .into_iter()
        .find(|d| d.id == student_id)
        .and_then(|d| d.active_classroom_id);
    let classroom_name = classroom_id.and_then(|cid| {
        classrooms
            .into_iter()
            .find(|c| c.id == cid)
            .and_then(|c| clean_opt(Some(c.name)))
    });
    (classroom_id, classroom_name)
}

pub(super) async fn get_student_context(
    state: &CounselingState,
    student_id: Uuid,
) -> Result<StudentContextDto, AppError> {
    let student_ids = [student_id];
    let students = state.student_lookup.by_ids(&student_ids).await?;
    let student = students
        .into_iter()
        .find(|s| s.id == student_id)
        .ok_or_else(|| AppError::not_found("STUDENT_NOT_FOUND"))?;
    let user_ids = [student.user_id];
    let (personal_data, names, directory, classrooms) = tokio::try_join!(
        state.student_lookup.personal_data_by_ids(&student_ids),
        state.profile_lookup.resolve_names(&user_ids),
        state.student_lookup.list_active_directory(),
        state.academic_lookup.list_classrooms(),
    )?;
    let (classroom_id, classroom_name) = extract_classroom(student_id, directory, classrooms);
    let full_name = clean_opt(names.get(&student.user_id).cloned())
        .or_else(|| clean_opt(Some(student.nis.clone())))
        .unwrap_or_else(|| "Santri".to_owned());
    let bio = personal_data.into_iter().find(|b| b.id == student_id);
    let (father_name, mother_name, guardian_name) = match bio {
        Some(b) => (
            clean_party_name(b.father),
            clean_party_name(b.mother),
            clean_party_name(b.guardian),
        ),
        None => (None, None, None),
    };
    Ok(StudentContextDto {
        student_id,
        student_user_id: student.user_id,
        nis: student.nis,
        full_name,
        classroom_id,
        classroom_name,
        father_name,
        mother_name,
        guardian_name,
    })
}

pub(super) async fn list_employees(
    state: &CounselingState,
) -> Result<Vec<EmployeeReferenceDto>, AppError> {
    let directory = state.employee_lookup.list_directory().await?;
    if directory.is_empty() {
        return Ok(Vec::new());
    }
    let user_ids: Vec<Uuid> = directory
        .iter()
        .map(|e| e.user_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let names = state.profile_lookup.resolve_names(&user_ids).await?;
    let mut items: Vec<EmployeeReferenceDto> = directory
        .into_iter()
        .map(|emp| EmployeeReferenceDto {
            id: emp.id,
            user_id: emp.user_id,
            nip: emp.nip,
            positions: emp.positions,
            full_name: clean_opt(names.get(&emp.user_id).cloned()),
        })
        .collect();
    items.sort_by(|a, b| {
        b.full_name
            .is_some()
            .cmp(&a.full_name.is_some())
            .then_with(|| {
                a.full_name
                    .as_deref()
                    .map(str::to_lowercase)
                    .cmp(&b.full_name.as_deref().map(str::to_lowercase))
            })
            .then_with(|| a.id.cmp(&b.id))
    });
    Ok(items)
}
