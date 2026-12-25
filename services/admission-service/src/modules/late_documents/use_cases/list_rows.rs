use jiff::Timestamp;
use jiff::civil::Date;

use crate::modules::late_documents::domain::dto::{
    LateDocumentCountsDto, LateDocumentMissingDate, LateDocumentQuery, LateDocumentRowDto,
    LateDocumentStatus, LateDocumentStatusFilter, LateDocumentUrgency,
};
use crate::modules::late_documents::domain::policy::{
    compare_by_urgency, derive_late_document, limit_date_of,
};
use crate::modules::late_documents::repo::LateDocumentPair;

pub(super) fn build_row(
    pair: &LateDocumentPair,
    start_date: Option<Date>,
    overdue_after: Option<Timestamp>,
    now: Timestamp,
) -> LateDocumentRowDto {
    let limit_date = limit_date_of(start_date, pair.document_type.late_due_months);
    let (status, urgency) = derive_late_document(
        pair.document.as_ref().map(|d| d.status),
        now,
        limit_date,
        overdue_after,
    );
    LateDocumentRowDto {
        application_id: pair.application_id,
        registration_number: pair.registration_number.clone(),
        applicant_name: pair.applicant_name.clone(),
        application_status: pair.application_status,
        wave_name: pair.wave_name.clone(),
        grade_level: pair.grade_level,
        document_type_id: pair.document_type.id,
        document_type_name: pair.document_type.name.clone(),
        document_id: pair.document.as_ref().map(|d| d.id),
        file_id: pair.document.as_ref().map(|d| d.file_id),
        file_name: pair.document.as_ref().map(|d| d.file_name.clone()),
        file_mime_type: pair.document.as_ref().map(|d| d.file_mime_type.clone()),
        status,
        urgency,
        limit_date,
        note: pair.document.as_ref().and_then(|d| d.note.clone()),
    }
}

fn matches_query(
    pair: &LateDocumentPair,
    row: &LateDocumentRowDto,
    query: &LateDocumentQuery,
    search_lower: Option<&str>,
) -> bool {
    let filter = query.status.unwrap_or(LateDocumentStatusFilter::Open);
    let state_ok = match filter {
        LateDocumentStatusFilter::Open => row.status != LateDocumentStatus::Approved,
        LateDocumentStatusFilter::Missing => row.status == LateDocumentStatus::Missing,
        LateDocumentStatusFilter::Pending => row.status == LateDocumentStatus::Pending,
        LateDocumentStatusFilter::Rejected => row.status == LateDocumentStatus::Rejected,
        LateDocumentStatusFilter::Approved => row.status == LateDocumentStatus::Approved,
    };
    if !state_ok {
        return false;
    }
    if query
        .document_type_id
        .is_some_and(|dt| row.document_type_id != dt)
    {
        return false;
    }
    if query.wave_id.is_some_and(|w| pair.wave_id != w) {
        return false;
    }
    search_lower.is_none_or(|needle| {
        row.applicant_name.to_lowercase().contains(needle)
            || row.registration_number.to_lowercase().contains(needle)
    })
}

pub(super) fn compute_counts(
    all: &[(&LateDocumentPair, LateDocumentRowDto)],
) -> LateDocumentCountsDto {
    let mut counts = LateDocumentCountsDto {
        on_time: 0,
        late: 0,
        overdue: 0,
        complete: 0,
    };
    for (_, row) in all {
        if row.status == LateDocumentStatus::Approved {
            counts.complete += 1;
            continue;
        }
        match row.urgency {
            LateDocumentUrgency::OnTime => counts.on_time += 1,
            LateDocumentUrgency::Late => counts.late += 1,
            LateDocumentUrgency::Overdue => counts.overdue += 1,
        }
    }
    counts
}

pub(super) fn filter_and_sort_rows(
    all: Vec<(&LateDocumentPair, LateDocumentRowDto)>,
    query: &LateDocumentQuery,
) -> Vec<LateDocumentRowDto> {
    let search_lower = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);
    let mut matched: Vec<LateDocumentRowDto> = all
        .into_iter()
        .filter(|(p, r)| matches_query(p, r, query, search_lower.as_deref()))
        .map(|(_, r)| r)
        .collect();
    matched.sort_by(|a, b| {
        compare_by_urgency(
            a.urgency,
            &a.registration_number,
            b.urgency,
            &b.registration_number,
        )
        .then_with(|| a.application_id.cmp(&b.application_id))
        .then_with(|| a.document_type_id.cmp(&b.document_type_id))
    });
    matched
}

pub(super) fn missing_dates(
    start_date: Option<Date>,
    end_date: Option<Date>,
) -> Vec<LateDocumentMissingDate> {
    let mut out = Vec::new();
    if start_date.is_none() {
        out.push(LateDocumentMissingDate::Start);
    }
    if end_date.is_none() {
        out.push(LateDocumentMissingDate::End);
    }
    out
}
