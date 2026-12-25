use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use jiff::civil::Date;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::HasIdentityPort;
use crate::cache::TtlCache;
use crate::error::AppError;
use crate::response::{ApiResponse, PaginatedResponse};
use crate::service_client::ServiceClient;

const BATCH_LIMIT: usize = 200;
const DEFAULT_MAX_ENTRIES: usize = 2_000;

pub trait Profile {
    const VIEW: ProfileView;

    fn user_id(&self) -> Uuid;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NameProfile {
    pub user_id: Uuid,
    pub username: String,
    pub is_active: bool,
    pub name: String,
    #[serde(default)]
    pub avatar_storage_key: Option<String>,
}

impl Profile for NameProfile {
    const VIEW: ProfileView = ProfileView::Names;

    fn user_id(&self) -> Uuid {
        self.user_id
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FullProfile {
    pub user_id: Uuid,
    pub username: String,
    pub is_active: bool,
    pub name: String,
    pub nik: String,
    pub gender: String,
    pub birth_place: String,
    pub birth_date: Date,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub avatar_storage_key: Option<String>,
    #[serde(default)]
    pub religion_name: Option<String>,
}

impl Profile for FullProfile {
    const VIEW: ProfileView = ProfileView::Full;

    fn user_id(&self) -> Uuid {
        self.user_id
    }
}

#[async_trait]
pub trait ProfileLookup<P>: Send + Sync {
    async fn find_by_user_ids(&self, user_ids: &[Uuid]) -> Result<HashMap<Uuid, P>, AppError>;

    async fn invalidate(&self, _user_id: Uuid) {}
}

pub type ActorName<'a> = (Option<Uuid>, &'a mut Option<String>);

pub trait HasActorNames {
    fn actor_names(&mut self) -> Vec<ActorName<'_>>;
}

#[macro_export]
macro_rules! actor_names {
    ($dto:ty { $($id:ident => $name:ident),* $(; $($nested:ident),+)? }) => {
        impl $crate::profiles::HasActorNames for $dto {
            fn actor_names(&mut self) -> Vec<$crate::profiles::ActorName<'_>> {
                let own = [$((self.$id.into(), &mut self.$name)),*];
                own.into_iter()$($(.chain(self.$nested.actor_names()))+)?.collect()
            }
        }
    };
}

impl<T: HasActorNames> HasActorNames for Option<T> {
    fn actor_names(&mut self) -> Vec<ActorName<'_>> {
        self.iter_mut().flat_map(T::actor_names).collect()
    }
}

impl<T: HasActorNames> HasActorNames for Vec<T> {
    fn actor_names(&mut self) -> Vec<ActorName<'_>> {
        self.iter_mut().flat_map(T::actor_names).collect()
    }
}

impl<T: HasActorNames> HasActorNames for ApiResponse<T> {
    fn actor_names(&mut self) -> Vec<ActorName<'_>> {
        self.data.actor_names()
    }
}

impl<T: HasActorNames> HasActorNames for PaginatedResponse<T> {
    fn actor_names(&mut self) -> Vec<ActorName<'_>> {
        self.data.actor_names()
    }
}

pub async fn with_actor_names<T: HasActorNames + Send>(
    state: &(impl HasIdentityPort + Sync),
    mut body: T,
) -> T {
    let ids: Vec<Uuid> = body
        .actor_names()
        .iter()
        .filter_map(|(id, _)| *id)
        .collect();
    if ids.is_empty() {
        return body;
    }
    let names = state.identity_port().names(&ids).await;
    for (id, name) in body.actor_names() {
        *name = id.and_then(|id| names.get(&id).cloned());
    }
    body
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
            Self::Full => "/profiles/by-ids",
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
    cache: TtlCache<Uuid, Option<P>>,
}

impl<P> ProfileBatchClient<P>
where
    P: DeserializeOwned + Clone + Profile + Send + Sync,
{
    pub fn new(client: ServiceClient, base_url: impl Into<String>, ttl: Duration) -> Self {
        Self::with_max_entries(client, base_url, ttl, DEFAULT_MAX_ENTRIES)
    }

    pub fn with_max_entries(
        client: ServiceClient,
        base_url: impl Into<String>,
        ttl: Duration,
        max_entries: usize,
    ) -> Self {
        Self {
            client,
            base_url: base_url.into(),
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
                .post_data(&self.base_url, P::VIEW.path(), &request)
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

#[async_trait]
impl<P> ProfileLookup<P> for ProfileBatchClient<P>
where
    P: DeserializeOwned + Clone + Profile + Send + Sync,
{
    async fn find_by_user_ids(&self, user_ids: &[Uuid]) -> Result<HashMap<Uuid, P>, AppError> {
        Self::find_by_user_ids(self, user_ids).await
    }

    async fn invalidate(&self, user_id: Uuid) {
        Self::invalidate(self, user_id).await;
    }
}

fn present<P>(entries: HashMap<Uuid, Option<P>>) -> HashMap<Uuid, P> {
    entries
        .into_iter()
        .filter_map(|(id, row)| row.map(|row| (id, row)))
        .collect()
}
