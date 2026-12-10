use std::collections::HashSet;

use uuid::Uuid;

pub mod academic_lookup;
pub mod admission_lookup;
pub mod admission_payments;
pub mod identity_lookup;
pub mod payroll_runs;
pub mod student_lookup;
pub mod student_types;

pub(crate) fn normalize_optional_url(raw: Option<String>) -> Option<String> {
    raw.map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

pub(crate) fn dedup_uuids(ids: &[Uuid]) -> Vec<Uuid> {
    let mut seen = HashSet::with_capacity(ids.len());
    ids.iter().copied().filter(|id| seen.insert(*id)).collect()
}

pub(crate) fn build_path_with_query(path: &str, params: &[(&str, String)]) -> String {
    if params.is_empty() {
        return path.to_owned();
    }
    let Ok(mut url) = reqwest::Url::parse(&format!("http://localhost{path}")) else {
        return path.to_owned();
    };
    {
        let mut pairs = url.query_pairs_mut();
        for (key, value) in params {
            pairs.append_pair(key, value);
        }
    }
    match url.query() {
        Some(q) => format!("{}?{q}", url.path()),
        None => url.path().to_owned(),
    }
}
