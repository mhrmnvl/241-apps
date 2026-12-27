pub mod seed_admin;
pub mod seed_regions;
pub mod sync;

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

const PERMISSIONS_JSON: &str = include_str!("../../catalog/permissions.json");
const ROLES_JSON: &str = include_str!("../../catalog/default_roles.json");
const MODULE_APPS_JSON: &str = include_str!("../../catalog/module_apps.json");

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogPermission {
    pub module: String,
    pub action: String,
    pub code: String,
    pub description: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogRole {
    pub code: String,
    pub name: String,
    pub description: String,
    pub structural: bool,
    pub is_break_glass: bool,
    pub grants: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RolesDocument {
    break_glass_role_code: String,
    native_exam_roles: Vec<String>,
    applicant_role_code: String,
    #[serde(rename = "roles")]
    role_entries: Vec<CatalogRole>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionAppMeta {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SsoAppMeta {
    pub key: String,
    pub label: String,
    pub permission_apps: Vec<String>,
    #[serde(default)]
    pub entry_path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModuleMeta {
    app: String,
    label: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModuleAppsDocument {
    permission_apps: Vec<PermissionAppMeta>,
    actions: HashMap<String, String>,
    modules: HashMap<String, ModuleMeta>,
    sso_apps: Vec<SsoAppMeta>,
}

static PERMISSIONS: OnceLock<Vec<CatalogPermission>> = OnceLock::new();
static ROLES_DOC: OnceLock<RolesDocument> = OnceLock::new();
static MODULE_APPS_DOC: OnceLock<ModuleAppsDocument> = OnceLock::new();
static STRUCTURAL_CODES: OnceLock<Vec<String>> = OnceLock::new();

fn roles_doc() -> &'static RolesDocument {
    ROLES_DOC.get_or_init(|| {
        serde_json::from_str(ROLES_JSON).unwrap_or(RolesDocument {
            break_glass_role_code: String::new(),
            native_exam_roles: Vec::new(),
            applicant_role_code: String::new(),
            role_entries: Vec::new(),
        })
    })
}

fn module_apps_doc() -> &'static ModuleAppsDocument {
    MODULE_APPS_DOC.get_or_init(|| serde_json::from_str(MODULE_APPS_JSON).unwrap_or_default())
}

pub fn system_permissions() -> &'static [CatalogPermission] {
    PERMISSIONS.get_or_init(|| serde_json::from_str(PERMISSIONS_JSON).unwrap_or_default())
}

pub fn default_roles() -> &'static [CatalogRole] {
    &roles_doc().role_entries
}

pub fn break_glass_role_code() -> &'static str {
    &roles_doc().break_glass_role_code
}

pub fn applicant_role_code() -> &'static str {
    &roles_doc().applicant_role_code
}

pub fn native_exam_role_codes() -> &'static [String] {
    &roles_doc().native_exam_roles
}

pub fn structural_role_codes() -> &'static [String] {
    STRUCTURAL_CODES.get_or_init(|| {
        default_roles()
            .iter()
            .filter(|r| r.structural)
            .map(|r| r.code.clone())
            .collect()
    })
}

pub fn is_structural_role(code: &str) -> bool {
    structural_role_codes().iter().any(|item| item == code)
}

pub fn permission_apps() -> &'static [PermissionAppMeta] {
    &module_apps_doc().permission_apps
}

pub fn app_for_module(module: &str) -> &'static str {
    module_apps_doc()
        .modules
        .get(module)
        .map_or("platform", |meta| meta.app.as_str())
}

pub fn app_label(app: &str) -> Option<&'static str> {
    permission_apps()
        .iter()
        .find(|meta| meta.key == app)
        .map(|meta| meta.label.as_str())
}

pub fn module_label(module: &str) -> Option<&'static str> {
    let meta = module_apps_doc().modules.get(module)?;
    Some(meta.label.as_str())
}

pub fn action_label(action: &str) -> Option<&'static str> {
    module_apps_doc().actions.get(action).map(String::as_str)
}

pub fn sso_app_keys() -> &'static [SsoAppMeta] {
    &module_apps_doc().sso_apps
}

pub fn is_sso_app_key(key: &str) -> bool {
    sso_app_keys().iter().any(|item| item.key == key)
}

pub fn sso_app_meta(key: &str) -> Option<&'static SsoAppMeta> {
    sso_app_keys().iter().find(|item| item.key == key)
}
