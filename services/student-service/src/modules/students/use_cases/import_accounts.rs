use platform_core::error::{AppError, Refusal};

use crate::modules::students::http::import_export_dto::{
    BulkImportRowResultDto, BulkImportRowStatus,
};
use crate::platform::account_provisioning::AccountLookupInput;
use crate::state::StudentState;

pub(crate) async fn fail_taken_accounts(
    state: &StudentState,
    results: &mut [BulkImportRowResultDto],
) -> Result<(), AppError> {
    for result in results {
        let Some(row) = result
            .data
            .as_ref()
            .filter(|_| result.status == BulkImportRowStatus::Success)
        else {
            continue;
        };
        let lookup = state
            .account_provisioning
            .lookup(&AccountLookupInput {
                username: Some(row.username.trim().to_owned()),
                nik: Some(row.nik.trim().to_owned()),
            })
            .await?;
        let (field, value) = if lookup.username_taken {
            ("username", &row.username)
        } else if lookup.nik_owner_id.is_some() {
            ("nik", &row.nik)
        } else {
            continue;
        };
        let issue = Refusal::new("REGISTERED_TO_OTHER_ACCOUNT")
            .with("field", field)
            .with("value", value);
        result.issues = vec![issue];
        result.status = BulkImportRowStatus::Failed;
    }
    Ok(())
}
