use std::collections::HashSet;
use std::fmt::Write as _;

use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::Serialize;
use serde::de::DeserializeOwned;
use uuid::Uuid;

#[derive(Serialize)]
struct IdsRequest<'a> {
    ids: &'a [Uuid],
}

pub(super) fn dedup_uuids(ids: &[Uuid]) -> Vec<Uuid> {
    let mut seen = HashSet::with_capacity(ids.len());
    ids.iter().copied().filter(|id| seen.insert(*id)).collect()
}

pub(super) fn encode_segment(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

pub(super) async fn post_ids_chunked<T: DeserializeOwned>(
    client: &ServiceClient,
    base_url: &str,
    path: &str,
    ids: &[Uuid],
    chunk_size: usize,
) -> Result<Vec<T>, AppError> {
    let unique = dedup_uuids(ids);
    if unique.is_empty() {
        return Ok(Vec::new());
    }
    let mut rows = Vec::with_capacity(unique.len());
    for chunk in unique.chunks(chunk_size) {
        let batch: Vec<T> = client
            .post_data(base_url, path, &IdsRequest { ids: chunk })
            .await?;
        rows.extend(batch);
    }
    Ok(rows)
}
