use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::clients::employee_directory::{EmployeeGroup, EmployeePerson};
use crate::shared::content::table::PublicationDto;
use crate::shared::content::text::validate_line;
use crate::shared::visibility::ContentStatus;

const MAX_MESSAGE: usize = 200;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeMessageAdminDto {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub employee_name: Option<String>,
    pub employee_position: Option<String>,
    pub message: String,
    #[serde(flatten)]
    pub publication: PublicationDto,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeMessageDto {
    pub id: Uuid,
    pub name: String,
    pub position: Option<String>,
    pub group: Option<EmployeeGroup>,
    pub message: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MessageEmployeeDto {
    pub id: Uuid,
    pub name: String,
    pub position: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct PublishedMessage {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub message: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateEmployeeMessageRequest {
    pub employee_id: Uuid,
    pub message: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateEmployeeMessageRequest {
    pub version: i32,
    pub message: String,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeMessageListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub status: Option<ContentStatus>,
    pub include_deleted: Option<bool>,
}

pub(crate) fn validate_message(raw: &str) -> Result<String, AppError> {
    validate_line(raw, MAX_MESSAGE, "employeeMessage")
}

pub(crate) fn show_to_visitors(
    messages: Vec<PublishedMessage>,
    people: &[EmployeePerson],
) -> Vec<EmployeeMessageDto> {
    let mut shown: Vec<EmployeeMessageDto> = messages
        .into_iter()
        .filter_map(|message| {
            let person = people.iter().find(|p| p.id == message.employee_id)?;
            Some(EmployeeMessageDto {
                id: message.id,
                name: person.name.clone(),
                position: person.position.clone(),
                group: person.group,
                message: message.message,
            })
        })
        .collect();
    shown.sort_by_key(|entry| {
        (
            entry.group.is_none(),
            entry.group,
            entry.name.to_lowercase(),
            entry.id,
        )
    });
    shown
}
