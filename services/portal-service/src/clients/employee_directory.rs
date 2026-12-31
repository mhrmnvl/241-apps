use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use service_clients::employee::{EmployeeClient, EmployeeDirectoryRow};
use service_kit::error::AppError;
use service_kit::profiles::{NameProfile, ProfileLookup};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::clients::kept_answer::KeptAnswer;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EmployeeGroup {
    Leadership,
    Educator,
    EducationStaff,
}

impl EmployeeGroup {
    const ALL: [Self; 3] = [Self::Leadership, Self::Educator, Self::EducationStaff];

    const fn category_code(self) -> &'static str {
        match self {
            Self::Leadership => "LEADERSHIP",
            Self::Educator => "EDUCATOR",
            Self::EducationStaff => "EDUCATION_STAFF",
        }
    }
}

#[derive(Debug, Clone)]
pub struct EmployeePerson {
    pub id: Uuid,
    pub name: String,
    pub position: Option<String>,
    pub group: Option<EmployeeGroup>,
}

impl EmployeePerson {
    fn new(row: EmployeeDirectoryRow, name: String) -> Self {
        let held = EmployeeGroup::ALL.into_iter().find_map(|group| {
            let of_group = |code: &String| code == group.category_code();
            let at = row.category_codes.iter().position(of_group)?;
            Some((group, at))
        });
        let at = held.map_or(0, |(_, at)| at);
        Self {
            id: row.id,
            name,
            position: row.positions.into_iter().nth(at),
            group: held.map(|(group, _)| group),
        }
    }
}

pub struct EmployeeDirectory {
    client: Option<EmployeeClient>,
    profile_lookup: Arc<dyn ProfileLookup<NameProfile>>,
    people: KeptAnswer<Arc<[EmployeePerson]>>,
}

impl EmployeeDirectory {
    pub fn new(
        client: Option<EmployeeClient>,
        profile_lookup: Arc<dyn ProfileLookup<NameProfile>>,
        ttl: Duration,
    ) -> Self {
        Self {
            client,
            profile_lookup,
            people: KeptAnswer::new("employee directory", ttl),
        }
    }

    #[must_use]
    pub const fn with_stale_ttl(mut self, stale_ttl: Duration) -> Self {
        self.people.set_stale_ttl(stale_ttl);
        self
    }

    pub async fn people(&self) -> Option<Arc<[EmployeePerson]>> {
        let client = self.client.as_ref()?;
        self.people.get(|| self.load(client)).await
    }

    async fn load(&self, client: &EmployeeClient) -> Result<Arc<[EmployeePerson]>, AppError> {
        let rows = client.directory().await?;
        let user_ids: Vec<Uuid> = rows.iter().map(|row| row.user_id).collect();
        let mut profiles = self.profile_lookup.find_by_user_ids(&user_ids).await?;
        Ok(rows
            .into_iter()
            .filter_map(|row| {
                let profile = profiles.remove(&row.user_id)?;
                Some(EmployeePerson::new(row, profile.name))
            })
            .collect())
    }
}
