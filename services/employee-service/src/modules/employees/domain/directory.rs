use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::models::EmployeeRefDto;
use super::position_category::PositionCategory;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeDirectoryDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nip: Option<String>,
    pub positions: Vec<String>,
    pub category_codes: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ActivePositionRow {
    pub employee_id: Uuid,
    pub user_id: Uuid,
    pub position_name: String,
    pub is_principal: bool,
    pub category_code: String,
}

pub(crate) fn build_directory(
    employees: Vec<EmployeeRefDto>,
    rows: Vec<ActivePositionRow>,
) -> Vec<EmployeeDirectoryDto> {
    let mut held: HashMap<Uuid, (Vec<String>, Vec<String>)> = HashMap::new();
    for row in rows {
        let (positions, category_codes) = held.entry(row.employee_id).or_default();
        if positions.contains(&row.position_name) {
            continue;
        }
        positions.push(row.position_name);
        category_codes.push(
            PositionCategory::from_code(&row.category_code)
                .map_or(row.category_code, |category| category.code().to_owned()),
        );
    }
    employees
        .into_iter()
        .map(|employee| {
            let (positions, category_codes) = held.remove(&employee.id).unwrap_or_default();
            EmployeeDirectoryDto {
                id: employee.id,
                user_id: employee.user_id,
                nip: employee.nip,
                positions,
                category_codes,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::projections::build_public_summary;
    use super::*;

    #[test]
    fn the_directory_and_the_summary_read_a_category_the_same_way() {
        let id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let rows: Vec<ActivePositionRow> = [
            ("Guru", "educator"),
            ("Wali Kelas", "EDUCATOR"),
            ("Kepala TU", "Education_Staff"),
            ("Tamu", "GUEST"),
        ]
        .map(|(position_name, category_code)| ActivePositionRow {
            employee_id: id,
            user_id,
            position_name: position_name.to_owned(),
            is_principal: false,
            category_code: category_code.to_owned(),
        })
        .into();
        let summary = build_public_summary(1, rows.clone());
        assert_eq!((summary.teacher_count, summary.staff_count), (1, 1));
        let employee = EmployeeRefDto {
            id,
            user_id,
            nip: None,
        };
        let directory = build_directory(vec![employee], rows);
        assert_eq!(
            directory[0].positions,
            ["Guru", "Wali Kelas", "Kepala TU", "Tamu"]
        );
        assert_eq!(
            directory[0].category_codes,
            ["EDUCATOR", "EDUCATOR", "EDUCATION_STAFF", "GUEST"]
        );
    }
}
