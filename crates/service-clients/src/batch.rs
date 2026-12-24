use std::collections::HashSet;
use std::hash::Hash;

use platform_core::error::AppError;

pub async fn fetch_in_batches<Id, T, F, Fut>(
    ids: &[Id],
    max: usize,
    fetch: F,
) -> Result<Vec<T>, AppError>
where
    Id: Copy + Eq + Hash,
    F: Fn(Vec<Id>) -> Fut,
    Fut: Future<Output = Result<Vec<T>, AppError>>,
{
    let mut seen = HashSet::with_capacity(ids.len());
    let unique: Vec<Id> = ids.iter().copied().filter(|id| seen.insert(*id)).collect();
    let mut rows = Vec::with_capacity(unique.len());
    for chunk in unique.chunks(max.max(1)) {
        rows.extend(fetch(chunk.to_vec()).await?);
    }
    Ok(rows)
}
