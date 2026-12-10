pub(crate) mod concessions;
pub(crate) mod packages;
pub(crate) mod types;

use axum::Router;
use axum::routing::{get, patch};

use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route(
            "/finance-fee-configs/types",
            get(types::handle_list_fee_types).post(types::handle_create_fee_type),
        )
        .route(
            "/finance-fee-configs/types/{id}",
            patch(types::handle_update_fee_type),
        )
        .route(
            "/finance-fee-configs/packages",
            get(packages::handle_list_fee_packages).post(packages::handle_create_fee_package),
        )
        .route(
            "/finance-fee-configs/packages/{id}",
            patch(packages::handle_update_fee_package),
        )
        .route(
            "/finance-fee-configs/concessions",
            get(concessions::handle_list_concessions).post(concessions::handle_create_concession),
        )
        .route(
            "/finance-fee-configs/concessions/{id}",
            patch(concessions::handle_update_concession),
        )
}
