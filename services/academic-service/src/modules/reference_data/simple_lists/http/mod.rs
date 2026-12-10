pub(super) mod dto;
mod handlers;

use axum::routing::{get, post};
use axum::{Extension, Router};

use super::kind::SimpleListKind;
use crate::state::AcademicState;

pub(crate) fn router() -> Router<AcademicState> {
    let mut app = Router::new();
    for kind in SimpleListKind::ALL {
        app = app.merge(list_router(kind));
    }
    app
}

fn list_router(kind: SimpleListKind) -> Router<AcademicState> {
    let path = kind.path();
    let base = format!("/{path}");
    let active = format!("/{path}/active");
    let by_ids = format!("/{path}/by-ids");
    let by_id = format!("/{path}/{{id}}");
    let summary = format!("/{path}/{{id}}/summary");

    Router::new()
        .route(
            &base,
            get(handlers::handle_list).post(handlers::handle_create),
        )
        .route(&active, get(handlers::handle_active))
        .route(&by_ids, post(handlers::handle_by_ids))
        .route(
            &by_id,
            get(handlers::handle_get)
                .patch(handlers::handle_update)
                .delete(handlers::handle_delete),
        )
        .route(&summary, get(handlers::handle_summary))
        .layer(Extension(kind))
}
