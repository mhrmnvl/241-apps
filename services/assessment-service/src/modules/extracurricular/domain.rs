use platform_core::gender::UserGender;
use std::collections::HashSet;

use platform_core::error::AppError;
use platform_core::text::{class_cmp, natural_cmp};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::types::PredicateLetter;

pub(crate) const MAX_SCORES_PER_SAVE: usize = 2_000;
pub(crate) const MAX_DESCRIPTION_LEN: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExtracurricularScoreSummaryDto {
    pub id: Uuid,
    pub name: String,
    pub member_count: i64,
    pub scored_count: i64,
    pub can_manage: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExtracurricularScoreDto {
    pub enrollment_id: Uuid,
    pub student_name: Option<String>,
    pub student_nis: Option<String>,
    pub student_nisn: Option<String>,
    #[schema(value_type = Option<UserGender>)]
    pub student_gender: Option<String>,
    pub classroom_code: Option<String>,
    pub grade_name: Option<String>,
    pub grade: Option<PredicateLetter>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExtracurricularScoreInput {
    pub enrollment_id: Uuid,
    #[serde(default)]
    pub grade: Option<PredicateLetter>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveExtracurricularScoresRequest {
    pub scores: Vec<ExtracurricularScoreInput>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NormalizedScoreRow {
    pub enrollment_id: Uuid,
    pub grade: Option<PredicateLetter>,
    pub description: Option<String>,
}

pub(crate) fn validate_save_scores(
    inputs: Vec<ExtracurricularScoreInput>,
    members: &HashSet<Uuid>,
) -> Result<Vec<NormalizedScoreRow>, AppError> {
    if inputs.len() > MAX_SCORES_PER_SAVE {
        return Err(AppError::bad_request("TOO_MANY_ROWS").with("max", 2000));
    }
    let mut rows = Vec::with_capacity(inputs.len());
    for item in inputs {
        if !members.contains(&item.enrollment_id) {
            return Err(AppError::bad_request("STUDENT_NOT_IN_EXTRACURRICULAR"));
        }
        let description = match item.description {
            Some(raw) => {
                if raw.chars().count() > MAX_DESCRIPTION_LEN {
                    return Err(AppError::bad_request("FIELD_TOO_LONG")
                        .with("field", "extracurricularDescription")
                        .with("max", 500));
                }
                let trimmed = raw.trim();
                (!trimmed.is_empty()).then(|| trimmed.to_owned())
            }
            None => None,
        };
        rows.push(NormalizedScoreRow {
            enrollment_id: item.enrollment_id,
            grade: item.grade,
            description,
        });
    }
    Ok(rows)
}

pub(crate) fn merge_homeroom_extracurriculars(
    current: &Value,
    roster_name: &str,
    grade: Option<PredicateLetter>,
    description: Option<&str>,
) -> Value {
    let key = roster_name.trim().to_lowercase();
    let mut next: Vec<Value> = current.as_array().map_or_default(|items| {
        items
            .iter()
            .filter(|item| {
                item.get("name")
                    .and_then(Value::as_str)
                    .map(|n| n.trim().to_lowercase())
                    .is_none_or(|n| n != key)
            })
            .cloned()
            .collect()
    });
    if grade.is_some() || description.is_some() {
        next.push(json!({
            "name": roster_name,
            "score": Value::Null,
            "grade": grade.map(PredicateLetter::as_str),
            "description": description,
        }));
    }
    Value::Array(next)
}

pub(crate) fn sort_score_rows(rows: &mut [ExtracurricularScoreDto]) {
    rows.sort_by(|a, b| {
        class_cmp(
            a.classroom_code.as_deref().unwrap_or(""),
            b.classroom_code.as_deref().unwrap_or(""),
        )
        .then_with(|| {
            natural_cmp(
                a.student_name.as_deref().unwrap_or(""),
                b.student_name.as_deref().unwrap_or(""),
            )
        })
        .then_with(|| a.enrollment_id.cmp(&b.enrollment_id))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_save_scores_enforces_membership_and_description_limits() {
        let member = Uuid::new_v4();
        let outsider = Uuid::new_v4();
        let members = HashSet::from([member]);
        assert!(
            validate_save_scores(
                vec![ExtracurricularScoreInput {
                    enrollment_id: outsider,
                    grade: Some(PredicateLetter::A),
                    description: None,
                }],
                &members,
            )
            .is_err()
        );
        assert!(
            validate_save_scores(
                vec![ExtracurricularScoreInput {
                    enrollment_id: member,
                    grade: Some(PredicateLetter::A),
                    description: Some("x".repeat(501)),
                }],
                &members,
            )
            .is_err()
        );
        let ok = validate_save_scores(
            vec![ExtracurricularScoreInput {
                enrollment_id: member,
                grade: Some(PredicateLetter::B),
                description: Some("  Aktif  ".to_owned()),
            }],
            &members,
        );
        assert_eq!(
            ok.ok(),
            Some(vec![NormalizedScoreRow {
                enrollment_id: member,
                grade: Some(PredicateLetter::B),
                description: Some("Aktif".to_owned()),
            }])
        );
    }

    #[test]
    fn merge_homeroom_extracurriculars_replaces_and_removes_matching_entry() {
        let current = json!([
            { "name": "Pramuka", "score": 80, "grade": "B" },
            { "name": "Silat", "score": null, "grade": "A" }
        ]);
        let updated = merge_homeroom_extracurriculars(
            &current,
            "Pramuka",
            Some(PredicateLetter::A),
            Some("Juara"),
        );
        assert_eq!(
            updated,
            json!([
                { "name": "Silat", "score": null, "grade": "A" },
                { "name": "Pramuka", "score": null, "grade": "A", "description": "Juara" }
            ])
        );
        let cleared = merge_homeroom_extracurriculars(&updated, "pramuka", None, None);
        assert_eq!(
            cleared,
            json!([{ "name": "Silat", "score": null, "grade": "A" }])
        );
    }

    #[test]
    fn members_are_listed_by_grade_level_then_class_then_name() {
        let mut rows: Vec<ExtracurricularScoreDto> = [
            ("IX-A", "Ali"),
            ("VIII-A", "Budi"),
            ("VII-2", "Dewi"),
            ("VII-2", "Citra"),
        ]
        .map(|(class, name)| ExtracurricularScoreDto {
            enrollment_id: Uuid::new_v4(),
            student_name: Some(name.to_owned()),
            student_nis: None,
            student_nisn: None,
            student_gender: None,
            classroom_code: Some(class.to_owned()),
            grade_name: None,
            grade: None,
            description: None,
        })
        .into();
        sort_score_rows(&mut rows);
        let names: Vec<_> = rows
            .iter()
            .filter_map(|row| row.student_name.as_deref())
            .collect();
        assert_eq!(names, ["Citra", "Dewi", "Budi", "Ali"]);
    }
}
