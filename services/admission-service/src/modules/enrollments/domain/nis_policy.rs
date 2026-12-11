use std::cmp::Ordering;

use platform_core::error::AppError;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NisCandidate {
    pub application_id: Uuid,
    pub full_name: String,
    pub registration_number: String,
    pub grade_level: Option<i32>,
    pub current_nis: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NisAssignment {
    pub application_id: Uuid,
    pub nis: String,
    pub previous: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NisSkipped {
    pub application_id: Uuid,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NisPlan {
    pub assignments: Vec<NisAssignment>,
    pub skipped: Vec<NisSkipped>,
    pub changes: i64,
    pub created: i64,
}

const MAX_SEQUENCE: u32 = 999;

pub fn school_year_code(name: &str) -> Result<String, AppError> {
    let mut years = Vec::new();
    let mut run = String::new();
    for ch in name.chars() {
        if ch.is_ascii_digit() {
            run.push(ch);
            if run.len() == 4 {
                years.push(std::mem::take(&mut run));
            }
        } else {
            run.clear();
        }
    }
    if years.len() < 2 {
        return Err(AppError::conflict(
            "INVALID_ACADEMIC_YEAR",
            "Nama tahun ajaran tidak bisa dibaca untuk NIS",
        ));
    }
    Ok(format!("{}{}", &years[0][2..4], &years[1][2..4]))
}

fn fold_base_char(ch: char) -> char {
    match ch {
        'À'..='Å' | 'à'..='å' => 'a',
        'Ç' | 'ç' => 'c',
        'È'..='Ë' | 'è'..='ë' => 'e',
        'Ì'..='Ï' | 'ì'..='ï' => 'i',
        'Ñ' | 'ñ' => 'n',
        'Ò'..='Ö' | 'Ø' | 'ò'..='ö' | 'ø' => 'o',
        'Ù'..='Ü' | 'ù'..='ü' => 'u',
        'Ý' | 'ý' | 'ÿ' => 'y',
        other => other.to_ascii_lowercase(),
    }
}

fn fold_base_name(raw: &str) -> String {
    raw.trim()
        .chars()
        .filter(|c| !('\u{0300}'..='\u{036F}').contains(c))
        .flat_map(|c| fold_base_char(c).to_lowercase())
        .collect()
}

pub fn compare_by_name(a_name: &str, a_reg: &str, b_name: &str, b_reg: &str) -> Ordering {
    fold_base_name(a_name)
        .cmp(&fold_base_name(b_name))
        .then_with(|| a_reg.cmp(b_reg))
}

fn sequence_of(nis: &str) -> u32 {
    let tail: String = nis.chars().rev().take(3).collect();
    let ordered: String = tail.chars().rev().collect();
    ordered.parse::<u32>().unwrap_or(0)
}

fn format_nis(year_code: &str, grade_level: i32, sequence: u32) -> Result<String, AppError> {
    if sequence > MAX_SEQUENCE {
        return Err(AppError::conflict(
            "NIS_SEQUENCE_OVERFLOW",
            "Urutan NIS melebihi 999",
        ));
    }
    Ok(format!("{year_code}{grade_level:02}{sequence:03}"))
}

fn assign_sorted(
    mut targets: Vec<(&NisCandidate, i32)>,
    year_code: &str,
    first: u32,
) -> Result<Vec<NisAssignment>, AppError> {
    targets.sort_by(|(a, _), (b, _)| {
        compare_by_name(
            &a.full_name,
            &a.registration_number,
            &b.full_name,
            &b.registration_number,
        )
        .then_with(|| a.application_id.cmp(&b.application_id))
    });
    let mut assignments = Vec::with_capacity(targets.len());
    for (idx, (c, level)) in targets.into_iter().enumerate() {
        let offset = u32::try_from(idx).unwrap_or(MAX_SEQUENCE + 1);
        let nis = format_nis(year_code, level, first.saturating_add(offset))?;
        assignments.push(NisAssignment {
            application_id: c.application_id,
            nis,
            previous: c.current_nis.clone(),
        });
    }
    Ok(assignments)
}

pub fn plan_nis(
    candidates: &[NisCandidate],
    year_code: &str,
    locked: bool,
) -> Result<NisPlan, AppError> {
    let mut skipped = Vec::new();
    let mut eligible = Vec::new();
    for c in candidates {
        if let Some(level) = c.grade_level {
            eligible.push((c, level));
        } else {
            skipped.push(NisSkipped {
                application_id: c.application_id,
                reason: "Tingkat kelas belum diisi".to_owned(),
            });
        }
    }
    let first = if locked {
        candidates
            .iter()
            .filter_map(|c| c.current_nis.as_deref())
            .map(sequence_of)
            .max()
            .unwrap_or(0)
            + 1
    } else {
        1
    };
    let targets: Vec<(&NisCandidate, i32)> = if locked {
        eligible
            .into_iter()
            .filter(|(c, _)| c.current_nis.as_deref().is_none_or(str::is_empty))
            .collect()
    } else {
        eligible
    };
    let assignments = assign_sorted(targets, year_code, first)?;
    let changes = i64::try_from(
        assignments
            .iter()
            .filter(|a| a.previous.as_deref().is_some_and(|p| p != a.nis))
            .count(),
    )
    .unwrap_or(0);
    let created =
        i64::try_from(assignments.iter().filter(|a| a.previous.is_none()).count()).unwrap_or(0);
    Ok(NisPlan {
        assignments,
        skipped,
        changes,
        created,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn candidate(
        id: Uuid,
        name: &str,
        grade: Option<i32>,
        current_nis: Option<&str>,
        reg: &str,
    ) -> NisCandidate {
        NisCandidate {
            application_id: id,
            full_name: name.to_owned(),
            registration_number: reg.to_owned(),
            grade_level: grade,
            current_nis: current_nis.map(str::to_owned),
        }
    }

    #[test]
    fn parses_school_year_code_and_rejects_invalid() -> TestResult {
        assert_eq!(school_year_code("2026/2027")?, "2627");
        assert_eq!(school_year_code("TA 2025 - 2026 Ganjil")?, "2526");
        assert!(matches!(
            school_year_code("2026"),
            Err(AppError::Conflict { .. })
        ));
        Ok(())
    }

    #[test]
    fn plans_global_sequence_across_grades_with_case_insensitive_sorting() -> TestResult {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let c = Uuid::new_v4();
        let d = Uuid::new_v4();
        let skip = Uuid::new_v4();
        let plan = plan_nis(
            &[
                candidate(c, "Citra", Some(7), None, "G1-0003"),
                candidate(b, " budi", Some(8), None, "G1-0002"),
                candidate(a, "ahmad", Some(7), None, "G1-0001"),
                candidate(d, "Budi", Some(7), None, "G1-0001"),
                candidate(skip, "Tanpa Kelas", None, None, "G1-0009"),
            ],
            "2627",
            false,
        )?;
        assert_eq!(plan.skipped.len(), 1);
        assert_eq!(plan.skipped[0].application_id, skip);
        let assigned: Vec<(Uuid, &str)> = plan
            .assignments
            .iter()
            .map(|x| (x.application_id, x.nis.as_str()))
            .collect();
        assert_eq!(
            assigned,
            vec![
                (a, "262707001"),
                (d, "262707002"),
                (b, "262708003"),
                (c, "262707004"),
            ]
        );
        assert_eq!(plan.created, 4);
        assert_eq!(plan.changes, 0);
        Ok(())
    }

    #[test]
    fn locked_mode_assigns_only_missing_after_max_seq_and_rejects_over_999() -> TestResult {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let z = Uuid::new_v4();
        let plan = plan_nis(
            &[
                candidate(a, "Ahmad", Some(7), Some("262707001"), "G1-0001"),
                candidate(b, "Budi", Some(7), Some("262707120"), "G1-0002"),
                candidate(z, "Zaki", Some(8), None, "G1-0003"),
            ],
            "2627",
            true,
        )?;
        assert_eq!(plan.assignments.len(), 1);
        assert_eq!(plan.assignments[0].application_id, z);
        assert_eq!(plan.assignments[0].nis, "262708121");
        assert_eq!(plan.created, 1);
        assert_eq!(plan.changes, 0);

        let overflow = plan_nis(
            &[
                candidate(a, "Ahmad", Some(7), Some("262707999"), "G1-0001"),
                candidate(z, "Zaki", Some(7), None, "G1-0002"),
            ],
            "2627",
            true,
        );
        assert!(matches!(overflow, Err(AppError::Conflict { .. })));
        Ok(())
    }
}
