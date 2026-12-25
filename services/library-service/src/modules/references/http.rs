use axum::Router;
use axum::extract::{Query, State};
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::response::ApiResponse;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::clients::academic_lookup::{ClassroomRef, SemesterRef};
use crate::clients::student_lookup::StudentSearchQuery;
use crate::modules::policy::domain::BorrowerType;
use crate::state::LibraryState;

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BorrowerSearchItem {
    pub user_id: Uuid,
    pub borrower_type: BorrowerType,
    pub display_name: String,
    pub identifier: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SearchBorrowersQuery {
    pub borrower_type: BorrowerType,
    pub search: Option<String>,
    pub limit: Option<u32>,
}

pub(super) fn router() -> Router<LibraryState> {
    Router::new()
        .route(
            "/library/references/borrowers",
            get(handle_search_borrowers),
        )
        .route("/library/references/semesters", get(handle_list_semesters))
        .route(
            "/library/references/classrooms",
            get(handle_list_classrooms),
        )
}

async fn search_employees(
    state: &LibraryState,
    search: Option<&str>,
    limit: u32,
) -> Result<Vec<BorrowerSearchItem>, AppError> {
    let roster = state.employee_lookup.list_roster_user_ids().await?;
    let names = state.profile_lookup.resolve_names(&roster).await?;
    let needle = search
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_lowercase);
    let mut matched: Vec<BorrowerSearchItem> = roster
        .into_iter()
        .filter_map(|uid| {
            let name = names.get(&uid).cloned().unwrap_or_else(|| {
                let short: String = uid.simple().to_string().chars().take(8).collect();
                format!("Pegawai {short}")
            });
            if let Some(ref q) = needle
                && !name.to_lowercase().contains(q)
            {
                return None;
            }
            Some(BorrowerSearchItem {
                user_id: uid,
                borrower_type: BorrowerType::Employee,
                display_name: name,
                identifier: None,
            })
        })
        .collect();
    matched.sort_by(|a, b| a.display_name.cmp(&b.display_name));
    matched.truncate(usize::try_from(limit).unwrap_or(20));
    Ok(matched)
}

#[utoipa::path(
    get,
    path = "/library/references/borrowers",
    tag = "Library References",
    params(SearchBorrowersQuery),
    responses((status = 200, body = ApiResponse<Vec<BorrowerSearchItem>>))
)]
pub(crate) async fn handle_search_borrowers(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Query(query): Query<SearchBorrowersQuery>,
) -> Result<ApiResponse<Vec<BorrowerSearchItem>>, AppError> {
    assert_permissions(&user, &["library-loans.read"])?;
    let limit = query.limit.unwrap_or(20).clamp(1, 50);
    let items = match query.borrower_type {
        BorrowerType::Student => {
            let rows = state
                .student_lookup
                .search(StudentSearchQuery {
                    search: query.search,
                    limit: Some(limit),
                })
                .await?;
            rows.into_iter()
                .map(|row| BorrowerSearchItem {
                    user_id: row.user_id,
                    borrower_type: BorrowerType::Student,
                    display_name: row.full_name.unwrap_or_else(|| row.nis.clone()),
                    identifier: Some(row.nis),
                })
                .collect()
        }
        BorrowerType::Employee => search_employees(&state, query.search.as_deref(), limit).await?,
    };
    Ok(ApiResponse::ok(items))
}

#[utoipa::path(
    get,
    path = "/library/references/semesters",
    tag = "Library References",
    responses((status = 200, body = ApiResponse<Vec<SemesterRef>>))
)]
pub(crate) async fn handle_list_semesters(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
) -> Result<ApiResponse<Vec<SemesterRef>>, AppError> {
    assert_permissions(&user, &["library-clearance.read"])?;
    Ok(ApiResponse::ok(
        state.academic_lookup.list_semesters().await?,
    ))
}

#[utoipa::path(
    get,
    path = "/library/references/classrooms",
    tag = "Library References",
    responses((status = 200, body = ApiResponse<Vec<ClassroomRef>>))
)]
pub(crate) async fn handle_list_classrooms(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
) -> Result<ApiResponse<Vec<ClassroomRef>>, AppError> {
    assert_permissions(&user, &["library-clearance.read"])?;
    Ok(ApiResponse::ok(
        state.academic_lookup.list_classrooms().await?,
    ))
}
