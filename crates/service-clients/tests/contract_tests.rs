mod contract;

use std::collections::HashMap;

use contract::{Provider, TestResult, read_contract};
use jiff::Timestamp;
use reqwest::StatusCode;
use serde_json::{Value, json};
use service_clients::admission::{
    AdmissionClient, AdmissionPaymentStatus, AdmissionPaymentsQuery, AdmissionSearchQuery,
    AdmissionStatusFilter,
};
use service_clients::assessment::AssessmentClient;
use service_clients::employee::{EmployeeClient, PayrollRunStatus, PayrollRunsQuery};
use service_clients::identity::{AccountLookupInput, IdentityClient, UpdateAccountProfileInput};
use service_clients::library::LibraryClient;
use service_clients::presence::PresenceClient;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const ID: Uuid = Uuid::from_u128(7);

macro_rules! check_all {
    ($provider:expr, $client:expr, $($call:ident($($arg:expr),* $(,)?)),+ $(,)?) => {
        $($provider.check(stringify!($call), &$client.$call($($arg),*).await);)+
        assert_eq!($provider.problems(), Vec::<String>::new());
    };
}

#[tokio::test]
async fn identity_answers_what_its_client_reads() -> TestResult {
    let provider = Provider::start(read_contract("identity")?).await;
    let client = IdentityClient::new(Provider::client()?, provider.url());
    let codes = ["32.05".to_owned()];
    let person = [AccountLookupInput {
        username: "budi".to_owned(),
        nik: "3205000000000001".to_owned(),
    }];
    let account = json!({ "username": "budi", "passwordHash": "hash", "roleCode": "STUDENT" });
    let address = json!({
        "street": "Jl. Raya", "rt": "001", "rw": "002", "village": "Sukajaya",
        "district": "Tarogong", "city": "Garut", "province": "Jawa Barat", "postalCode": "44151",
    });
    check_all!(
        provider,
        client,
        school_profile(),
        school_profile_cached(),
        active_religions(),
        religions_by_ids(&[ID]),
        regions_by_codes(&codes),
        addresses_by_user_ids(&[ID]),
        create_account(&account),
        set_account_active(ID, true),
        update_account_profile(ID, &UpdateAccountProfileInput::default()),
        account(ID),
        find_account(Some("budi"), Some("3205000000000001")),
        find_accounts(&person),
        reset_passwords(&[ID], ID),
    );
    client.remove_account(ID).await?;
    client.take_back_account(ID).await?;
    client.assign_role(ID, "STUDENT").await?;
    client.record_address(ID, &address).await?;
    assert_eq!(provider.problems(), Vec::<String>::new());
    Ok(())
}

#[tokio::test]
async fn take_back_account_reports_404_as_error() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path(format!("/accounts/{ID}/take-back")))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    let client = IdentityClient::new(Provider::client()?, server.uri());
    let err = client
        .take_back_account(ID)
        .await
        .err()
        .ok_or("expected 404 error")?;
    assert_eq!(err.status_code(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[tokio::test]
async fn employee_answers_what_its_client_reads() -> TestResult {
    let provider = Provider::start(read_contract("employee")?).await;
    let client = EmployeeClient::new(Provider::client()?, provider.url());
    let runs = PayrollRunsQuery {
        year: Some(2026),
        status: Some(PayrollRunStatus::Approved),
    };
    check_all!(
        provider,
        client,
        employee_id_of_user(ID),
        employee_numbers(ID),
        employee_exists(ID),
        employees_by_ids(&[ID]),
        directory(),
        directory_cached(),
        public_summary(),
        payroll_runs(&runs),
    );
    Ok(())
}

#[tokio::test]
async fn presence_answers_what_its_client_reads() -> TestResult {
    let provider = Provider::start(read_contract("presence")?).await;
    let client = PresenceClient::new(Provider::client()?, provider.url());
    check_all!(
        provider,
        client,
        day_of_users(&[ID], Timestamp::UNIX_EPOCH),
        month_of_users(&[ID], 2026, 12),
        is_period_closed(2026, 12),
    );
    Ok(())
}

#[tokio::test]
async fn admission_answers_what_its_client_reads() -> TestResult {
    let provider = Provider::start(read_contract("admission")?).await;
    let client = AdmissionClient::new(Provider::client()?, provider.url());
    let applications = AdmissionSearchQuery {
        search: Some("Budi".to_owned()),
        status: Some(AdmissionStatusFilter::Accepted),
        wave_id: Some(ID),
    };
    let payments = AdmissionPaymentsQuery {
        statuses: vec![AdmissionPaymentStatus::Pending],
        limit: Some(5),
    };
    let page = client.applications_page(&applications, 1, 50).await?;
    provider.check("applications_page", &Ok::<_, String>(page.data));
    check_all!(
        provider,
        client,
        applications_by_user_ids(&[ID]),
        payments(&payments),
        public_landing(),
        active_waves(),
        active_downloads(),
    );
    Ok(())
}

#[tokio::test]
async fn library_answers_what_its_client_reads() -> TestResult {
    let provider = Provider::start(read_contract("library")?).await;
    let client = LibraryClient::new(Provider::client()?, provider.url());
    check_all!(provider, client, public_titles());
    Ok(())
}

#[tokio::test]
async fn assessment_answers_what_its_client_reads() -> TestResult {
    let contract = read_contract("assessment")?;
    assert!(contract["paths"]["/exam-scores"]["post"].is_object());
    let provider = Provider::start(contract).await;
    let client = AssessmentClient::new(Provider::client()?, provider.url());
    check_all!(provider, client, report_card_averages(&[ID]));
    Ok(())
}

fn rename_field(value: &mut Value, from: &str, to: &str) {
    match value {
        Value::Object(fields) => {
            if let Some(moved) = fields.remove(from) {
                fields.insert(to.to_owned(), moved);
            }
            fields
                .values_mut()
                .for_each(|field| rename_field(field, from, to));
        }
        Value::Array(rows) => rows.iter_mut().for_each(|row| rename_field(row, from, to)),
        _ => {}
    }
}

#[tokio::test]
async fn a_changed_contract_is_noticed() -> TestResult {
    let mut renamed = read_contract("employee")?;
    rename_field(&mut renamed, "nip", "employeeNumber");
    let mut removed = read_contract("employee")?;
    let paths = removed["paths"].as_object_mut().ok_or("no paths")?;
    paths.remove("/employees/by-ids").ok_or("no such path")?;
    let mut stricter = read_contract("employee")?;
    stricter["components"]["schemas"]["EmployeeIdsInput"]["required"] = json!(["ids", "reason"]);

    let mut found = HashMap::new();
    for (name, contract) in [
        ("renamed", renamed),
        ("removed", removed),
        ("stricter", stricter),
    ] {
        let provider = Provider::start(contract).await;
        let client = EmployeeClient::new(Provider::client()?, provider.url());
        provider.check("employees", &client.employees_by_ids(&[ID]).await);
        found.insert(name, provider.problems().join("; "));
    }
    assert_eq!(
        found["renamed"],
        "employees.nip: not filled by the contract"
    );
    assert!(found["removed"].contains("POST /employees/by-ids: no such endpoint"));
    assert_eq!(
        found["stricter"],
        "POST /employees/by-ids: missing field reason"
    );
    Ok(())
}
