pub mod academic_lookup;
pub mod admission_lookup;
pub mod admission_payments;
pub mod identity_lookup;
pub mod payroll_runs;
pub mod student_lookup;
pub(crate) mod student_types;

pub(crate) fn normalize_optional_url(raw: Option<String>) -> Option<String> {
    raw.map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}
