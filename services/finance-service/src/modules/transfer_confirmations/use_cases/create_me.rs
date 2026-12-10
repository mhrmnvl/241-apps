use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use platform_core::error::AppError;
use platform_core::storage::ObjectStoragePort;
use serde_json::json;
use uuid::Uuid;

use super::write_confirmation_audit;
use crate::modules::bills::find_bills_by_ids;
use crate::modules::cash_accounts::find_cash_account_by_id_tx;
use crate::modules::ledger::next_document_number_tx;
use crate::modules::transfer_confirmations::domain::{
    TransferConfirmationItemInput, TransferConfirmationRow, validate_create_bills,
    validate_create_items, validate_optional_note, validate_target_bank_account,
};
use crate::modules::transfer_confirmations::dto::TransferConfirmationDto;
use crate::modules::transfer_confirmations::repo::{
    CreateConfirmationRepoInput, NewConfirmationItemRepoInput, NewProofRepoInput, writer,
};
use crate::shared::enums::DocPrefix;
use crate::shared::proof_upload::{
    ProofUploadError, build_proof_storage_key, validate_proof_upload,
};
use crate::state::FinanceState;

pub(in crate::modules::transfer_confirmations) struct CreateMeConfirmationInput {
    pub payer_user_id: Uuid,
    pub target_cash_account_id: Uuid,
    pub transfer_date: NaiveDate,
    pub items: Vec<TransferConfirmationItemInput>,
    pub note: Option<String>,
    pub file_name: String,
    pub file_bytes: Vec<u8>,
}

pub(in crate::modules::transfer_confirmations) async fn execute(
    state: &FinanceState,
    mut input: CreateMeConfirmationInput,
) -> Result<TransferConfirmationDto, ProofUploadError> {
    validate_create_items(&input.items)?;
    let note = validate_optional_note(input.note.as_deref())?;
    let file_bytes = std::mem::take(&mut input.file_bytes);
    let validated_proof = validate_proof_upload(&input.file_name, file_bytes)?;
    let size_bytes = i32::try_from(validated_proof.size_bytes)
        .map_err(|_| AppError::bad_request("Ukuran berkas bukti tidak valid"))?;

    let cash_account =
        find_cash_account_by_id_tx(&state.pool, input.target_cash_account_id).await?;
    let bank = validate_target_bank_account(
        cash_account,
        "Rekening bank tujuan tidak ditemukan",
        "Konfirmasi transfer hanya boleh ditujukan ke rekening bank",
    )?;
    let total_amount = load_and_validate_bills(state, input.payer_user_id, &input.items).await?;

    let proof_id = Uuid::new_v4();
    let storage_key = build_proof_storage_key(proof_id);
    let repo_input = build_repo_input(
        &input,
        bank.id,
        total_amount,
        note,
        NewProofRepoInput {
            id: proof_id,
            original_name: validated_proof.original_name,
            mime_type: validated_proof.mime_type.to_owned(),
            size_bytes,
            storage_key,
            uploaded_by: input.payer_user_id,
        },
    );
    let created = upload_and_persist(state, repo_input, validated_proof.bytes).await?;

    write_confirmation_audit(
        state,
        input.payer_user_id,
        "finance-transfer-confirmations.create",
        created.id,
        json!({
            "confirmationNumber": created.confirmation_number,
            "targetCashAccountId": created.target_cash_account_id,
            "transferDate": created.transfer_date.to_string(),
            "amount": created.amount,
        }),
    )
    .await;

    Ok(TransferConfirmationDto::from(created))
}

async fn upload_and_persist(
    state: &FinanceState,
    repo_input: CreateConfirmationRepoInput,
    proof_bytes: Vec<u8>,
) -> Result<TransferConfirmationRow, ProofUploadError> {
    let storage_key = repo_input.proof_file.storage_key.clone();
    state
        .storage
        .put(&storage_key, proof_bytes, &repo_input.proof_file.mime_type)
        .await?;
    match persist_confirmation(state, repo_input).await {
        Ok(row) => Ok(row),
        Err(err) => {
            delete_object_safely(state.storage.as_ref(), &storage_key).await;
            Err(err.into())
        }
    }
}

async fn load_and_validate_bills(
    state: &FinanceState,
    payer_user_id: Uuid,
    items: &[TransferConfirmationItemInput],
) -> Result<i64, AppError> {
    let unique_bill_ids: Vec<Uuid> = items
        .iter()
        .map(|i| i.bill_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let loaded = find_bills_by_ids(&state.pool, &unique_bill_ids).await?;
    let by_id: HashMap<Uuid, _> = loaded.into_iter().map(|b| (b.id, b)).collect();
    validate_create_bills(payer_user_id, items, &by_id)
}

fn build_repo_input(
    input: &CreateMeConfirmationInput,
    target_cash_account_id: Uuid,
    amount: i64,
    note: Option<String>,
    proof_file: NewProofRepoInput,
) -> CreateConfirmationRepoInput {
    CreateConfirmationRepoInput {
        id: Uuid::new_v4(),
        confirmation_number: String::new(),
        payer_user_id: input.payer_user_id,
        target_cash_account_id,
        transfer_date: input.transfer_date,
        amount,
        note,
        proof_file,
        items: input
            .items
            .iter()
            .map(|item| NewConfirmationItemRepoInput {
                id: Uuid::new_v4(),
                bill_id: item.bill_id,
                bill_item_id: item.bill_item_id,
                amount: item.amount,
            })
            .collect(),
    }
}

async fn persist_confirmation(
    state: &FinanceState,
    mut repo_input: CreateConfirmationRepoInput,
) -> Result<TransferConfirmationRow, AppError> {
    let mut tx = state.pool.begin().await?;
    repo_input.confirmation_number =
        next_document_number_tx(&mut tx, DocPrefix::Trf, repo_input.transfer_date).await?;
    let created = writer::create_with_proof_and_items_tx(&mut tx, &repo_input).await?;
    tx.commit().await?;
    Ok(created)
}

async fn delete_object_safely(storage: &dyn ObjectStoragePort, key: &str) {
    if let Err(err) = storage.delete(key).await {
        tracing::error!(storage_key = %key, error = %err, "failed to delete transfer confirmation proof object");
    }
}
