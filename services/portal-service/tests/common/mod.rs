use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use portal_service::clients::admission_info::AdmissionInfo;
use portal_service::clients::employee_directory::EmployeeDirectory;
use portal_service::clients::library_shelf::LibraryShelf;
use service_kit::error::AppError;
use service_kit::profiles::{NameProfile, ProfileLookup};
use uuid::Uuid;

pub(crate) fn no_employees() -> Arc<EmployeeDirectory> {
    let nobody = Arc::new(FakeProfileLookup::new(Uuid::nil(), ""));
    Arc::new(EmployeeDirectory::new(None, nobody, Duration::ZERO))
}

pub(crate) fn no_admission() -> Arc<AdmissionInfo> {
    Arc::new(AdmissionInfo::new(None, Duration::ZERO))
}

pub(crate) fn no_library() -> Arc<LibraryShelf> {
    Arc::new(LibraryShelf::new(None, Duration::ZERO))
}

pub(crate) struct FakeProfileLookup {
    names: HashMap<Uuid, String>,
    pub(crate) fail_outage: AtomicBool,
}

impl FakeProfileLookup {
    pub(crate) fn new(user_id: Uuid, name: &str) -> Self {
        Self::of([(user_id, name)])
    }

    pub(crate) fn of<'a>(names: impl IntoIterator<Item = (Uuid, &'a str)>) -> Self {
        Self {
            names: names
                .into_iter()
                .map(|(user_id, name)| (user_id, name.to_owned()))
                .collect(),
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
