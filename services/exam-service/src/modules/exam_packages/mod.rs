mod domain;
mod dtos;
mod http;
mod repo;
mod use_cases;

pub use crate::modules::questions::ItemResolution;
pub use domain::{
    AdjustedPackageItemKey, ExamPackage, ExamPackageDetail, ExamPackagePrintView,
    ExamPackageStatus, ExamPackageSummary, ExamPackageView, MAX_PACKAGE_QUESTIONS,
    MAX_TITLE_LENGTH, PACKAGE_CHANGED_MESSAGE, PackageEdit, PackageItem, PackageItemView,
    PackagePrintItem, PackageQuestionNote, PackageReview, PackageReviewAction, QuestionMarker,
    assert_can_change, assert_can_review, assert_can_schedule, assert_can_submit,
    assert_can_take_from, assert_editable, assert_not_own_review, assert_override_matches_type,
    normalize_title, question_marker,
};
pub use dtos::{
    AddPackageQuestionRequest, AdjustPackageItemKeyRequest, AdjustedPackageItemKeyDto,
    ApproveExamPackageRequest, CreateExamPackageRequest, ExamPackageDetailDto, ExamPackageItemDto,
    ExamPackageItemViewDto, ExamPackagePrintDto, ExamPackagePrintItemDto, ExamPackageQuery,
    ExamPackageSummaryDto, ExamPackageViewDto, PackageQuestionNoteRequest,
    PackageQuestionNoteResponseDto, PackageReviewDto, RenameExamPackageRequest,
    ReorderPackageQuestionsRequest, ReturnExamPackageRequest, TakePackageQuestionsRequest,
    UpdatePackageQuestionRequest,
};
pub use http::{ExamPackagesApi, bulk_router, router};
pub use use_cases::{
    add_questions_atomic, find_package_detail, find_package_status, find_packages_by_ids,
    load_paper_sources_for_package,
};
