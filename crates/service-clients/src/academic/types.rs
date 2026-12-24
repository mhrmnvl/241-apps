use serde::{Deserialize, Deserializer, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcademicYearSummary {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SemesterContext {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    #[serde(default)]
    pub academic_year_name: Option<String>,
    #[serde(default)]
    pub type_id: Option<Uuid>,
    #[serde(default, deserialize_with = "semester_type_label")]
    pub type_name: Option<String>,
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    pub sequence: i32,
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomDetail {
    pub id: Uuid,
    pub code: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub display_name: Option<String>,
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    #[serde(default)]
    pub capacity: i32,
    #[serde(default)]
    pub grade_level: Option<i32>,
    #[serde(default)]
    pub grade_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassroomSummary {
    pub id: Uuid,
    pub code: String,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GradeSummary {
    pub id: Uuid,
    pub level: i32,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GradeLevelRef {
    pub level: i32,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptionSummary {
    pub id: Uuid,
    pub name: String,
    #[serde(default)]
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubjectSummary {
    pub id: Uuid,
    #[serde(default)]
    pub code: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SupervisedClassroom {
    pub id: Uuid,
    pub code: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub grade_id: Option<Uuid>,
    #[serde(default)]
    pub grade_name: Option<String>,
    #[serde(default)]
    pub grade_level: Option<i32>,
}

impl From<ClassroomDetail> for SupervisedClassroom {
    fn from(classroom: ClassroomDetail) -> Self {
        Self {
            id: classroom.id,
            code: classroom.code,
            name: classroom.name,
            grade_id: Some(classroom.grade_id),
            grade_name: classroom.grade_name,
            grade_level: classroom.grade_level,
        }
    }
}

fn semester_type_label<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let name = Option::<String>::deserialize(deserializer)?;
    Ok(
        name.map(|name| match name.trim().to_ascii_uppercase().as_str() {
            "ODD" => "Ganjil".to_owned(),
            "EVEN" => "Genap".to_owned(),
            _ => name,
        }),
    )
}

impl SemesterContext {
    #[must_use]
    pub fn is_even(&self) -> bool {
        self.type_name
            .as_deref()
            .is_some_and(|name| name.to_ascii_lowercase().contains("genap"))
    }

    #[must_use]
    pub fn display_name(&self) -> String {
        let parts: Vec<&str> = [&self.type_name, &self.academic_year_name]
            .into_iter()
            .flatten()
            .map(|part| part.trim())
            .filter(|part| !part.is_empty())
            .collect();
        if parts.is_empty() {
            return "Semester".to_owned();
        }
        parts.join(" ")
    }
}

impl ClassroomDetail {
    #[must_use]
    pub fn display_name(&self) -> String {
        self.display_name.as_ref().unwrap_or(&self.code).clone()
    }
}
