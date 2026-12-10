use std::collections::HashSet;

use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub(crate) const MAX_ENTRIES: usize = 200;
pub(crate) const MAX_PARENT_LABEL_CHARS: usize = 120;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubjectLayoutEntryDto {
    pub subject_id: Uuid,
    pub parent_label: Option<String>,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubjectLayoutEntryInput {
    pub subject_id: Uuid,
    pub parent_label: Option<String>,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReplaceSubjectLayoutInput {
    pub entries: Vec<SubjectLayoutEntryInput>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ValidatedSubjectLayoutEntry {
    pub subject_id: Uuid,
    pub parent_label: Option<String>,
    pub sort_order: i32,
}

fn validate_parent_label(raw: Option<String>) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > MAX_PARENT_LABEL_CHARS {
        return Err(AppError::bad_request(format!(
            "Label grup maksimal {MAX_PARENT_LABEL_CHARS} karakter"
        )));
    }
    Ok(Some(trimmed.to_owned()))
}

impl ReplaceSubjectLayoutInput {
    pub(crate) fn validate(self) -> Result<Vec<ValidatedSubjectLayoutEntry>, AppError> {
        if self.entries.len() > MAX_ENTRIES {
            return Err(AppError::bad_request(format!(
                "Maksimal {MAX_ENTRIES} entri tata letak mapel per permintaan"
            )));
        }
        let mut seen = HashSet::with_capacity(self.entries.len());
        let mut validated = Vec::with_capacity(self.entries.len());
        for entry in self.entries {
            if !seen.insert(entry.subject_id) {
                return Err(AppError::bad_request(
                    "Mapel tidak boleh tercantum dua kali",
                ));
            }
            if entry.sort_order < 0 {
                return Err(AppError::bad_request("Urutan mapel tidak boleh negatif"));
            }
            validated.push(ValidatedSubjectLayoutEntry {
                subject_id: entry.subject_id,
                parent_label: validate_parent_label(entry.parent_label)?,
                sort_order: entry.sort_order,
            });
        }
        Ok(validated)
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_and_trims_valid_entries() -> TestResult {
        let s1 = Uuid::new_v4();
        let s2 = Uuid::new_v4();
        let ok = ReplaceSubjectLayoutInput {
            entries: vec![
                SubjectLayoutEntryInput {
                    subject_id: s1,
                    parent_label: Some("  PAI  ".to_owned()),
                    sort_order: 0,
                },
                SubjectLayoutEntryInput {
                    subject_id: s2,
                    parent_label: Some("   ".to_owned()),
                    sort_order: 1,
                },
            ],
        }
        .validate()?;
        assert_eq!(ok[0].parent_label.as_deref(), Some("PAI"));
        assert_eq!(ok[1].parent_label, None);
        Ok(())
    }

    #[test]
    fn rejects_invalid_layout_entries() {
        let s1 = Uuid::new_v4();
        let cases = [
            ReplaceSubjectLayoutInput {
                entries: vec![
                    SubjectLayoutEntryInput {
                        subject_id: s1,
                        parent_label: None,
                        sort_order: 0,
                    },
                    SubjectLayoutEntryInput {
                        subject_id: s1,
                        parent_label: None,
                        sort_order: 1,
                    },
                ],
            },
            ReplaceSubjectLayoutInput {
                entries: vec![SubjectLayoutEntryInput {
                    subject_id: s1,
                    parent_label: None,
                    sort_order: -1,
                }],
            },
            ReplaceSubjectLayoutInput {
                entries: vec![SubjectLayoutEntryInput {
                    subject_id: s1,
                    parent_label: Some("a".repeat(121)),
                    sort_order: 0,
                }],
            },
            ReplaceSubjectLayoutInput {
                entries: (0..201)
                    .map(|idx| SubjectLayoutEntryInput {
                        subject_id: Uuid::new_v4(),
                        parent_label: None,
                        sort_order: idx,
                    })
                    .collect(),
            },
        ];
        for case in cases {
            assert_eq!(
                case.validate().err().map(|e| e.status_code()),
                Some(StatusCode::BAD_REQUEST)
            );
        }
    }
}
