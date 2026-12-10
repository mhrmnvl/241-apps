pub(crate) mod homepage;
pub(crate) mod meta;
pub(crate) mod search;
pub(crate) mod sections;
pub(crate) mod sitemap;

use std::future::Future;

use platform_core::error::AppError;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::shared::public_cache::PublicCache;

pub(crate) async fn cached_public<T, F, Fut>(
    cache: &PublicCache,
    key: &str,
    loader: F,
) -> Result<T, AppError>
where
    T: Serialize + DeserializeOwned,
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<T, AppError>>,
{
    if let Some(cached) = cache.get_json(key).await
        && let Ok(parsed) = serde_json::from_value::<T>(cached)
    {
        return Ok(parsed);
    }
    let data = loader().await?;
    if let Ok(json) = serde_json::to_value(&data) {
        cache.insert_json(key.to_owned(), json).await;
    }
    Ok(data)
}
