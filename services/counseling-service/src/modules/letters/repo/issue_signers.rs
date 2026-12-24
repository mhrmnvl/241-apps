use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::attachments::lock_active_attachment_in_tx;
use crate::modules::letters::domain::{
    LetterSignerSnapshotDto, LetterType, SignerPosition, SignerRoleSlot,
};
use crate::modules::letters::repo::LetterSignerRecord;
use crate::modules::letters::use_cases::signer_people::SignerPeople;

async fn find_default_signer_id_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    role_slot: SignerRoleSlot,
) -> Result<Option<Uuid>, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT id
         FROM counseling_signers
         WHERE role_slot = $1::text
           AND is_default = TRUE
           AND is_active = TRUE
           AND deleted_at IS NULL
         LIMIT 1",
    )
    .bind(role_slot)
    .fetch_optional(&mut **tx)
    .await?)
}

async fn lock_signer_snapshot_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    signer_id: Uuid,
    position: SignerPosition,
    people: &SignerPeople,
) -> Result<LetterSignerSnapshotDto, AppError> {
    let signer: Option<LetterSignerRecord> = sqlx::query_as(
        "SELECT id, employee_id, user_id, name, title, nip, role_slot::text AS role_slot,
                signature_attachment_id, is_default, is_active, created_at, updated_at
         FROM counseling_signers
         WHERE id = $1 AND deleted_at IS NULL
         FOR SHARE",
    )
    .bind(signer_id)
    .fetch_optional(&mut **tx)
    .await?;
    let signer = signer
        .map(|row| people.apply(row))
        .ok_or_else(|| AppError::bad_request("SIGNER_NOT_FOUND"))?;
    if let Some(sig_att_id) = signer.signature_attachment_id {
        lock_active_attachment_in_tx(tx, sig_att_id).await?;
    }
    Ok(LetterSignerSnapshotDto {
        position,
        id: signer.id,
        name: signer.name,
        title: signer.title,
        nip: signer.nip,
        role_slot: signer.role_slot,
        signature_attachment_id: signer.signature_attachment_id,
    })
}

pub(super) async fn resolve_signers_snapshot_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    letter_type: LetterType,
    primary: Option<Uuid>,
    secondary: Option<Uuid>,
    people: &SignerPeople,
) -> Result<(Option<Uuid>, Option<Uuid>, Vec<LetterSignerSnapshotDto>), AppError> {
    let primary_id = match primary {
        Some(sid) => Some(sid),
        None => find_default_signer_id_in_tx(tx, SignerRoleSlot::Principal).await?,
    };
    let secondary_id = match secondary {
        Some(sid) => Some(sid),
        None if matches!(
            letter_type,
            LetterType::WarningLetter | LetterType::StatementLetter
        ) =>
        {
            find_default_signer_id_in_tx(tx, SignerRoleSlot::StudentAffairs).await?
        }
        None => None,
    };
    let mut signers = Vec::new();
    if let Some(pid) = primary_id {
        signers.push(lock_signer_snapshot_in_tx(tx, pid, SignerPosition::Primary, people).await?);
    }
    if let Some(sid) = secondary_id {
        signers.push(lock_signer_snapshot_in_tx(tx, sid, SignerPosition::Secondary, people).await?);
    }
    Ok((primary_id, secondary_id, signers))
}
