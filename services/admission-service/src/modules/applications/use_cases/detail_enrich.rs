use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::applicant::{
    ApplicationDetailDto, ApplicationUserSummaryDto, NamedRefDto, find_application_detail_by_id,
};
use crate::state::AdmissionState;

pub(crate) async fn load_admin_detail(
    state: &AdmissionState,
    application_id: Uuid,
) -> Result<Option<ApplicationDetailDto>, AppError> {
    let Some(mut detail) =
        find_application_detail_by_id(&state.pool, state.reference_lookup.as_ref(), application_id)
            .await?
    else {
        return Ok(None);
    };

    let rel_ids: Vec<Uuid> = detail.religion_id.into_iter().collect();
    let (user_res, rel_res) = tokio::try_join!(
        state.account_provisioning.find_summary(detail.user_id),
        state.reference_lookup.list_religions(&rel_ids),
    )?;
    detail.user = user_res.map(|u| ApplicationUserSummaryDto {
        id: u.id,
        identifier: u.identifier,
        last_login_at: u.last_login_at,
    });
    detail.religion = detail.religion_id.and_then(|rid| {
        rel_res
            .into_iter()
            .find(|r| r.id == rid)
            .map(|r| NamedRefDto {
                id: r.id,
                name: r.name,
            })
    });
    Ok(Some(detail))
}
