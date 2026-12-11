use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdminPageListQuery {
    pub include_deleted: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreatePageInput {
    pub title: String,
    pub body: String,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdatePageInput {
    pub version: i32,
    pub title: Option<String>,
    pub slug: Option<String>,
    pub body: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub meta_title: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub meta_description: PatchField<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PageVersionInput {
    pub version: i32,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateNavItemInput {
    pub label: String,
    pub page_id: Option<Uuid>,
    pub route_key: Option<String>,
    pub external_url: Option<String>,
    pub display_order: Option<i32>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateNavItemInput {
    pub label: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub page_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub route_key: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub external_url: PatchField<String>,
    pub display_order: Option<i32>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReorderNavItemsInput {
    pub item_ids: Vec<Uuid>,
}

#[derive(Debug, Clone)]
pub(crate) enum NavDestination {
    Page(Uuid),
    RouteKey(String),
    ExternalUrl(String),
}

impl NavDestination {
    pub(crate) fn as_columns(&self) -> (Option<Uuid>, Option<&str>, Option<&str>) {
        match self {
            Self::Page(id) => (Some(*id), None, None),
            Self::RouteKey(key) => (None, Some(key.as_str()), None),
            Self::ExternalUrl(url) => (None, None, Some(url.as_str())),
        }
    }

    pub(crate) fn page_id(&self) -> Option<Uuid> {
        match self {
            Self::Page(id) => Some(*id),
            Self::RouteKey(_) | Self::ExternalUrl(_) => None,
        }
    }
}

pub(crate) struct ValidatedPageCreate {
    pub title: String,
    pub base_slug: String,
    pub body: String,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
}

pub(crate) struct ValidatedPageUpdate {
    pub version: i32,
    pub title: Option<String>,
    pub slug: Option<String>,
    pub body: Option<String>,
    pub meta_title: PatchField<String>,
    pub meta_description: PatchField<String>,
}

pub(crate) struct ValidatedNavCreate {
    pub label: String,
    pub destination: NavDestination,
    pub display_order: Option<i32>,
    pub is_active: bool,
}

pub(crate) struct ValidatedNavUpdate {
    pub label: Option<String>,
    pub destination: Option<NavDestination>,
    pub display_order: Option<i32>,
    pub is_active: Option<bool>,
}
