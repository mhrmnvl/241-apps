use std::time::Duration;

use serde::Serialize;
use service_clients::admission::{
    AdmissionActiveWaves, AdmissionClient, AdmissionDocument, AdmissionDownload, AdmissionLanding,
    AdmissionQuestion, AdmissionStep, AdmissionWave,
};
use utoipa::ToSchema;

use crate::clients::kept_answer::KeptAnswer;

#[derive(Debug, Clone, Default, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PublicAdmissionDto {
    pub steps: Vec<AdmissionStep>,
    pub questions: Vec<AdmissionQuestion>,
    pub waves: Option<Vec<AdmissionWave>>,
    pub documents: Vec<AdmissionDocument>,
    pub downloads: Vec<AdmissionDownload>,
}

pub struct AdmissionInfo {
    client: Option<AdmissionClient>,
    landing: KeptAnswer<AdmissionLanding>,
    waves: KeptAnswer<AdmissionActiveWaves>,
    downloads: KeptAnswer<Vec<AdmissionDownload>>,
}

impl AdmissionInfo {
    pub fn new(client: Option<AdmissionClient>, ttl: Duration) -> Self {
        Self {
            client,
            landing: KeptAnswer::new("admission landing", ttl),
            waves: KeptAnswer::new("admission waves", ttl),
            downloads: KeptAnswer::new("admission downloads", ttl),
        }
    }

    pub async fn current(&self) -> PublicAdmissionDto {
        let Some(client) = self.client.as_ref() else {
            return PublicAdmissionDto::default();
        };
        let (landing, active, downloads) = tokio::join!(
            self.landing.get(|| client.public_landing()),
            self.waves.get(|| client.active_waves()),
            self.downloads.get(|| client.active_downloads()),
        );
        let (steps, questions) = landing.map_or_default(|l| (l.steps.items, l.faq.items));
        let (waves, documents) = active.map(|a| (a.waves, a.document_types)).unzip();
        PublicAdmissionDto {
            steps,
            questions,
            waves,
            documents: documents.unwrap_or_default(),
            downloads: downloads.unwrap_or_default(),
        }
    }
}
