//! Explicit Full + audit pipeline. Ordinary CLI/UI constructors never activate
//! it. Execution, source metadata, PKs and projections share one schema/run.
use super::{full::FullServicePorts, session::bind_audit_namespace};
use crate::engine::flow_execution::FlowRecordObserver;
use crate::*;
use std::{collections::BTreeMap, error::Error, fmt};
#[path = "snapshot_validation.rs"]
mod snapshot;
pub use snapshot::{
    HistoricalNamespaceRead, HistoricalOriginReview, HistoricalSnapshotPreflight,
    HistoricalSnapshotValidationRequest,
};

/// Result of [`HistoricalValidationService::preflight_cross_run`]: the history
/// line a cross-run validation with these parameters would extend in this
/// archive, and the reporting period it binds. `base_generation` is `None`
/// when the namespace has never been written. Like the snapshot preflight it
/// proves nothing about a later run, which observes the generation again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct HistoricalCrossRunPreflight {
    pub base_generation: Option<SnapshotRevision>,
    pub year: u16,
    /// Exactly one of month and quarter, as the profile declares.
    pub month: Option<u8>,
    pub quarter: Option<u8>,
}

/// The organization parameters are typed and explicit; there is no inferred
/// period or organization, and the caller supplies a non-sensitive archive ID.
pub struct HistoricalValidationRequest {
    pub validation: ValidationRequest,
    pub parameters: BTreeMap<String, NamespaceValue>,
    pub submission_id: String,
}

/// Adapter request for CLI/forms. Text is bound using the SAME compiled source
/// resolved for the run; string parameters never undergo numeric guessing.
pub struct HistoricalTextValidationRequest {
    pub validation: ValidationRequest,
    pub parameters: BTreeMap<String, String>,
    pub submission_id: String,
}
enum RequestInput {
    Typed(HistoricalValidationRequest),
    /// The flag admits the snapshot workflow, which is a preview only.
    Text(HistoricalTextValidationRequest, bool),
}

/// A sink may contain partial output on error. Its owner must use atomic report
/// publication, exactly as with ValidationSink. No Vec of diffs is required.
pub trait HistoricalAuditSink {
    fn on_diff(&mut self, diff: &HistoricalDiff) -> Result<(), ReportError>;
    fn on_summary(&mut self, summary: &HistoricalAuditSummary) -> Result<(), ReportError>;
}

#[derive(Debug)]
#[non_exhaustive]
pub enum HistoricalValidationError {
    InvalidRequest,
    Cancelled,
    Validation(ValidationRunError),
    Resolution(SchemaResolutionError),
    Persistence(PersistenceError),
    Protection(ProtectionError),
    Approval(SessionApprovalError),
    Audit(HistoricalAuditError),
    Report(ReportError),
}
impl From<PersistenceError> for HistoricalValidationError {
    fn from(error: PersistenceError) -> Self {
        Self::Persistence(error)
    }
}
impl fmt::Display for HistoricalValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidRequest => {
                "la verifica storica richiede l’analisi completa del flusso, un identificativo di invio valido e parametri compatibili"
            }
            Self::Cancelled => "validazione storica annullata prima del termine dell’anteprima",
            Self::Validation(_) => "errore tecnico nella validazione storica dei file",
            Self::Resolution(_) => "caricamento dello schema per lo storico non riuscito",
            Self::Persistence(_) => "controllo preliminare dell’archivio storico non riuscito",
            Self::Protection(_) => "la protezione dell’archivio storico non è compatibile",
            Self::Approval(_) => "preparazione dell’archivio storico non riuscita",
            Self::Audit(_) => "confronto con lo storico non riuscito",
            Self::Report(_) => "scrittura del report storico non riuscita; l’approvazione non è disponibile",
        })
    }
}
impl Error for HistoricalValidationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Validation(e) => Some(e),
            Self::Resolution(e) => Some(e),
            Self::Persistence(e) => Some(e),
            Self::Protection(e) => Some(e),
            Self::Approval(e) => Some(e),
            Self::Audit(e) => Some(e),
            Self::Report(e) => Some(e),
            _ => None,
        }
    }
}

/// Invalid, cancelled or inconclusive runs return their real validation outcome
/// with no approval capability. Only a successful audit can construct Preview.
pub enum HistoricalValidationOutcome<'repo> {
    ValidationOnly(Box<ValidationRunOutcome>),
    Preview(Box<HistoricalValidationPreview<'repo>>),
}

/// Owned client review descriptor. It names one immutable candidate AND its
/// observed base generation. It cannot be deserialized into an approval token;
/// callers obtain it from the actual preview they present for review.
/// ```compile_fail
/// let _: lintra::HistoricalReview = serde_json::from_str("{}").unwrap();
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct HistoricalReview {
    format_version: u32,
    base_generation: Option<SnapshotRevision>,
    candidate_revision: SnapshotRevision,
    candidate_fingerprint: Fingerprint,
    #[serde(skip_serializing_if = "Option::is_none")]
    history_commitment: Option<Sha256Digest>,
}
impl HistoricalReview {
    pub fn base_generation(&self) -> Option<SnapshotRevision> {
        self.base_generation
    }
    pub fn candidate_revision(&self) -> SnapshotRevision {
        self.candidate_revision
    }
    /// Explicit CLI confirmation, generated AFTER preview. This is a human
    /// review binding, not authentication or a replacement for repository CAS.
    pub fn confirmation(&self) -> String {
        use std::fmt::Write;
        let mut value = format!("APPROVE {} ", self.candidate_revision.value());
        for byte in self.candidate_fingerprint.as_bytes() {
            // Writing to a String cannot fail.
            write!(&mut value, "{byte:02x}").expect("la formattazione del testo non può fallire");
        }
        value
    }
}

/// Holds the exact reviewed candidate and repository. Writing reports or
/// constructing this object does not mutate storage; approval is a separate call.
pub struct HistoricalValidationPreview<'repo> {
    outcome: ValidationRunOutcome,
    audit: HistoricalAuditSummary,
    approval: ApprovalPreview<'repo>,
    history_commitment: Option<Sha256Digest>,
    origins: Vec<HistoricalOriginReview>,
}
impl HistoricalValidationPreview<'_> {
    pub fn review(&self) -> HistoricalReview {
        HistoricalReview {
            format_version: 1,
            base_generation: self.approval.expected_generation(),
            candidate_revision: self.snapshot().revision(),
            candidate_fingerprint: self.snapshot().source().fingerprint().clone(),
            history_commitment: self.history_commitment.clone(),
        }
    }
    /// UI/CLI adapters keep the descriptor actually presented to their user.
    /// A review from another candidate/base fails before report publication or
    /// storage access. The existing approval method remains API-compatible.
    pub fn approve_reviewed(
        &mut self,
        review: &HistoricalReview,
        cancellation: &CancellationToken,
        publish_reports: impl FnOnce(
            &ValidationRunOutcome,
            &HistoricalAuditSummary,
            &HistoricalSnapshot,
        ) -> Result<(), ReportError>,
    ) -> Result<CommitReceipt, SessionApprovalError> {
        if review != &self.review() {
            return Err(SessionApprovalError::InvalidBinding);
        }
        self.approve_commit(cancellation, publish_reports)
    }
    pub fn outcome(&self) -> &ValidationRunOutcome {
        &self.outcome
    }
    pub fn history_origins(&self) -> &[HistoricalOriginReview] {
        &self.origins
    }
    pub fn audit(&self) -> &HistoricalAuditSummary {
        &self.audit
    }
    pub fn snapshot(&self) -> &HistoricalSnapshot {
        self.approval.snapshot()
    }
    pub fn state(&self) -> Option<SessionState> {
        self.approval.state()
    }
    pub fn cancel(&mut self) -> Result<(), SessionApprovalError> {
        self.approval.cancel()
    }
    /// The adapter must finish publishing ALL required run/audit reports in this
    /// callback. Failure prevents the transaction; a later CAS/storage failure
    /// remains explicit even if report publication already succeeded.
    pub fn approve_commit(
        &mut self,
        cancellation: &CancellationToken,
        publish_reports: impl FnOnce(
            &ValidationRunOutcome,
            &HistoricalAuditSummary,
            &HistoricalSnapshot,
        ) -> Result<(), ReportError>,
    ) -> Result<CommitReceipt, SessionApprovalError> {
        self.approval.approve_commit(cancellation, |snapshot| {
            publish_reports(&self.outcome, &self.audit, snapshot)
        })
    }
    pub fn resolve_outcome(&mut self) -> Result<CommitResolution, SessionApprovalError> {
        self.approval.resolve_outcome()
    }
}

impl ValidationService {
    /// D-21: whether [`HistoricalValidationService::validate_text`] of
    /// `schema_key` runs the snapshot workflow (a profile the audit-only path
    /// refuses, as CAD). The CLI offers such a run as a preview only, never for
    /// approval. The schema alone answers: opening an archive can already write
    /// it (T-UR-180). A schema neither path resolves is an error.
    pub fn text_runs_as_snapshot(
        &self,
        schema_key: &SchemaKey,
    ) -> Result<bool, HistoricalValidationError> {
        match self
            .schema_registry
            .resolve_historical_validation(schema_key)
        {
            Ok(_) => Ok(false),
            Err(error) => self
                .schema_registry
                .resolve_historical_snapshot(schema_key)
                .map(|_| true)
                .map_err(|_| HistoricalValidationError::Resolution(error)),
        }
    }
}

/// All dependencies are explicit. The repository is verified against the key
/// before input access, including when this namespace has never been written.
pub struct HistoricalValidationService<'service, 'repo> {
    validation: &'service ValidationService,
    repository: &'repo dyn PersistentContextRepository,
    protector: &'service IdentityProtector,
}
impl<'service, 'repo> HistoricalValidationService<'service, 'repo> {
    pub fn new(
        validation: &'service ValidationService,
        repository: &'repo dyn PersistentContextRepository,
        protector: &'service IdentityProtector,
    ) -> Self {
        Self {
            validation,
            repository,
            protector,
        }
    }
    pub fn validate(
        &self,
        request: HistoricalValidationRequest,
        sink: &mut dyn ValidationSink,
        audit_sink: &mut dyn HistoricalAuditSink,
        progress: &mut dyn ProgressObserver,
        cancellation: &CancellationToken,
    ) -> Result<HistoricalValidationOutcome<'repo>, HistoricalValidationError> {
        self.execute(
            RequestInput::Typed(request),
            sink,
            audit_sink,
            progress,
            cancellation,
        )
    }
    pub fn validate_text(
        &self,
        request: HistoricalTextValidationRequest,
        sink: &mut dyn ValidationSink,
        audit_sink: &mut dyn HistoricalAuditSink,
        progress: &mut dyn ProgressObserver,
        cancellation: &CancellationToken,
    ) -> Result<HistoricalValidationOutcome<'repo>, HistoricalValidationError> {
        self.execute(
            RequestInput::Text(request, true),
            sink,
            audit_sink,
            progress,
            cancellation,
        )
    }
    /// [`Self::validate_text`] for a run its caller offers for approval: a
    /// profile that resolves to the snapshot workflow is refused before any
    /// input is read, whatever an earlier
    /// [`ValidationService::text_runs_as_snapshot`] said.
    pub fn validate_text_for_review(
        &self,
        request: HistoricalTextValidationRequest,
        sink: &mut dyn ValidationSink,
        audit_sink: &mut dyn HistoricalAuditSink,
        progress: &mut dyn ProgressObserver,
        cancellation: &CancellationToken,
    ) -> Result<HistoricalValidationOutcome<'repo>, HistoricalValidationError> {
        self.execute(
            RequestInput::Text(request, false),
            sink,
            audit_sink,
            progress,
            cancellation,
        )
    }
    /// Read-only preflight of archive, key, namespace and period for a
    /// cross-run validation (U-NORM-04, desktop SIOC run). It runs the checks
    /// `validate` runs before reading any input, through the same binding
    /// functions: submission ID shape, normative resolution, audit namespace,
    /// the archive's protection audit against the key, the monthly or quarterly period.
    /// A profile without cross-run validation is `InvalidRequest`. No input,
    /// baseline page, session or write.
    pub fn preflight_cross_run(
        &self,
        schema_key: &SchemaKey,
        parameters: &BTreeMap<String, NamespaceValue>,
        submission_id: &str,
    ) -> Result<HistoricalCrossRunPreflight, HistoricalValidationError> {
        use HistoricalValidationError as E;
        check_submission_id(submission_id)?;
        let resolved = self
            .validation
            .schema_registry
            .resolve_historical_validation(schema_key)
            .map_err(E::Resolution)?;
        let profile = resolved.profile();
        let namespace =
            bind_audit_namespace(profile, parameters, submission_id).map_err(approval_error)?;
        let audit = self
            .repository
            .load_protection_audit()
            .map_err(E::Persistence)?;
        self.protector.verify_audit(&audit).map_err(E::Protection)?;
        let binding = super::session::bind_cross_run_period(profile, parameters, submission_id)
            .map_err(approval_error)?
            .ok_or(E::InvalidRequest)?;
        let small = |period: Option<(String, i64)>| {
            period
                .map(|(_, value)| u8::try_from(value))
                .transpose()
                .map_err(|_| E::InvalidRequest)
        };
        Ok(HistoricalCrossRunPreflight {
            base_generation: self
                .repository
                .current_generation(&namespace)
                .map_err(E::Persistence)?,
            year: u16::try_from(binding.year.1).map_err(|_| E::InvalidRequest)?,
            month: small(binding.month)?,
            quarter: small(binding.quarter)?,
        })
    }
    /// The callbacks of the caller can cancel, or commit on the same archive.
    /// No preview is returned for a run cancelled or a base moved meanwhile.
    fn check_settled(
        &self,
        prepared: &super::history_audit::PreparedHistoricalAudit<'_>,
        cancellation: &CancellationToken,
    ) -> Result<(), HistoricalValidationError> {
        checkpoint(cancellation)?;
        prepared.check_generation().map_err(|error| match error {
            HistoricalAuditError::Persistence(error) => {
                HistoricalValidationError::Persistence(error)
            }
            error => audit_error(error),
        })
    }
    fn execute(
        &self,
        input: RequestInput,
        sink: &mut dyn ValidationSink,
        audit_sink: &mut dyn HistoricalAuditSink,
        progress: &mut dyn ProgressObserver,
        cancellation: &CancellationToken,
    ) -> Result<HistoricalValidationOutcome<'repo>, HistoricalValidationError> {
        use HistoricalValidationError as E;
        let (mut request, textual) = match input {
            RequestInput::Typed(request) => (request, None),
            RequestInput::Text(request, snapshot) => (
                HistoricalValidationRequest {
                    validation: request.validation,
                    submission_id: request.submission_id,
                    parameters: BTreeMap::new(),
                },
                Some((request.parameters, snapshot)),
            ),
        };
        checkpoint(cancellation)?;
        if request.validation.mode != ValidationMode::Full
            || !matches!(request.validation.scope, ValidationScope::Flow(_))
        {
            return Err(E::InvalidRequest);
        }
        check_submission_id(&request.submission_id)?;
        let resolved = match self
            .validation
            .schema_registry
            .resolve_historical_validation(&request.validation.schema_key)
        {
            Ok(resolved) => resolved,
            // M-FLUSSI-05, D-21: a textual request (the CLI) of a profile this
            // audit-only path refuses but the snapshot workflow accepts (CAD)
            // runs the snapshot workflow the desktop Full runs, with no origin
            // and no omission consent: every trace is then required.
            Err(error) => {
                let (Some((text, true)), Ok(snapshot)) = (
                    &textual,
                    self.validation
                        .schema_registry
                        .resolve_historical_snapshot(&request.validation.schema_key),
                ) else {
                    return Err(E::Resolution(error));
                };
                request.parameters = typed_parameters(snapshot.resolved().schema(), text)?;
                return self.validate_snapshot(
                    HistoricalSnapshotValidationRequest {
                        validation: request,
                        proceed_consent: None,
                        origins: Vec::new(),
                    },
                    sink,
                    audit_sink,
                    progress,
                    cancellation,
                );
            }
        };
        let profile = resolved.profile();
        if let Some((text, _)) = textual {
            request.parameters = typed_parameters(resolved.resolved().schema(), &text)?;
        }
        let namespace = bind_audit_namespace(profile, &request.parameters, &request.submission_id)
            .map_err(approval_error)?;
        let audit = self
            .repository
            .load_protection_audit()
            .map_err(E::Persistence)?;
        self.protector.verify_audit(&audit).map_err(E::Protection)?;
        let cross_run = super::session::bind_cross_run_period(
            profile,
            &request.parameters,
            &request.submission_id,
        )
        .map_err(approval_error)?
        .map(|binding| {
            super::cross_run::CrossRunEvaluator::prepare(
                profile,
                binding,
                self.repository,
                self.protector,
                cancellation,
            )
        })
        .transpose()?;
        let mut collector = ProtectedCollector::new(&resolved, namespace.clone(), self.protector)?;
        collector.cross_run = cross_run;
        let parameters = request
            .parameters
            .iter()
            .map(|(id, value)| {
                (
                    id.clone(),
                    match value {
                        NamespaceValue::String(v) => v.clone(),
                        NamespaceValue::Integer(v) => v.to_string(),
                    },
                )
            })
            .collect();
        // Suppress only terminal callbacks. Errors and progress still stream.
        // Their success cannot imply that the later historical audit succeeded.
        let mut deferred = DeferredSink(sink);
        let mut deferred_progress = |event| {
            if event != ProgressEvent::RunCompleted {
                progress.on_event(event);
            }
        };
        let outcome = self
            .validation
            .validate_resolved_with_parameters(
                request.validation,
                parameters,
                FullServicePorts {
                    sink: &mut deferred,
                    progress: &mut deferred_progress,
                    cancellation,
                    started_at: self.validation.clock.now(),
                    resolved: resolved.resolved(),
                    record_observer: Some(&mut collector),
                },
            )
            .map_err(E::Validation)?;
        if outcome.status != RunStatus::Cancelled
            && collector
                .cross_run
                .as_ref()
                .is_some_and(|run| run.replay_changed(&outcome.summary))
        {
            return Err(E::Approval(SessionApprovalError::Rejected(
                SessionRejection::ApprovedSessionImmutable,
            )));
        }
        if outcome.status != RunStatus::CompletedValid
            || outcome.summary.completeness() != ValidationCompleteness::Complete
        {
            sink.on_summary(&outcome.summary).map_err(E::Report)?;
            progress.on_event(ProgressEvent::RunCompleted);
            return Ok(HistoricalValidationOutcome::ValidationOnly(Box::new(
                outcome,
            )));
        }
        checkpoint(cancellation)?;
        let summary = &outcome.summary;
        let full = summary.full_validation.as_ref().ok_or(E::InvalidRequest)?;
        let traces = profile
            .trace_ids()
            .iter()
            .map(
                |id| match summary.inputs.iter().find(|input| &input.trace_id == id) {
                    None => Ok(SubmissionTrace {
                        trace_id: id.clone(),
                        presence: TracePresence::Absent,
                        input_sha256: None,
                    }),
                    Some(input) => {
                        let InputAuditCompletion::Complete { sha256 } = &input.completion else {
                            return Err(E::InvalidRequest);
                        };
                        let trace = full
                            .traces
                            .iter()
                            .find(|trace| &trace.trace_id == id)
                            .ok_or(E::InvalidRequest)?;
                        Ok(SubmissionTrace {
                            trace_id: id.clone(),
                            presence: TracePresence::Present {
                                record_count: trace.records_processed,
                            },
                            input_sha256: Some(sha256.clone()),
                        })
                    }
                },
            )
            .collect::<Result<Vec<_>, E>>()?;
        let parts = SourceSubmissionParts {
            namespace,
            submission_id: request.submission_id,
            schema_key: profile.schema_key().clone(),
            schema_hash: profile.schema_hash().clone(),
            period: None,
            created_at: source_time(summary.started_at)
                .ok_or(E::Report(ReportError::InvalidTimestamp))?,
            validator_version: summary.validator_version.clone(),
            validation_mode: summary.validation_mode,
            validation_status: summary.run_status,
            reference_data_versions: summary
                .reference_data_versions
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
            traces,
            fingerprint: self
                .protector
                .draft_fingerprint(profile.schema_hash())
                .map_err(E::Protection)?,
            state: SessionState::Draft,
        };
        let validated = ApprovalDraft::new(profile, request.parameters, parts, None)
            .map_err(approval_error)?
            .validated_historical(&outcome, collector.identities, self.protector)
            .map_err(approval_error)?;
        let approval = validated
            .preview_with_cancellation(self.repository, cancellation)
            .map_err(approval_error)?;
        // The normative cross-run evidence and the candidate must share one base:
        // CAS alone would accept an archive that moved between the two.
        if let Some(cross_run) = &collector.cross_run
            && approval.state() == Some(SessionState::Validated)
            && cross_run.generation() != approval.expected_generation()
        {
            return Err(E::Persistence(PersistenceError::GenerationConflict {
                expected: cross_run.generation(),
                actual: approval.expected_generation(),
            }));
        }
        let service = HistoricalAuditService::new(profile, self.protector, self.repository);
        // An exact replay of a committed session is audited where it was
        // approved, not against itself or against what came later.
        let prepared = if approval.state() == Some(SessionState::ApprovedImmutable) {
            service.prepare_committed(approval.snapshot(), cancellation)
        } else {
            service.prepare(approval.snapshot(), cancellation)
        }
        .map_err(audit_error)?;
        // Idempotent replay can reference an already committed revision. A new
        // candidate must share the audit's exact base, never a newer generation.
        if approval.state() == Some(SessionState::Validated)
            && prepared.metadata().namespace_generation != approval.expected_generation()
        {
            return Err(E::Persistence(PersistenceError::GenerationConflict {
                expected: approval.expected_generation(),
                actual: prepared.metadata().namespace_generation,
            }));
        }
        let audit = prepared
            .write_diffs(cancellation, |diff| audit_sink.on_diff(diff))
            .map_err(audit_error)?;
        audit_sink.on_summary(&audit).map_err(E::Report)?;
        self.check_settled(&prepared, cancellation)?;
        sink.on_summary(&outcome.summary).map_err(E::Report)?;
        self.check_settled(&prepared, cancellation)?;
        progress.on_event(ProgressEvent::RunCompleted);
        Ok(HistoricalValidationOutcome::Preview(Box::new(
            HistoricalValidationPreview {
                outcome,
                audit,
                approval,
                history_commitment: None,
                origins: Vec::new(),
            },
        )))
    }
}
/// A cancelled component leaves the run cancelled, wherever it stopped: adapters
/// must not have to look inside the error to tell it from a failure.
fn audit_error(error: HistoricalAuditError) -> HistoricalValidationError {
    match error {
        HistoricalAuditError::Cancelled => HistoricalValidationError::Cancelled,
        error => HistoricalValidationError::Audit(error),
    }
}
fn approval_error(error: SessionApprovalError) -> HistoricalValidationError {
    match error {
        SessionApprovalError::Cancelled
        | SessionApprovalError::HistoricalContext(HistoricalAuditError::Cancelled) => {
            HistoricalValidationError::Cancelled
        }
        error => HistoricalValidationError::Approval(error),
    }
}
/// The form the stored source asks for, checked before any input is read.
pub(super) fn check_submission_id(id: &str) -> Result<(), HistoricalValidationError> {
    if id.trim() != id || crate::domain::persistence_label(id).is_err() {
        return Err(HistoricalValidationError::InvalidRequest);
    }
    Ok(())
}
fn checkpoint(cancellation: &CancellationToken) -> Result<(), HistoricalValidationError> {
    if cancellation.is_cancelled() {
        Err(HistoricalValidationError::Cancelled)
    } else {
        Ok(())
    }
}
/// An injected clock can represent instants beyond chrono's calendar. Convert
/// with checked floor-seconds arithmetic, preserving pre-epoch nanoseconds and
/// returning a typed report failure instead of DateTime::from's panic.
pub(super) fn source_time(time: std::time::SystemTime) -> Option<chrono::DateTime<chrono::Utc>> {
    let (seconds, nanos) = match time.duration_since(std::time::UNIX_EPOCH) {
        Ok(value) => (i128::from(value.as_secs()), value.subsec_nanos()),
        Err(error) => {
            let value = error.duration();
            if value.subsec_nanos() == 0 {
                (-i128::from(value.as_secs()), 0)
            } else {
                (
                    -i128::from(value.as_secs()) - 1,
                    1_000_000_000 - value.subsec_nanos(),
                )
            }
        }
    };
    chrono::DateTime::from_timestamp(i64::try_from(seconds).ok()?, nanos)
}
struct DeferredSink<'a>(&'a mut dyn ValidationSink);
impl ValidationSink for DeferredSink<'_> {
    fn on_error(&mut self, error: &ValidationError) -> Result<(), ReportError> {
        self.0.on_error(error)
    }
    fn on_summary(&mut self, _: &ValidationSummary) -> Result<(), ReportError> {
        Ok(())
    }
}

/// Retains protected tokens only. Raw bytes live solely in the engine's borrowed
/// row buffer, and neither a second input scan nor a second schema load occurs.
struct ProtectedCollector<'a> {
    definitions: BTreeMap<String, (IdentityProtectionScope, Sha256Digest)>,
    protector: &'a IdentityProtector,
    identities: Vec<StoredIdentity>,
    cross_run: Option<super::cross_run::CrossRunEvaluator<'a>>,
}
impl<'a> ProtectedCollector<'a> {
    fn new(
        resolved: &ResolvedHistoricalSchema,
        namespace: PersistenceNamespace,
        protector: &'a IdentityProtector,
    ) -> Result<Self, HistoricalValidationError> {
        let profile = resolved.profile();
        let schema_scope = match &profile
            .policy()
            .ok_or(HistoricalValidationError::InvalidRequest)?
            .version_compatibility
        {
            VersionCompatibility::SameSchemaVersion => PersistenceSchemaScope::SchemaVersion {
                version: profile.schema_key().version.clone(),
            },
            VersionCompatibility::DeclaredGroup { id, .. } => {
                PersistenceSchemaScope::CompatibilityGroup { id: id.to_string() }
            }
        };
        let definitions = resolved
            .record_projections()
            .iter()
            .map(|definition| {
                let scope = IdentityProtectionScope::new(
                    namespace.clone(),
                    profile.schema_key().flow_id.clone(),
                    schema_scope.clone(),
                    definition.trace_id().clone(),
                    "record_key".into(),
                )
                .map_err(HistoricalValidationError::Protection)?;
                Ok((
                    definition.trace_id().0.clone(),
                    (scope, definition.definition_hash().clone()),
                ))
            })
            .collect::<Result<_, HistoricalValidationError>>()?;
        Ok(Self {
            definitions,
            protector,
            identities: Vec::new(),
            cross_run: None,
        })
    }
}
impl FlowRecordObserver for ProtectedCollector<'_> {
    fn record_eligible(&self, trace: &TraceId, line: u64) -> bool {
        self.cross_run
            .as_ref()
            .is_none_or(|v| v.eligible(trace, line))
    }
    fn finish_pass_one(
        &mut self,
        coverage: &[TraceCoverageEvidence],
    ) -> Result<(), Box<dyn Error + Send + Sync>> {
        if let Some(value) = &mut self.cross_run {
            value.finish(coverage)?;
        }
        Ok(())
    }
    fn take_deferred(&mut self) -> Vec<ValidationError> {
        self.cross_run
            .as_mut()
            .map_or_else(Vec::new, |v| v.take_errors())
    }
    fn cross_run_summary(&self) -> Option<CrossRunValidationSummary> {
        self.cross_run.as_ref().map(|v| v.summary())
    }
    fn on_record(
        &mut self,
        trace: &CompiledRecordSchema,
        record: &RawRecord<'_>,
        key: &JoinKey,
        _operands: &[crate::engine::record_validator::OperandValidity],
    ) -> Result<(), Box<dyn Error + Send + Sync>> {
        if let Some((scope, definition)) = self.definitions.get(&trace.id().0) {
            let row = self
                .protector
                .protect_record_bytes(scope, key, definition, record.bytes)?;
            if let Some(value) = &mut self.cross_run {
                value.observe(&row, record.line_number)?;
            }
            self.identities.push(row);
        }
        Ok(())
    }
}

/// The textual `--parameter` values bound and typed against the schema's
/// declared run parameters, as every historical namespace expects them.
fn typed_parameters(
    schema: &CompiledFlowSchema,
    text: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, NamespaceValue>, HistoricalValidationError> {
    use HistoricalValidationError as E;
    super::full::bind_parameters(schema, text)
        .map_err(E::Validation)?
        .into_iter()
        .map(|(id, value)| {
            let value = match value {
                JoinParameterValue::Text(value) => NamespaceValue::String(value),
                JoinParameterValue::Integer(value) => NamespaceValue::Integer(
                    value.to_string().parse().map_err(|_| E::InvalidRequest)?,
                ),
            };
            Ok((id, value))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::source_time;
    use std::time::{Duration, UNIX_EPOCH};
    #[test]
    fn source_clock_handles_pre_epoch_fraction_and_rejects_out_of_calendar_range() {
        // 700ns is representable on both Unix and Windows' 100ns clock grid.
        let value = source_time(UNIX_EPOCH - Duration::new(1, 700)).unwrap();
        assert_eq!(
            (value.timestamp(), value.timestamp_subsec_nanos()),
            (-2, 999_999_300)
        );
        // checked_add is platform-specific; when the host can represent this
        // instant it must fail cleanly at the narrower chrono boundary.
        if let Some(time) = UNIX_EPOCH.checked_add(Duration::from_secs(10_000_000_000_000)) {
            assert!(source_time(time).is_none());
        }
    }
}
