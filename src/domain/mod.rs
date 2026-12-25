mod byte_range;
mod errors;
mod ids;

pub use byte_range::{ByteRange, ByteRangeError};
pub use ids::{DatasetId, DatasetVersion, FieldId, FlowId, JoinId, SchemaVersion, TraceId};

pub use errors::{
    DiagnosticContextItem, DiagnosticValue, FieldDiagnostic, InvalidDiagnostic,
    InvalidValidationCode, ValidationCode, ValidationError,
};

mod error_budget;
mod identity;
mod input_audit;
mod summary;
mod summary_builder;
pub(crate) use error_budget::{ErrorBudget, ExecutionStop};
pub use summary_builder::{
    SummaryBuildError, SummaryCounter, ValidationCounters, ValidationSummaryBuilder,
};

pub use input_audit::{InputAudit, InputAuditCompletion, InvalidInputAudit, Sha256Digest};

pub use identity::RecordIdentity;
pub use summary::{
    RunMetadata, RunStatus, SchemaKey, ScopeSummary, ValidationMode, ValidationRunOutcome,
    ValidationSummary,
};

pub(crate) mod reference;
pub use reference::*;

mod full_validation;
pub use full_validation::*;

mod persistence;
pub(crate) use persistence::label as persistence_label;
pub use persistence::*;

pub(crate) use persistence::ProtectionEvidence;
