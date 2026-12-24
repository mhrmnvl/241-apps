use uuid::Uuid;

use super::domain::{
    APPLICATION_VERIFIED_MESSAGE, APPLICATION_VERIFIED_TITLE, ReadinessInput,
    is_ready_for_verification,
};
use super::repo;
use crate::modules::notifications;
use crate::shared::enums::AdmissionNotificationType;
use crate::state::AdmissionState;

pub(crate) async fn verify_when_ready(
    state: &AdmissionState,
    application_id: Uuid,
    verified_by_id: Option<Uuid>,
) -> bool {
    let mut verified = false;
    let outcome: Result<(), platform_core::error::AppError> = async {
        let Some(snapshot) = repo::find_snapshot(&state.pool, application_id).await? else {
            return Ok(());
        };
        let required_type_ids = repo::find_required_type_ids(&state.pool).await?;
        let ready = is_ready_for_verification(&ReadinessInput {
            status: snapshot.status,
            required_type_ids: &required_type_ids,
            documents: &snapshot.documents,
            payment_status: snapshot.payment_status,
        });
        if !ready {
            return Ok(());
        }
        verified = repo::mark_verified(
            &state.pool,
            application_id,
            verified_by_id,
            &required_type_ids,
        )
        .await?;
        if verified {
            notifications::notify_best_effort(
                &state.pool,
                application_id,
                AdmissionNotificationType::StatusChange,
                APPLICATION_VERIFIED_TITLE,
                APPLICATION_VERIFIED_MESSAGE,
            )
            .await;
        }
        Ok(())
    }
    .await;

    if let Err(err) = outcome {
        tracing::error!(application_id = %application_id, error = %err, "automatic verification failed");
    }
    verified
}
