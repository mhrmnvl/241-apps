use std::time::Duration;

use service_clients::library::{LibraryClient, LibraryTitle};

use crate::clients::kept_answer::KeptAnswer;

pub struct LibraryShelf {
    client: Option<LibraryClient>,
    titles: KeptAnswer<Vec<LibraryTitle>>,
}

impl LibraryShelf {
    pub fn new(client: Option<LibraryClient>, ttl: Duration) -> Self {
        Self {
            client,
            titles: KeptAnswer::new("library titles", ttl),
        }
    }

    pub async fn titles(&self) -> Vec<LibraryTitle> {
        let Some(client) = self.client.as_ref() else {
            return Vec::new();
        };
        let titles = self.titles.get(|| client.public_titles()).await;
        titles.unwrap_or_default()
    }
}
