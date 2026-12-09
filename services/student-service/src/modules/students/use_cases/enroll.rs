use chrono::Utc;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::students::domain::enroll_inputs::ValidatedEnrollStudent;
use crate::modules::students::domain::{
    EnrollExistingAccountInput, EnrollExistingAccountResultDto,
};
use crate::modules::students::repo::{enroll_commands, identity_read};
use crate::modules::students::use_cases::ensure_unique_nis_nisn;
use crate::platform::account_provisioning::UpdateAccountProfileInput;
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    input: EnrollExistingAccountInput,
) -> Result<EnrollExistingAccountResultDto, AppError> {
    let data = input.validate()?;

    if let Some(student_id) =
        identity_read::find_student_id_by_user(&state.pool, data.user_id).await?
    {
        return Ok(already_enrolled_dto(student_id));
    }

    if let Err(err) =
        ensure_unique_nis_nisn(&state.pool, Some(&data.nis), Some(&data.nisn), None).await
    {
        if let Some(student_id) =
            identity_read::find_student_id_by_user(&state.pool, data.user_id).await?
        {
            return Ok(already_enrolled_dto(student_id));
        }
        return Err(err);
    }
    let active_semester_id = resolve_active_semester(state, data.classroom_id).await?;
    sync_identity_before_commit(state, &data).await?;

    let admitted_at = Utc::now().with_timezone(&state.tz).date_naive();
    let result = enroll_commands::enroll_existing_account_tx(
        &state.pool,
        &data,
        admitted_at,
        active_semester_id,
    )
    .await?;

    tracing::info!(
        user_id = %data.user_id,
        student_id = %result.student_id,
        application_id = ?data.application_id,
        already_enrolled = result.already_enrolled,
        "student enrollment handover completed"
    );
    Ok(result)
}

fn already_enrolled_dto(student_id: Uuid) -> EnrollExistingAccountResultDto {
    EnrollExistingAccountResultDto {
        student_id,
        parents_linked: 0,
        enrollment_created: false,
        already_enrolled: true,
    }
}

async fn resolve_active_semester(
    state: &StudentState,
    classroom_id: Option<Uuid>,
) -> Result<Option<Uuid>, AppError> {
    if classroom_id.is_none() {
        return Ok(None);
    }
    let semester = state
        .academic_lookup
        .find_active_semester()
        .await?
        .ok_or_else(|| {
            AppError::conflict(
                "NO_ACTIVE_SEMESTER",
                "Tidak ada semester aktif untuk pendaftaran kelas",
            )
        })?;
    Ok(Some(semester.id))
}

async fn sync_identity_before_commit(
    state: &StudentState,
    data: &ValidatedEnrollStudent,
) -> Result<(), AppError> {
    state
        .account_provisioning
        .update_profile(
            data.user_id,
            &UpdateAccountProfileInput {
                name: Some(data.profile.name.clone()),
                nik: Some(data.profile.nik.clone()),
                gender: Some(data.profile.gender.as_str().to_owned()),
                birth_place: Some(data.profile.birth_place.clone()),
                birth_date: Some(data.profile.birth_date),
                email: data.profile.email.clone(),
                phone: data.profile.phone.clone(),
            },
        )
        .await?;
    state
        .account_provisioning
        .assign_role(data.user_id, "STUDENT")
        .await?;
    if let Some(ref address) = data.address {
        state
            .account_provisioning
            .record_address(data.user_id, address)
            .await?;
    }
    Ok(())
}
