use std::collections::HashSet;

use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use super::inputs::{
    CreateNavItemInput, NavDestination, UpdateNavItemInput, ValidatedNavCreate, ValidatedNavUpdate,
};

fn validate_label(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let count = trimmed.chars().count();
    if count == 0 || count > 60 {
        return Err(AppError::bad_request(
            "Label navigasi wajib diisi maksimal 60 karakter",
        ));
    }
    Ok(trimmed.to_owned())
}

fn validate_display_order(order: i32) -> Result<i32, AppError> {
    if order < 0 {
        return Err(AppError::bad_request("Urutan tampil tidak boleh negatif"));
    }
    Ok(order)
}

fn has_control_or_backslash(raw: &str) -> bool {
    raw.bytes()
        .any(|b| matches!(b, b'\\' | b'\r' | b'\n' | b'\t') || b < 0x20 || b == 0x7f)
}

fn validate_route_key(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let count = trimmed.chars().count();
    if count == 0 || count > 60 || has_control_or_backslash(trimmed) || trimmed.starts_with("//") {
        return Err(AppError::bad_request(
            "routeKey harus diisi maksimal 60 karakter dan tidak boleh diawali '//'",
        ));
    }
    Ok(trimmed.to_owned())
}

fn validate_external_url(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let count = trimmed.chars().count();
    if count == 0 || count > 500 || has_control_or_backslash(trimmed) {
        return Err(AppError::bad_request(
            "externalUrl wajib diisi maksimal 500 karakter",
        ));
    }
    let parsed = reqwest::Url::parse(trimmed)
        .map_err(|_| AppError::bad_request("externalUrl harus berupa URL http/https yang valid"))?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return Err(AppError::bad_request(
            "externalUrl harus menggunakan skema http atau https",
        ));
    }
    Ok(trimmed.to_owned())
}

fn resolve_destination(
    page_id: Option<Uuid>,
    route_key: Option<&str>,
    external_url: Option<&str>,
) -> Result<NavDestination, AppError> {
    let route = route_key.map(validate_route_key).transpose()?;
    let external = external_url.map(validate_external_url).transpose()?;
    let count = usize::from(page_id.is_some())
        + usize::from(route.is_some())
        + usize::from(external.is_some());
    if count != 1 {
        return Err(AppError::bad_request(
            "Item navigasi harus memiliki tepat satu tujuan (pageId, routeKey, atau externalUrl)",
        ));
    }
    if let Some(pid) = page_id {
        return Ok(NavDestination::Page(pid));
    }
    if let Some(key) = route {
        return Ok(NavDestination::RouteKey(key));
    }
    if let Some(url) = external {
        return Ok(NavDestination::ExternalUrl(url));
    }
    Err(AppError::bad_request("Tujuan navigasi tidak valid"))
}

fn patch_to_opt<T>(field: PatchField<T>) -> Option<T> {
    match field {
        PatchField::Set(value) => Some(value),
        PatchField::Unchanged | PatchField::Clear => None,
    }
}

pub(crate) fn validate_reorder_ids(
    item_ids: &[Uuid],
    existing_ids: &[Uuid],
) -> Result<Vec<i32>, AppError> {
    let mut seen = HashSet::with_capacity(item_ids.len());
    let existing_set: HashSet<Uuid> = existing_ids.iter().copied().collect();
    for &id in item_ids {
        if !seen.insert(id) {
            return Err(AppError::bad_request("Terdapat ID item navigasi duplikat"));
        }
        if !existing_set.contains(&id) {
            return Err(AppError::bad_request("Item navigasi tidak ditemukan"));
        }
    }
    (0..item_ids.len())
        .map(i32::try_from)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| AppError::bad_request("Jumlah item navigasi melebihi batas urutan"))
}

impl CreateNavItemInput {
    pub(crate) fn validate(self) -> Result<ValidatedNavCreate, AppError> {
        let label = validate_label(&self.label)?;
        let destination = resolve_destination(
            self.page_id,
            self.route_key.as_deref(),
            self.external_url.as_deref(),
        )?;
        let display_order = self.display_order.map(validate_display_order).transpose()?;
        let is_active = self.is_active.unwrap_or(true);
        Ok(ValidatedNavCreate {
            label,
            destination,
            display_order,
            is_active,
        })
    }
}

impl UpdateNavItemInput {
    pub(crate) fn validate(self) -> Result<ValidatedNavUpdate, AppError> {
        let label = self.label.as_deref().map(validate_label).transpose()?;
        let display_order = self.display_order.map(validate_display_order).transpose()?;
        let any_destination = self.page_id.is_changed()
            || self.route_key.is_changed()
            || self.external_url.is_changed();
        let destination = if any_destination {
            Some(resolve_destination(
                patch_to_opt(self.page_id),
                patch_to_opt(self.route_key).as_deref(),
                patch_to_opt(self.external_url).as_deref(),
            )?)
        } else {
            None
        };
        Ok(ValidatedNavUpdate {
            label,
            destination,
            display_order,
            is_active: self.is_active,
        })
    }
}
