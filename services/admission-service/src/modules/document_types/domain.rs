use std::collections::HashSet;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::shared::enums::AdmissionDocumentRequirement;

const MAX_CODE_LEN: usize = 30;
const LIMIT_REQUIRED_MSG: &str = "Batas berkas susulan wajib diisi 1 sampai 12 bulan";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentTypeRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub is_required: bool,
    pub requirement: AdmissionDocumentRequirement,
    pub late_due_months: Option<i32>,
    pub is_active: bool,
    pub sort_order: i32,
    pub document_count: i64,
}

fn fold_latin_char(ch: char) -> char {
    match ch {
        'À'..='Å' | 'à'..='å' => 'A',
        'Ç' | 'ç' => 'C',
        'È'..='Ë' | 'è'..='ë' => 'E',
        'Ì'..='Ï' | 'ì'..='ï' => 'I',
        'Ñ' | 'ñ' => 'N',
        'Ò'..='Ö' | 'Ø' | 'ò'..='ö' | 'ø' => 'O',
        'Ù'..='Ü' | 'ù'..='ü' => 'U',
        'Ý' | 'ý' | 'ÿ' => 'Y',
        other => other.to_ascii_uppercase(),
    }
}

pub(crate) fn document_type_code(name: &str, taken: &HashSet<String>) -> String {
    let mut cleaned = String::new();
    for ch in name.chars() {
        if ('\u{0300}'..='\u{036f}').contains(&ch) {
            continue;
        }
        let folded = fold_latin_char(ch);
        if folded.is_ascii_alphanumeric() {
            cleaned.push(folded);
        } else if !cleaned.ends_with('_') {
            cleaned.push('_');
        }
    }
    let trimmed = cleaned.trim_matches('_');
    let end = trimmed.len().min(MAX_CODE_LEN);
    let sliced = trimmed[..end].trim_matches('_');
    let base = if sliced.is_empty() { "BERKAS" } else { sliced };
    if !taken.contains(base) {
        return base.to_owned();
    }
    for n in 2u32.. {
        let suffix = format!("_{n}");
        let max_prefix = MAX_CODE_LEN.saturating_sub(suffix.len());
        let prefix = base[..base.len().min(max_prefix)].trim_matches('_');
        let candidate = format!("{prefix}{suffix}");
        if !taken.contains(&candidate) {
            return candidate;
        }
    }
    base.to_owned()
}

pub(crate) fn resolve_requirement(
    requirement: Option<AdmissionDocumentRequirement>,
    is_required: Option<bool>,
) -> Option<AdmissionDocumentRequirement> {
    if requirement.is_some() {
        return requirement;
    }
    is_required.map(|required| {
        if required {
            AdmissionDocumentRequirement::Required
        } else {
            AdmissionDocumentRequirement::Optional
        }
    })
}

pub(crate) fn resolve_late_due_months(
    requirement: AdmissionDocumentRequirement,
    months: Option<i32>,
) -> Result<Option<i32>, AppError> {
    if requirement != AdmissionDocumentRequirement::Later {
        if months.is_some() {
            return Err(AppError::bad_request(
                "Batas hanya berlaku untuk berkas susulan",
            ));
        }
        return Ok(None);
    }
    match months {
        Some(m) if (1..=12).contains(&m) => Ok(Some(m)),
        _ => Err(AppError::bad_request(LIMIT_REQUIRED_MSG)),
    }
}

pub(crate) fn validate_reorder_ids(existing: &[Uuid], given: &[Uuid]) -> Result<(), AppError> {
    if given.is_empty() {
        return Err(AppError::bad_request("Urutan jenis berkas tidak lengkap"));
    }
    let existing_set: HashSet<Uuid> = existing.iter().copied().collect();
    let given_set: HashSet<Uuid> = given.iter().copied().collect();
    if given_set.len() != given.len()
        || given_set.len() != existing_set.len()
        || given.iter().any(|id| !existing_set.contains(id))
    {
        return Err(AppError::bad_request("Urutan jenis berkas tidak lengkap"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_slug_and_appends_collision_suffix_within_30_chars() {
        let mut taken = HashSet::new();
        assert_eq!(
            document_type_code("Kartu Keluarga", &taken),
            "KARTU_KELUARGA"
        );
        assert_eq!(document_type_code("Pas Foto 3×4", &taken), "PAS_FOTO_3_4");
        assert_eq!(document_type_code("Café Résumé", &taken), "CAFE_RESUME");
        assert_eq!(document_type_code("___!!!___", &taken), "BERKAS");

        taken.insert("KARTU_KELUARGA".to_owned());
        assert_eq!(
            document_type_code("Kartu Keluarga", &taken),
            "KARTU_KELUARGA_2"
        );
        taken.insert("KARTU_KELUARGA_2".to_owned());
        assert_eq!(
            document_type_code("Kartu Keluarga", &taken),
            "KARTU_KELUARGA_3"
        );

        let long_name = "ABCDEFGHIJKLMNOPQRSTUVWXYZ_12345";
        let long_base = document_type_code(long_name, &taken);
        assert!(long_base.len() <= 30);
        taken.insert(long_base);
        let suffixed = document_type_code(long_name, &taken);
        assert!(suffixed.len() <= 30);
        assert!(suffixed.ends_with("_2"));
        assert!(!suffixed.contains("__2"));
    }

    #[test]
    fn enforces_requirement_and_late_due_months_rules() {
        assert_eq!(
            resolve_requirement(Some(AdmissionDocumentRequirement::Later), Some(true)),
            Some(AdmissionDocumentRequirement::Later)
        );
        assert_eq!(
            resolve_requirement(None, Some(true)),
            Some(AdmissionDocumentRequirement::Required)
        );
        assert_eq!(
            resolve_requirement(None, Some(false)),
            Some(AdmissionDocumentRequirement::Optional)
        );
        assert_eq!(resolve_requirement(None, None), None);

        assert_eq!(
            resolve_late_due_months(AdmissionDocumentRequirement::Later, Some(6)).ok(),
            Some(Some(6))
        );
        assert!(resolve_late_due_months(AdmissionDocumentRequirement::Later, None).is_err());
        assert!(resolve_late_due_months(AdmissionDocumentRequirement::Later, Some(0)).is_err());
        assert!(resolve_late_due_months(AdmissionDocumentRequirement::Later, Some(13)).is_err());
        assert_eq!(
            resolve_late_due_months(AdmissionDocumentRequirement::Required, None).ok(),
            Some(None)
        );
        assert!(resolve_late_due_months(AdmissionDocumentRequirement::Required, Some(3)).is_err());
        assert!(resolve_late_due_months(AdmissionDocumentRequirement::Optional, Some(1)).is_err());
    }

    #[test]
    fn validates_reorder_ids_against_existing_set() {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let c = Uuid::new_v4();
        assert!(validate_reorder_ids(&[a, b], &[b, a]).is_ok());
        assert!(validate_reorder_ids(&[a, b], &[a]).is_err());
        assert!(validate_reorder_ids(&[a, b], &[a, a]).is_err());
        assert!(validate_reorder_ids(&[a, b], &[a, c]).is_err());
    }
}
