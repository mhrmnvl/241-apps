use service_kit::error::AppError;
use uuid::Uuid;

use crate::catalog;
use crate::modules::sso::domain::SsoAppResponseDto;
use crate::modules::sso::policy::can_open_app;
use crate::shared::identity_port::load_user_grants;
use crate::state::IdentityState;

pub async fn execute(
    state: &IdentityState,
    user_id: Uuid,
) -> Result<Vec<SsoAppResponseDto>, AppError> {
    let (role_codes, permissions) = load_user_grants(&state.pool, user_id).await?;
    let mut out = Vec::new();
    for meta in catalog::sso_app_keys() {
        if meta.key == "account" {
            continue;
        }
        let Some(callback) = state.config.sso_apps.get(&meta.key) else {
            continue;
        };
        if !can_open_app(&meta.key, &role_codes, &permissions) {
            continue;
        }
        let origin = url::Url::parse(callback)
            .map_or_else(|_| callback.clone(), |u| u.origin().ascii_serialization());
        out.push(SsoAppResponseDto {
            key: meta.key.clone(),
            label: meta.label.clone(),
            url: format!("{origin}{}", meta.entry_path),
        });
    }
    Ok(out)
}
