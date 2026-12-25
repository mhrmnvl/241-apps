use std::collections::HashMap;
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::cache::TtlCache;
use crate::error::AppError;
use crate::identity::IdentityPort;
use crate::service_client::ServiceClient;

const BATCH_LIMIT: usize = 200;

pub trait HasUserId {
    fn user_id(&self) -> Uuid;
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProfileName {
    user_id: Uuid,
    pub(crate) name: String,
}

impl HasUserId for ProfileName {
    fn user_id(&self) -> Uuid {
        self.user_id
    }
}

pub type ActorName<'a> = (Option<Uuid>, &'a mut Option<String>);

pub trait HasActorNames {
    fn actor_names(&mut self) -> Vec<ActorName<'_>>;
}

pub async fn add_actor_names<T: HasActorNames + Send>(identity: &dyn IdentityPort, rows: &mut [T]) {
    let ids: Vec<Uuid> = rows
        .iter_mut()
        .flat_map(HasActorNames::actor_names)
        .filter_map(|(id, _)| id)
        .collect();
    if ids.is_empty() {
        return;
    }
    let names = identity.names(&ids).await;
    for (id, name) in rows.iter_mut().flat_map(HasActorNames::actor_names) {
        *name = id.and_then(|id| names.get(&id).cloned());
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileView {
    Names,
    Full,
}

impl ProfileView {
    const fn path(self) -> &'static str {
        match self {
            Self::Names => "/profiles/names",
            Self::Full => "/profiles/batch",
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchRequest<'a> {
    user_ids: &'a [Uuid],
}

pub struct ProfileBatchFailure {
    pub chunk_len: usize,
    pub error: AppError,
}

pub struct ProfileBatchClient<P> {
    client: ServiceClient,
    base_url: String,
    view: ProfileView,
    cache: TtlCache<Uuid, Option<P>>,
}

impl<P> ProfileBatchClient<P>
where
    P: DeserializeOwned + Clone + HasUserId + Send + Sync,
{
    pub fn new(
        client: ServiceClient,
        base_url: String,
        view: ProfileView,
        ttl: Duration,
        max_entries: usize,
    ) -> Self {
        Self {
            client,
            base_url,
            view,
            cache: TtlCache::new(ttl, max_entries),
        }
    }

    pub async fn find_by_user_ids(&self, ids: &[Uuid]) -> Result<HashMap<Uuid, P>, AppError> {
        match self.find_available(ids).await {
            (found, None) => Ok(found),
            (_, Some(failure)) => Err(failure.error),
        }
    }

    pub async fn find_available(
        &self,
        ids: &[Uuid],
    ) -> (HashMap<Uuid, P>, Option<ProfileBatchFailure>) {
        let (cached, missing) = self.cache.get_many(ids).await;
        let mut found = present(cached);
        for chunk in missing.chunks(BATCH_LIMIT) {
            let request = BatchRequest { user_ids: chunk };
            let rows: Vec<P> = match self
                .client
                .post_data(&self.base_url, self.view.path(), &request)
                .await
            {
                Ok(rows) => rows,
                Err(error) => {
                    let chunk_len = chunk.len();
                    return (found, Some(ProfileBatchFailure { chunk_len, error }));
                }
            };
            let mut by_id: HashMap<Uuid, P> =
                rows.into_iter().map(|row| (row.user_id(), row)).collect();
            let fetched: Vec<(Uuid, Option<P>)> =
                chunk.iter().map(|id| (*id, by_id.remove(id))).collect();
            found.extend(
                fetched
                    .iter()
                    .filter_map(|(id, row)| row.clone().map(|row| (*id, row))),
            );
            self.cache.insert_many(fetched).await;
        }
        (found, None)
    }

    pub async fn cached_by_user_ids(&self, ids: &[Uuid]) -> HashMap<Uuid, P> {
        present(self.cache.get_many(ids).await.0)
    }

    pub async fn invalidate(&self, user_id: Uuid) {
        self.cache.invalidate(&user_id).await;
    }
}

fn present<P>(entries: HashMap<Uuid, Option<P>>) -> HashMap<Uuid, P> {
    entries
        .into_iter()
        .filter_map(|(id, row)| row.map(|row| (id, row)))
        .collect()
}
