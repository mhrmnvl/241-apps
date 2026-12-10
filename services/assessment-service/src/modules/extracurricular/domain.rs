use std::cmp::Ordering;
use std::collections::HashSet;

use platform_core::error::AppError;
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
        return Err(AppError::bad_request(
            "Maksimal 2000 data nilai ekstrakurikuler per permintaan",
        ));
    }
    let mut rows = Vec::with_capacity(inputs.len());
    for item in inputs {
        if !members.contains(&item.enrollment_id) {
            return Err(AppError::bad_request(
                "Nilai hanya bisa diisi untuk anggota ekstrakurikuler ini",
            ));
        }
        let description = match item.description {
            Some(raw) => {
                if raw.chars().count() > MAX_DESCRIPTION_LEN {
                    return Err(AppError::bad_request(
                        "Deskripsi ekstrakurikuler maksimal 500 karakter",
                    ));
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
    let mut next: Vec<Value> = current
        .as_array()
        .map(|items| {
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
        })
        .unwrap_or_default();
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

fn split_chunk(s: &str) -> Option<(bool, &str, &str)> {
    let first = s.chars().next()?;
    let is_num = first.is_ascii_digit();
    let idx = s
        .char_indices()
        .find(|&(_, ch)| ch.is_ascii_digit() != is_num)
        .map_or(s.len(), |(i, _)| i);
    Some((is_num, &s[..idx], &s[idx..]))
}

fn cmp_numeric_chunk(a: &str, b: &str) -> Ordering {
    let a_trim = a.trim_start_matches('0');
    let b_trim = b.trim_start_matches('0');
    a_trim
        .len()
        .cmp(&b_trim.len())
        .then_with(|| a_trim.cmp(b_trim))
        .then_with(|| a.len().cmp(&b.len()))
}

pub(crate) fn natural_cmp(mut a: &str, mut b: &str) -> Ordering {
    loop {
        match (split_chunk(a), split_chunk(b)) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some((a_num, a_part, a_rest)), Some((b_num, b_part, b_rest))) => {
                let ord = if a_num && b_num {
                    cmp_numeric_chunk(a_part, b_part)
                } else {
                    a_part
                        .to_lowercase()
                        .cmp(&b_part.to_lowercase())
                        .then_with(|| a_part.cmp(b_part))
                };
                if ord != Ordering::Equal {
                    return ord;
                }
                a = a_rest;
                b = b_rest;
            }
        }
    }
}

pub(crate) fn sort_score_rows(rows: &mut [ExtracurricularScoreDto]) {
    rows.sort_by(|a, b| {
        natural_cmp(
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
    fn natural_cmp_orders_classroom_codes_numerically() {
        assert_eq!(natural_cmp("VII-2", "VII-10"), Ordering::Less);
        assert_eq!(natural_cmp("VII-10", "VII-2"), Ordering::Greater);
        assert_eq!(natural_cmp("ahmad", "Budi"), Ordering::Less);
    }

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
}
