use platform_core::error::ErrorEnvelope;
use platform_core::response::{ApiResponse, PaginatedResponse};
use utoipa::openapi::path::{
    HttpMethod, Operation, OperationBuilder, Parameter, ParameterBuilder, ParameterIn, PathItem,
    PathItemBuilder,
};
use utoipa::openapi::request_body::{RequestBody, RequestBodyBuilder};
use utoipa::openapi::response::{Response, ResponseBuilder};
use utoipa::openapi::schema::{KnownFormat, ObjectBuilder, Ref, SchemaFormat, Type};
use utoipa::openapi::security::SecurityRequirement;
use utoipa::openapi::{Content, ContentBuilder, OpenApi, Required};
use utoipa::{IntoParams, OpenApi as OpenApiTrait, ToSchema};

use super::domain::{
    CreateSimpleListRequest, SimpleListIdsRequest, SimpleListItemDto, SimpleListSummaryDto,
    UpdateSimpleListRequest,
};
use super::http::dto::SimpleListQuery;
use super::kind::SimpleListKind;

const PAGINATED_ITEMS: &str = "PaginatedResponse_SimpleListItemDto";
const ITEM_RES: &str = "ApiResponse_SimpleListItemDto";
const SUMMARY_LIST: &str = "ApiResponse_Vec_SimpleListSummaryDto";
const SUMMARY_OPT: &str = "ApiResponse_Option_SimpleListSummaryDto";

#[derive(OpenApiTrait)]
#[openapi(components(schemas(
    SimpleListItemDto,
    SimpleListSummaryDto,
    CreateSimpleListRequest,
    UpdateSimpleListRequest,
    SimpleListIdsRequest,
    PaginatedResponse<SimpleListItemDto>,
    ApiResponse<SimpleListItemDto>,
    ApiResponse<Vec<SimpleListSummaryDto>>,
    ApiResponse<Option<SimpleListSummaryDto>>,
)))]
struct SimpleListsSchemas;

fn json_content(schema_name: &str) -> Content {
    ContentBuilder::new()
        .schema(Some(Ref::from_schema_name(schema_name)))
        .build()
}

fn json_res(schema_name: &str) -> Response {
    ResponseBuilder::new()
        .description("")
        .content("application/json", json_content(schema_name))
        .build()
}

fn json_body(schema_name: &str) -> RequestBody {
    RequestBodyBuilder::new()
        .required(Some(Required::True))
        .content("application/json", json_content(schema_name))
        .build()
}

fn id_param() -> Parameter {
    let schema = ObjectBuilder::new()
        .schema_type(Type::String)
        .format(Some(SchemaFormat::KnownFormat(KnownFormat::Uuid)))
        .build();
    ParameterBuilder::new()
        .name("id")
        .parameter_in(ParameterIn::Path)
        .required(Required::True)
        .schema(Some(schema))
        .build()
}

fn finalize_op(
    tag: String,
    op_id: String,
    scheme: &str,
    mut builder: OperationBuilder,
    errors: &[&str],
) -> Operation {
    let err = ErrorEnvelope::name();
    builder = builder
        .tag(tag)
        .operation_id(Some(op_id))
        .security(SecurityRequirement::new(scheme, Vec::<String>::new()));
    for status in errors {
        builder = builder.response(*status, json_res(&err));
    }
    builder.build()
}

fn pub_op(kind: SimpleListKind, verb: &str, b: OperationBuilder, errs: &[&str]) -> Operation {
    let op_id = format!("{verb}_{}", kind.table_name());
    finalize_op(kind.tag().to_owned(), op_id, "bearerAuth", b, errs)
}

fn int_op(kind: SimpleListKind, verb: &str, b: OperationBuilder, errs: &[&str]) -> Operation {
    let tag = format!("{} Internal", kind.tag());
    let op_id = format!("{verb}_{}", kind.table_name());
    finalize_op(tag, op_id, "provisioningToken", b, errs)
}

fn public_base_item(kind: SimpleListKind) -> PathItem {
    let desc = format!("List {} ({}.read)", kind.label(), kind.permission_prefix());
    let list_b = OperationBuilder::new()
        .description(Some(desc))
        .parameters(Some(SimpleListQuery::into_params(|| {
            Some(ParameterIn::Query)
        })))
        .response("200", json_res(PAGINATED_ITEMS));
    let create_b = OperationBuilder::new()
        .request_body(Some(json_body(&CreateSimpleListRequest::name())))
        .response("201", json_res(ITEM_RES));
    PathItemBuilder::new()
        .operation(
            HttpMethod::Get,
            pub_op(kind, "list", list_b, &["400", "401", "403"]),
        )
        .operation(
            HttpMethod::Post,
            pub_op(kind, "create", create_b, &["400", "401", "403", "409"]),
        )
        .build()
}

fn public_by_id_item(kind: SimpleListKind) -> PathItem {
    let get_b = OperationBuilder::new()
        .parameter(id_param())
        .response("200", json_res(ITEM_RES));
    let upd_b = OperationBuilder::new()
        .parameter(id_param())
        .request_body(Some(json_body(&UpdateSimpleListRequest::name())))
        .response("200", json_res(ITEM_RES));
    let del_res = ResponseBuilder::new()
        .description(format!("{} deleted", kind.label()))
        .build();
    let del_b = OperationBuilder::new()
        .parameter(id_param())
        .response("204", del_res);
    let del_errs: &[&str] = if kind.checks_occupation_usage() {
        &["401", "403", "404", "409", "503"]
    } else {
        &["401", "403", "404"]
    };
    PathItemBuilder::new()
        .operation(
            HttpMethod::Get,
            pub_op(kind, "get", get_b, &["401", "403", "404"]),
        )
        .operation(
            HttpMethod::Patch,
            pub_op(kind, "update", upd_b, &["400", "401", "403", "404", "409"]),
        )
        .operation(HttpMethod::Delete, pub_op(kind, "delete", del_b, del_errs))
        .build()
}

fn register_internal_paths(doc: &mut OpenApi, kind: SimpleListKind) {
    let path = kind.path();
    let active_b = OperationBuilder::new().response("200", json_res(SUMMARY_LIST));
    let summary_b = OperationBuilder::new()
        .parameter(id_param())
        .response("200", json_res(SUMMARY_OPT));
    let by_ids_b = OperationBuilder::new()
        .request_body(Some(json_body(&SimpleListIdsRequest::name())))
        .response("200", json_res(SUMMARY_LIST));
    doc.paths.paths.insert(
        format!("/{path}/active"),
        PathItem::new(
            HttpMethod::Get,
            int_op(kind, "list_active", active_b, &["401"]),
        ),
    );
    doc.paths.paths.insert(
        format!("/{path}/{{id}}/summary"),
        PathItem::new(
            HttpMethod::Get,
            int_op(kind, "get_summary", summary_b, &["401"]),
        ),
    );
    doc.paths.paths.insert(
        format!("/{path}/by-ids"),
        PathItem::new(
            HttpMethod::Post,
            int_op(kind, "list_by_ids", by_ids_b, &["400", "401"]),
        ),
    );
}

pub(crate) fn merge_openapi(doc: &mut OpenApi) {
    doc.merge(SimpleListsSchemas::openapi());
    for kind in SimpleListKind::ALL {
        let path = kind.path();
        doc.paths
            .paths
            .insert(format!("/{path}"), public_base_item(kind));
        doc.paths
            .paths
            .insert(format!("/{path}/{{id}}"), public_by_id_item(kind));
        register_internal_paths(doc, kind);
    }
}
