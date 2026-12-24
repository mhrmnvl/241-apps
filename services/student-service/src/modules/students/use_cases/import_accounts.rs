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
    let (accepted, asked): (Vec<_>, Vec<_>) = results
        .iter_mut()
        .filter(|result| result.status == BulkImportRowStatus::Success)
        .filter_map(|result| {
            let row = result.data.as_ref()?;
            let account = AccountLookupInput {
                username: row.username.trim().to_owned(),
                nik: row.nik.trim().to_owned(),
            };
            Some((result, account))
        })
        .unzip();
    let found = state.account_provisioning.lookup(&asked).await?;
    for ((result, account), lookup) in accepted.into_iter().zip(asked).zip(found) {
        let (field, value) = if lookup.username_taken {
            ("username", account.username)
        } else if lookup.nik_owner_id.is_some() {
            ("nik", account.nik)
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
