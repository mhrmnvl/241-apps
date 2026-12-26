use uuid::Uuid;

use crate::auth::HasIdentityPort;
use crate::response::{ApiResponse, PaginatedResponse};

pub type ActorName<'a> = (Option<Uuid>, &'a mut Option<String>);

pub trait HasActorNames {
    fn actor_names(&mut self) -> Vec<ActorName<'_>>;
}

#[macro_export]
macro_rules! actor_names {
    ($dto:ty { $($id:ident => $name:ident),* $(; $($nested:ident),+)? }) => {
        impl $crate::actor_names::HasActorNames for $dto {
            fn actor_names(&mut self) -> Vec<$crate::actor_names::ActorName<'_>> {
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
