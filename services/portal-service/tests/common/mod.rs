use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::profiles::{NameProfile, ProfileLookup};
use uuid::Uuid;

pub(crate) struct FakeProfileLookup {
    names: HashMap<Uuid, String>,
    pub(crate) fail_outage: AtomicBool,
}

impl FakeProfileLookup {
    pub(crate) fn new(user_id: Uuid, name: &str) -> Self {
        let mut names = HashMap::new();
        names.insert(user_id, name.to_owned());
        Self {
            names,
            fail_outage: AtomicBool::new(false),
        }
    }
}

#[async_trait]
impl ProfileLookup<NameProfile> for FakeProfileLookup {
    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, NameProfile>, AppError> {
        if self.fail_outage.load(Ordering::SeqCst) {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        let mut out = HashMap::new();
        for &id in user_ids {
            if let Some(name) = self.names.get(&id) {
                out.insert(
                    id,
                    NameProfile {
                        is_active: true,
                        avatar_storage_key: None,
                        user_id: id,
                        username: "editor".to_owned(),
                        name: name.clone(),
                    },
                );
            }
        }
        Ok(out)
    }
}
