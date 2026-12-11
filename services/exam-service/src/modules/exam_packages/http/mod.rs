mod packages;
mod questions;
mod review;

use axum::Router;
use axum::routing::{get, post, put};
use utoipa::OpenApi;

use crate::modules::exam_packages::domain::{
    ExamPackageStatus, PackageReviewAction, QuestionMarker,
};
use crate::modules::exam_packages::dtos::{
    AddPackageQuestionRequest, AdjustPackageItemKeyRequest, AdjustedPackageItemKeyDto,
    ApproveExamPackageRequest, CreateExamPackageRequest, ExamPackageDetailDto, ExamPackageItemDto,
    ExamPackageItemViewDto, ExamPackagePrintDto, ExamPackagePrintItemDto, ExamPackageSummaryDto,
    ExamPackageViewDto, PackageQuestionNoteRequest, PackageQuestionNoteResponseDto,
    PackageReviewDto, RenameExamPackageRequest, ReorderPackageQuestionsRequest,
    ReturnExamPackageRequest, TakePackageQuestionsRequest, UpdatePackageQuestionRequest,
};
use crate::modules::questions::ItemResolution;
use crate::state::ExamState;

#[derive(OpenApi)]
#[openapi(
    paths(
        packages::handle_list_packages,
        packages::handle_create_package,
        packages::handle_get_package,
        packages::handle_rename_package,
        packages::handle_delete_package,
        packages::handle_get_package_print,
        packages::handle_copy_package,
        questions::handle_get_package_question,
        questions::handle_add_package_question,
        questions::handle_take_package_questions,
        questions::handle_reorder_package_questions,
        questions::handle_update_package_question,
        questions::handle_remove_package_question,
        review::handle_submit_package,
        review::handle_approve_package,
        review::handle_return_package,
        review::handle_adjust_item_key
    ),
    components(schemas(
        ExamPackageStatus,
        ItemResolution,
        QuestionMarker,
        PackageReviewAction,
        CreateExamPackageRequest,
        RenameExamPackageRequest,
        AddPackageQuestionRequest,
        UpdatePackageQuestionRequest,
        TakePackageQuestionsRequest,
        ReorderPackageQuestionsRequest,
        ApproveExamPackageRequest,
        PackageQuestionNoteRequest,
        ReturnExamPackageRequest,
        AdjustPackageItemKeyRequest,
        ExamPackageItemDto,
        ExamPackageItemViewDto,
        ExamPackageSummaryDto,
        ExamPackageDetailDto,
        PackageQuestionNoteResponseDto,
        PackageReviewDto,
        ExamPackageViewDto,
        ExamPackagePrintItemDto,
        ExamPackagePrintDto,
        AdjustedPackageItemKeyDto
    ))
)]
pub struct ExamPackagesApi;

pub fn router() -> Router<ExamState> {
    Router::new()
        .route(
            "/exam-packages",
            get(packages::handle_list_packages).post(packages::handle_create_package),
        )
        .route(
            "/exam-packages/{id}",
            get(packages::handle_get_package)
                .patch(packages::handle_rename_package)
                .delete(packages::handle_delete_package),
        )
        .route(
            "/exam-packages/{id}/print",
            get(packages::handle_get_package_print),
        )
        .route(
            "/exam-packages/{id}/copy",
            post(packages::handle_copy_package),
        )
        .route(
            "/exam-packages/{id}/questions",
            post(questions::handle_add_package_question),
        )
        .route(
            "/exam-packages/{id}/questions/take",
            post(questions::handle_take_package_questions),
        )
        .route(
            "/exam-packages/{id}/questions/order",
            put(questions::handle_reorder_package_questions),
        )
        .route(
            "/exam-packages/{id}/questions/{questionId}",
            get(questions::handle_get_package_question)
                .patch(questions::handle_update_package_question)
                .delete(questions::handle_remove_package_question),
        )
        .route(
            "/exam-packages/{id}/submit",
            post(review::handle_submit_package),
        )
        .route(
            "/exam-packages/{id}/approve",
            post(review::handle_approve_package),
        )
        .route(
            "/exam-packages/{id}/return",
            post(review::handle_return_package),
        )
}

pub fn bulk_router() -> Router<ExamState> {
    Router::new().route(
        "/exam-packages/{id}/items/{itemId}/adjust-key",
        post(review::handle_adjust_item_key),
    )
}
