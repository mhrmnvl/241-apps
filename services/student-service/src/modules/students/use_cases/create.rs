use platform_core::error::AppError;

use crate::modules::enrollments;
use crate::modules::students::domain::{CreateStudentInput, StudentCreatedDto, StudentStatus};
use crate::modules::students::repo::commands;
use crate::modules::students::use_cases::{compensate_provisioned_account, ensure_unique_nis_nisn};
use crate::platform::account_provisioning::{ProvisionAccountInput, ProvisionAccountProfileInput};
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    input: CreateStudentInput,
) -> Result<StudentCreatedDto, AppError> {
    let data = input.validate()?;
    ensure_unique_nis_nisn(&state.pool, Some(&data.nis), Some(&data.nisn), None).await?;

    let password_hash = state.password_hasher.hash(data.password).await?;
    let provisioned = state
        .account_provisioning
        .provision(&ProvisionAccountInput {
            identifier: data.identifier,
            password_hash,
            role_code: Some("STUDENT".to_owned()),
            profile: Some(ProvisionAccountProfileInput {
                name: data.name,
                nik: data.nik,
                gender: data.gender.as_str().to_owned(),
                birth_place: data.birth_place,
                birth_date: data.birth_date,
                email: data.email,
                phone: data.phone,
                address: None,
            }),
        })
        .await?;

    let student = match commands::create_student_tx(
        &state.pool,
        provisioned.id,
        &data.nis,
        &data.nisn,
        data.grade_id,
    )
    .await
    {
        Ok(row) => row,
        Err(err) => {
            compensate_provisioned_account(state, provisioned.id).await;
            return Err(err);
        }
    };

    if let Some(classroom_id) = data.classroom_id {
        enrollments::ensure_enrollment(state, student.id, classroom_id).await?;
    }

    let status = StudentStatus::parse(&student.status)?;
    Ok(StudentCreatedDto {
        id: student.id,
        user_id: student.user_id,
        nis: student.nis,
        nisn: student.nisn,
        status,
        grade_id: student.grade_id,
    })
}
