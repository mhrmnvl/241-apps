use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use service_kit::service_client::ServiceClient;
use utoipa::ToSchema;

use crate::provider::Provider;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LibraryTitle {
    pub title: String,
    pub author: String,
    pub category: String,
    pub available: bool,
}

pub struct LibraryClient {
    provider: Provider,
}

impl LibraryClient {
    pub fn new(client: ServiceClient, base_url: impl Into<String>) -> Self {
        Self {
            provider: Provider::new(client, base_url),
        }
    }

    pub async fn public_titles(&self) -> Result<Vec<LibraryTitle>, AppError> {
        self.provider.get("/library/public-titles").await
    }
}
