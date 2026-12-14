use std::fmt;

use async_trait::async_trait;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RdmStep {
    Login,
    Classes,
    Template,
    Import,
    Rows,
    Send,
    Cancel,
    Weights,
}

impl RdmStep {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Login => "login",
            Self::Classes => "classes",
            Self::Template => "template",
            Self::Import => "import",
            Self::Rows => "rows",
            Self::Send => "send",
            Self::Cancel => "cancel",
            Self::Weights => "weights",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RdmTemplateKind {
    Sumatif,
    Sas,
}

impl RdmTemplateKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sumatif => "sumatif",
            Self::Sas => "sas",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Sumatif => "Sumatif",
            Self::Sas => "SAS",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RdmClassEntry {
    pub rdm_class_id: String,
    pub class_name: String,
    pub subject_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RdmReportRow {
    pub student_id: String,
    pub nis: String,
    pub nisn: String,
    pub score: String,
    pub predicate: String,
    pub description: String,
    pub guidance_description: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RdmClassWeights {
    pub summative: f64,
    pub final_weight: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RdmRows {
    pub rows: Vec<RdmReportRow>,
    pub sent: bool,
    pub weights: RdmClassWeights,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RdmImportResult {
    pub imported: usize,
    pub rejected: usize,
    pub duplicates: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RdmGatewayError {
    pub step: RdmStep,
    pub message: String,
    pub auth: bool,
}

impl RdmGatewayError {
    pub fn new(step: RdmStep, message: impl Into<String>) -> Self {
        Self {
            step,
            message: message.into(),
            auth: false,
        }
    }

    pub fn auth(step: RdmStep, message: impl Into<String>) -> Self {
        Self {
            step,
            message: message.into(),
            auth: true,
        }
    }
}

impl fmt::Display for RdmGatewayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for RdmGatewayError {}

#[async_trait]
pub trait RdmSession: Send + Sync {
    async fn classes(&self) -> Result<Vec<RdmClassEntry>, RdmGatewayError>;

    async fn template(
        &self,
        kind: RdmTemplateKind,
        rdm_class_id: &str,
    ) -> Result<Vec<u8>, RdmGatewayError>;

    async fn import_workbook(
        &self,
        kind: RdmTemplateKind,
        rdm_class_id: &str,
        file: &[u8],
        file_name: &str,
    ) -> Result<RdmImportResult, RdmGatewayError>;

    async fn rows(&self, rdm_class_id: &str) -> Result<RdmRows, RdmGatewayError>;

    async fn send(&self, rdm_class_id: &str, rows: &[RdmReportRow]) -> Result<(), RdmGatewayError>;

    async fn cancel_send(&self, rdm_class_id: &str) -> Result<(), RdmGatewayError>;

    async fn save_weights(
        &self,
        rdm_class_id: &str,
        weights: RdmClassWeights,
    ) -> Result<(), RdmGatewayError>;
}

#[async_trait]
pub trait RdmGateway: Send + Sync {
    async fn open_session(
        &self,
        username: &str,
        password: &str,
    ) -> Result<Box<dyn RdmSession>, RdmGatewayError>;
}

pub struct UnconfiguredRdmGateway;

#[async_trait]
impl RdmGateway for UnconfiguredRdmGateway {
    async fn open_session(
        &self,
        _username: &str,
        _password: &str,
    ) -> Result<Box<dyn RdmSession>, RdmGatewayError> {
        Err(RdmGatewayError::new(
            RdmStep::Login,
            "Integrasi RDM belum dikonfigurasi",
        ))
    }
}
