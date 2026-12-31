use std::cmp::Ordering;
use std::collections::HashSet;

use super::directory::ActivePositionRow;
use super::models::{EmployeeDto, EmployeePublicLeadershipDto, EmployeePublicSummaryDto};
use super::position_category::PositionCategory;

pub(crate) fn filter_and_sort_employees(
    rows: Vec<EmployeeDto>,
    search: Option<&str>,
    is_active: Option<bool>,
) -> Vec<EmployeeDto> {
    let needle = search
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_lowercase);
    let mut filtered: Vec<EmployeeDto> = rows
        .into_iter()
        .filter(|row| matches_filter(row, needle.as_deref(), is_active))
        .collect();
    filtered.sort_by(compare_employee_name);
    filtered
}

fn matches_filter(row: &EmployeeDto, needle: Option<&str>, is_active: Option<bool>) -> bool {
    if let Some(expected) = is_active
        && row.user.as_ref().map(|u| u.is_active) != Some(expected)
    {
        return false;
    }
    let Some(needle) = needle else {
        return true;
    };
    let nip_match = row
        .nip
        .as_deref()
        .is_some_and(|v| v.to_lowercase().contains(needle));
    let nuptk_match = row
        .nuptk
        .as_deref()
        .is_some_and(|v| v.to_lowercase().contains(needle));
    let user_match = row.user.as_ref().is_some_and(|u| {
        u.username.to_lowercase().contains(needle)
            || u.profile
                .as_ref()
                .is_some_and(|p| p.name.to_lowercase().contains(needle))
    });
    nip_match || nuptk_match || user_match
}

fn compare_employee_name(a: &EmployeeDto, b: &EmployeeDto) -> Ordering {
    let name_a = a
        .user
        .as_ref()
        .and_then(|u| u.profile.as_ref())
        .map_or("", |p| p.name.as_str())
        .to_lowercase();
    let name_b = b
        .user
        .as_ref()
        .and_then(|u| u.profile.as_ref())
        .map_or("", |p| p.name.as_str())
        .to_lowercase();
    name_a.cmp(&name_b).then_with(|| a.id.cmp(&b.id))
}

pub(crate) fn build_public_summary(
    total_employees: i64,
    rows: Vec<ActivePositionRow>,
) -> EmployeePublicSummaryDto {
    let mut teachers = HashSet::new();
    let mut staff = HashSet::new();
    let mut leaders = Vec::new();
    for row in rows {
        match PositionCategory::from_code(&row.category_code) {
            Some(PositionCategory::Educator) => {
                teachers.insert(row.employee_id);
            }
            Some(PositionCategory::EducationStaff) => {
                staff.insert(row.employee_id);
            }
            Some(PositionCategory::Leadership) => leaders.push(row),
            None => {}
        }
    }
    leaders.sort_by(compare_leadership);
    EmployeePublicSummaryDto {
        total_employees,
        teacher_count: i64::try_from(teachers.len()).unwrap_or(i64::MAX),
        staff_count: i64::try_from(staff.len()).unwrap_or(i64::MAX),
        leadership: leaders
            .into_iter()
            .map(|row| EmployeePublicLeadershipDto {
                user_id: row.user_id,
                position_name: row.position_name,
            })
            .collect(),
    }
}

fn compare_leadership(a: &ActivePositionRow, b: &ActivePositionRow) -> Ordering {
    b.is_principal
        .cmp(&a.is_principal)
        .then_with(|| {
            a.position_name
                .to_lowercase()
                .cmp(&b.position_name.to_lowercase())
        })
        .then_with(|| a.position_name.cmp(&b.position_name))
        .then_with(|| a.user_id.to_string().cmp(&b.user_id.to_string()))
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    #[test]
    fn build_public_summary_dedups_employees_and_sorts_principal_first() {
        let e1 = Uuid::new_v4();
        let u1 = Uuid::new_v4();
        let u2 = Uuid::new_v4();
        let rows = vec![
            ActivePositionRow {
                employee_id: e1,
                user_id: u1,
                position_name: "Guru".to_owned(),
                is_principal: false,
                category_code: "EDUCATOR".to_owned(),
            },
            ActivePositionRow {
                employee_id: e1,
                user_id: u1,
                position_name: "Wakamad Kurikulum".to_owned(),
                is_principal: false,
                category_code: "LEADERSHIP".to_owned(),
            },
            ActivePositionRow {
                employee_id: Uuid::new_v4(),
                user_id: u2,
                position_name: "Kepala Madrasah".to_owned(),
                is_principal: true,
                category_code: "LEADERSHIP".to_owned(),
            },
        ];
        let summary = build_public_summary(2, rows);
        assert_eq!(summary.total_employees, 2);
        assert_eq!(summary.teacher_count, 1);
        assert_eq!(summary.staff_count, 0);
        assert_eq!(summary.leadership.len(), 2);
        assert_eq!(summary.leadership[0].position_name, "Kepala Madrasah");
        assert_eq!(summary.leadership[1].position_name, "Wakamad Kurikulum");
    }
}
