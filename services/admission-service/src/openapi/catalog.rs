use utoipa::OpenApi;
use utoipa::openapi::OpenApi as OpenApiDoc;

use crate::modules::announcements::AnnouncementsApi;
use crate::modules::bank_accounts::BankAccountsApi;
use crate::modules::document_types::DocumentTypesApi;
use crate::modules::files::FilesApi;
use crate::modules::notifications::NotificationsApi;
use crate::modules::waves::WavesApi;

pub(super) fn merge_catalog(doc: &mut OpenApiDoc) {
    doc.merge(FilesApi::openapi());
    doc.merge(NotificationsApi::openapi());
    doc.merge(WavesApi::openapi());
    doc.merge(BankAccountsApi::openapi());
    doc.merge(DocumentTypesApi::openapi());
    doc.merge(AnnouncementsApi::openapi());
}
