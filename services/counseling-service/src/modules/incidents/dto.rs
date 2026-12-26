use jiff::civil::Date;
use service_kit::pagination::SortOrder;
use uuid::Uuid;

use super::domain::{IncidentKind, IncidentSortBy, IncidentStatus};
use crate::modules::ethics::EthicsSeverity;

#[derive(Debug, Clone, Default)]
pub(crate) struct ListIncidentsFilter {
    pub kind: Option<IncidentKind>,
    pub student_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub severity: Option<EthicsSeverity>,
    pub status: Option<IncidentStatus>,
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub search: Option<String>,
    pub sort_by: IncidentSortBy,
    pub sort_order: SortOrder,
}
