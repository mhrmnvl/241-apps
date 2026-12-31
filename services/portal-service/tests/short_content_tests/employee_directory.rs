use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use portal_service::clients::employee_directory::{EmployeeDirectory, EmployeeGroup};
use serde_json::{Value, json};
use service_clients::employee::EmployeeClient;
use service_kit::service_client::ServiceClient;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::common::FakeProfileLookup;
use crate::harness::TestResult;

pub(crate) struct Person {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: &'static str,
    pub held: &'static [(&'static str, &'static str)],
}

pub(crate) const fn person(
    number: u128,
    name: &'static str,
    held: &'static [(&'static str, &'static str)],
) -> Person {
    Person {
        id: Uuid::from_u128(number),
        user_id: Uuid::from_u128(number + 1000),
        name,
        held,
    }
}

pub(crate) struct EmployeeApp {
    pub server: MockServer,
    pub names: Arc<FakeProfileLookup>,
}

impl EmployeeApp {
    pub(crate) async fn start(people: &[Person]) -> Self {
        let names = people.iter().map(|person| (person.user_id, person.name));
        let app = Self {
            server: MockServer::start().await,
            names: Arc::new(FakeProfileLookup::of(names)),
        };
        app.answer(people).await;
        app
    }

    pub(crate) async fn answer(&self, people: &[Person]) {
        let rows: Vec<Value> = people
            .iter()
            .map(|person| {
                json!({
                    "id": person.id, "userId": person.user_id,
                    "nip": format!("NIP-{}", person.id.as_u128()),
                    "positions": person.held.iter().map(|held| held.0).collect::<Vec<_>>(),
                    "categoryCodes": person.held.iter().map(|held| held.1).collect::<Vec<_>>(),
                })
            })
            .collect();
        self.reply(ResponseTemplate::new(200).set_body_json(json!({ "data": rows })))
            .await;
    }

    pub(crate) async fn fail(&self) {
        self.reply(ResponseTemplate::new(500)).await;
    }

    async fn reply(&self, response: ResponseTemplate) {
        self.server.reset().await;
        Mock::given(method("GET"))
            .and(path("/employees/directory"))
            .respond_with(response)
            .mount(&self.server)
            .await;
    }

    pub(crate) fn directory(
        &self,
        ttl: Duration,
    ) -> Result<EmployeeDirectory, Box<dyn std::error::Error>> {
        let client = ServiceClient::new(
            ServiceClient::build_http_client()?,
            "token".to_owned(),
            Duration::from_secs(5),
        );
        let client = EmployeeClient::new(client, self.server.uri());
        let names = Arc::clone(&self.names);
        Ok(EmployeeDirectory::new(Some(client), names, ttl))
    }
}

#[tokio::test]
async fn one_group_per_person_with_the_position_of_that_group() -> TestResult {
    let app = EmployeeApp::start(&[
        person(
            1,
            "Aisyah",
            &[("Guru", "EDUCATOR"), ("Wakamad Kurikulum", "LEADERSHIP")],
        ),
        person(
            2,
            "Budi",
            &[("Operator", "EDUCATION_STAFF"), ("Guru", "EDUCATOR")],
        ),
        person(3, "Cici", &[("Kepala TU", "EDUCATION_STAFF")]),
        person(4, "Dedi", &[("Tamu", "GUEST")]),
        person(5, "Euis", &[]),
    ])
    .await;
    let people = app
        .directory(Duration::ZERO)?
        .people()
        .await
        .ok_or("no people")?;
    let found: Vec<_> = people
        .iter()
        .map(|person| (person.position.as_deref(), person.group))
        .collect();
    assert_eq!(
        found,
        [
            (Some("Wakamad Kurikulum"), Some(EmployeeGroup::Leadership)),
            (Some("Guru"), Some(EmployeeGroup::Educator)),
            (Some("Kepala TU"), Some(EmployeeGroup::EducationStaff)),
            (Some("Tamu"), None),
            (None, None),
        ]
    );
    Ok(())
}

#[tokio::test]
async fn an_older_employee_app_gives_people_without_a_group() -> TestResult {
    let app = EmployeeApp::start(&[person(1, "Aisyah", &[])]).await;
    let row =
        json!({ "id": Uuid::from_u128(1), "userId": Uuid::from_u128(1001), "positions": ["Guru"] });
    app.reply(ResponseTemplate::new(200).set_body_json(json!({ "data": [row] })))
        .await;
    let people = app
        .directory(Duration::ZERO)?
        .people()
        .await
        .ok_or("no people")?;
    assert_eq!(people[0].position.as_deref(), Some("Guru"));
    assert_eq!(people[0].group, None);
    Ok(())
}

#[tokio::test]
async fn the_last_good_answer_stays_while_the_employee_app_is_silent() -> TestResult {
    let app = EmployeeApp::start(&[person(1, "Aisyah", &[("Guru", "EDUCATOR")])]).await;
    let directory = app.directory(Duration::ZERO)?;
    assert_eq!(directory.people().await.map(|people| people.len()), Some(1));
    app.fail().await;
    assert_eq!(directory.people().await.map(|people| people.len()), Some(1));
    app.answer(&[person(1, "Aisyah", &[("Guru", "EDUCATOR")])])
        .await;
    app.names.fail_outage.store(true, Ordering::SeqCst);
    assert_eq!(directory.people().await.map(|people| people.len()), Some(1));

    let too_old = app
        .directory(Duration::ZERO)?
        .with_stale_ttl(Duration::ZERO);
    assert!(too_old.people().await.is_none());
    app.names.fail_outage.store(false, Ordering::SeqCst);
    assert!(directory.people().await.is_some());
    app.fail().await;
    let never_answered = app.directory(Duration::ZERO)?;
    assert!(never_answered.people().await.is_none());
    Ok(())
}

#[tokio::test]
async fn many_visitors_ask_the_employee_app_once() -> TestResult {
    let app = EmployeeApp::start(&[person(1, "Aisyah", &[])]).await;
    let directory = app.directory(Duration::from_mins(5))?;
    let (first, second, third) =
        tokio::join!(directory.people(), directory.people(), directory.people());
    assert!(first.is_some() && second.is_some() && third.is_some());
    let asked = app.server.received_requests().await.ok_or("no log")?;
    assert_eq!(asked.len(), 1);

    app.fail().await;
    let silent = app.directory(Duration::from_mins(5))?;
    assert!(silent.people().await.is_none());
    assert!(silent.people().await.is_none());
    let asked = app.server.received_requests().await.ok_or("no log")?;
    assert_eq!(asked.len(), 1);
    Ok(())
}
