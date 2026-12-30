//! One owned native worker; its JoinHandle is the reliable terminal slot.
use crate::{
    budget::Gate,
    configuration::{PreparedIntent, fields, handle},
    ipc::{self, ErrorCode},
    progress::Progress,
};
use lintra::*;
use serde_json::{Map, Value, json};
use std::{
    fs::File,
    io::BufWriter,
    sync::{
        Arc, Mutex,
        mpsc::{self, RecvTimeoutError},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RunRef {
    instance: String,
    number: u64,
}
impl RunRef {
    pub(crate) fn decode(value: &Value) -> Result<Self, ErrorCode> {
        let dto = value.as_object().ok_or(ErrorCode::InvalidMessage)?;
        ipc::version(dto)?;
        fields(dto, &["instance_id", "run_id"])?;
        let instance = dto["instance_id"]
            .as_str()
            .filter(|s| {
                s.len() == 32
                    && s.bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            })
            .ok_or(ErrorCode::InvalidMessage)?;
        let number = dto["run_id"]
            .as_str()
            .filter(|s| {
                !s.is_empty() && !s.starts_with('0') && s.bytes().all(|b| b.is_ascii_digit())
            })
            .ok_or(ErrorCode::InvalidMessage)?
            .parse()
            .map_err(|_| ErrorCode::InvalidMessage)?;
        Ok(Self {
            instance: instance.into(),
            number,
        })
    }
    pub(crate) fn dto(&self) -> Value {
        json!({"schemaVersion":1,"instance_id":self.instance,"run_id":self.number.to_string()})
    }
}

pub(crate) enum JobRequest {
    Start {
        plan: String,
        mode: ValidationMode,
    },
    State {
        run: Option<RunRef>,
    },
    Acknowledge {
        run: RunRef,
    },
    Cancel {
        run: RunRef,
    },
    Progress {
        run: RunRef,
    },
    // D09 additive operations (T-MIG-P5-05).
    BudgetState,
    Budget {
        run: RunRef,
    },
    Decide {
        run: RunRef,
        handle: String,
        proceed: bool,
    },
}
impl JobRequest {
    pub(crate) fn decode(operation: &str, dto: &Map<String, Value>) -> Result<Self, ErrorCode> {
        ipc::version(dto)?;
        match operation {
            "validation_start" => {
                fields(dto, &["plan_ref", "mode"])?;
                let mode = match dto["mode"].as_str() {
                    Some("local_only") => ValidationMode::LocalOnly,
                    Some("full") => ValidationMode::Full,
                    _ => return Err(ErrorCode::InvalidMessage),
                };
                Ok(Self::Start {
                    plan: handle(dto, "plan_ref")?,
                    mode,
                })
            }
            "validation_state" => {
                fields(dto, &["run"])?;
                Ok(Self::State {
                    run: if dto["run"].is_null() {
                        None
                    } else {
                        Some(RunRef::decode(&dto["run"])?)
                    },
                })
            }
            "validation_cancel" | "validation_progress" => {
                fields(dto, &["run"])?;
                let run = RunRef::decode(&dto["run"])?;
                Ok(if operation == "validation_cancel" {
                    Self::Cancel { run }
                } else {
                    Self::Progress { run }
                })
            }
            "validation_acknowledge" => {
                fields(dto, &["run"])?;
                Ok(Self::Acknowledge {
                    run: RunRef::decode(&dto["run"])?,
                })
            }
            "resource_budget_state" => {
                fields(dto, &[])?;
                Ok(Self::BudgetState)
            }
            "validation_budget" => {
                fields(dto, &["run"])?;
                Ok(Self::Budget {
                    run: RunRef::decode(&dto["run"])?,
                })
            }
            "validation_budget_decide" => {
                fields(dto, &["run", "confirmation_ref", "decision"])?;
                let proceed = match dto["decision"].as_str() {
                    Some("proceed") => true,
                    Some("cancel") => false,
                    _ => return Err(ErrorCode::InvalidMessage),
                };
                Ok(Self::Decide {
                    run: RunRef::decode(&dto["run"])?,
                    handle: handle(dto, "confirmation_ref")?,
                    proceed,
                })
            }
            _ => Err(ErrorCode::UnknownOperation),
        }
    }
}

struct WorkerState {
    stage: &'static str,
    sealed: bool,
    progress: Progress,
    gate: Gate,
}

/// Soft-budget input of a run (D09): the configured budget and the bundle
/// whose reference source the preflight counts, the same the run reads.
pub(crate) struct Preflight {
    pub(crate) budget: ResourceBudget,
    pub(crate) source: Arc<CatalogSource>,
    /// A historical snapshot run (U-CAD-05): the schema is resolved through
    /// the historical path, which the ordinary one rejects.
    pub(crate) historical: bool,
}

/// Schema registry built from the captured raw schema only, as the run uses.
pub(crate) fn registry(intent: &PreparedIntent) -> Result<Arc<SchemaRegistry>, ErrorCode> {
    let mut repository = InMemorySchemaRepository::new();
    repository
        .insert((*intent.raw).clone())
        .map_err(|_| ErrorCode::TechnicalFailure)?;
    Ok(Arc::new(SchemaRegistry::new(
        Arc::new(repository),
        SchemaCompiler,
        RawResolvedEncoding::Utf8,
    )))
}

/// D09 gate on the worker thread, before any output is opened. Returns the
/// accepted preflight, `None` when the run must not start (cancel, Annulla),
/// or a technical failure for hard errors (I/O, non-regular file, overflow,
/// reference boundary), which no decision can bypass.
fn soft_budget_gate(
    state: &Mutex<WorkerState>,
    preflight: &Preflight,
    intent: &PreparedIntent,
    token: &CancellationToken,
    decisions: &mpsc::Receiver<bool>,
) -> Result<Option<AcceptedResourcePreflight>, ErrorCode> {
    let set = |gate: Gate| {
        state
            .lock()
            .map(|mut state| state.gate = gate)
            .map_err(|_| ErrorCode::TechnicalFailure)
    };
    set(Gate::Checking)?;
    let service = ValidationService::new(registry(intent)?);
    let prepared = match preflight.source.resource_references().map(|source| {
        let request = intent.request.clone();
        if preflight.historical {
            service.historical_resource_preflight(request, source, &preflight.budget, token)
        } else {
            service.resource_preflight(request, source, &preflight.budget, token)
        }
    }) {
        Some(Ok(prepared)) => prepared,
        Some(Err(ResourcePreflightError::Cancelled)) => {
            set(Gate::NotCompleted)?;
            return Ok(None);
        }
        _ => {
            set(Gate::NotCompleted)?;
            return Err(ErrorCode::TechnicalFailure);
        }
    };
    let audit = prepared.audit();
    let mut proceed = false;
    if audit.requires_confirmation() {
        set(Gate::ConfirmationRequired(audit))?;
        // Wait for the operator, still honouring cancel and app close.
        loop {
            if token.is_cancelled() {
                set(Gate::Declined(audit))?;
                return Ok(None);
            }
            match decisions.recv_timeout(Duration::from_millis(50)) {
                Ok(choice) => {
                    proceed = choice;
                    break;
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    set(Gate::Declined(audit))?;
                    return Ok(None);
                }
            }
        }
        if !proceed {
            set(Gate::Declined(audit))?;
            return Ok(None);
        }
    }
    let accepted = prepared
        .accept(proceed)
        .map_err(|_| ErrorCode::TechnicalFailure)?;
    let audit = accepted.audit();
    // Trace of the decision with the CLI's aggregate counters only (no path,
    // digest, measurement-source text or record) on the process stderr.
    if let Ok(line) = serde_json::to_string(&audit) {
        eprintln!("lintra-desktop, limiti di risorse: {line}");
    }
    set(if audit.proceeded_over_budget {
        Gate::Proceeded(audit)
    } else {
        Gate::WithinBudget(audit)
    })?;
    Ok(Some(accepted))
}
/// A published private report. Field order is drop order: the shared reader
/// must close before the TempDir is deleted (required on Windows).
pub(crate) struct Report {
    // Unfiltered library index/cache built once at publication (P4-07). The
    // Mutex only grants interior mutability for the row cache through Arc:
    // every access happens on the single serialized IPC gate (P4-08 paging).
    index: Mutex<JsonlReportIndex>,
    // Ownership keeps the private canonical JSONL alive, never a wire path.
    directory: tempfile::TempDir,
    // Captured summary: scope, totals and histogram that filtered rescans
    // must verify again before a new query can be published.
    summary: ValidationSummary,
    // Every input of the run, identified right after the validation, so an
    // export protects them even if their paths later become unreachable
    // (P4-10, Codex P410-01).
    inputs: Vec<ProtectedInput>,
    // Compiled schema and reference evidence used by this very run (P4-09):
    // details, guides and domains never consult the current form or catalog.
    captured: Captured,
    // Captured raw schema, paths, parameters and provenance belong to this report.
    _intent: Arc<PreparedIntent>,
}
/// Read-only snapshot taken by the worker that produced a report.
///
/// `schema` is the `CompiledFlowSchema` resolved by the same registry that ran
/// the validation (its hash is checked against the summary before publication).
/// `references` is the exact `PreparedReferenceEvidence` handed to the
/// service, retained only when it matches the summary audit; `None` means the
/// run had no reference dependency or its evidence could not be confirmed, and
/// the detail reports `not_captured` rather than an empty domain.
#[derive(Clone)]
pub(crate) struct Captured {
    pub(crate) schema: Arc<CompiledFlowSchema>,
    pub(crate) references: Option<Arc<PreparedReferenceEvidence>>,
}
/// Input paths of a validation scope, in scope order.
pub(crate) fn scope_paths(scope: &ValidationScope) -> Vec<std::path::PathBuf> {
    let path = |input: &TraceValidationInput| match &input.source {
        InputSource::Path(path) => path.clone(),
    };
    match scope {
        ValidationScope::Trace(input) => vec![path(input)],
        ValidationScope::Flow(flow) => flow.traces.iter().map(path).collect(),
    }
}

impl Report {
    const FILE: &'static str = "errors.jsonl";

    /// Verify and index the committed spool. Any malformed, out-of-scope or
    /// miscounted row is a technical failure; no partial report is exposed.
    pub(crate) fn publish(
        directory: tempfile::TempDir,
        summary: ValidationSummary,
        intent: Arc<PreparedIntent>,
        captured: Captured,
    ) -> Result<Self, ErrorCode> {
        let file = File::open(directory.path().join(Self::FILE))
            .map_err(|_| ErrorCode::TechnicalFailure)?;
        let index = JsonlReportIndex::scan(file, &summary, &ReportFilter::default(), || false)
            .map_err(|_| ErrorCode::TechnicalFailure)?;
        let inputs = scope_paths(&intent.request.scope)
            .iter()
            .map(|path| ProtectedInput::capture(path))
            .collect();
        Ok(Self {
            index: Mutex::new(index),
            directory,
            summary,
            inputs,
            captured,
            _intent: intent,
        })
    }
    /// Private committed canonical spool (never a wire path).
    pub(crate) fn spool(&self) -> std::path::PathBuf {
        self.directory.path().join(Self::FILE)
    }
    /// Private report directory: protected export destination and the XLSX
    /// writer's temporary directory.
    pub(crate) fn private_root(&self) -> &std::path::Path {
        self.directory.path()
    }
    /// Every input of the run in scope order (one trace or a Full bundle),
    /// as captured at publication.
    pub(crate) fn inputs(&self) -> &[ProtectedInput] {
        &self.inputs
    }
    /// Bundle provenance captured with the run (embedded/external, version, manifest).
    pub(crate) fn audit(&self) -> &BundleAudit {
        &self._intent.audit
    }
    /// Compiled schema of the run, used for field coverage, guides and domains.
    pub(crate) fn schema(&self) -> &CompiledFlowSchema {
        &self.captured.schema
    }
    /// Reference evidence of the run, or `None` when not captured.
    pub(crate) fn references(&self) -> Option<&Arc<PreparedReferenceEvidence>> {
        self.captured.references.as_ref()
    }
    /// Open an independent reader on the owned spool for a filtered rescan.
    /// The path is Rust-private and never derived from renderer input.
    pub(crate) fn open(&self) -> std::io::Result<File> {
        File::open(self.directory.path().join(Self::FILE))
    }
    pub(crate) fn summary(&self) -> &ValidationSummary {
        &self.summary
    }
    /// Captured scope traces in canonical order; position `i` is `trace_{i}`,
    /// the same opaque handle scheme already used by native progress.
    pub(crate) fn traces(&self) -> &[TraceId] {
        match &self.summary.scope_summary {
            ScopeSummary::Trace { trace_id } => std::slice::from_ref(trace_id),
            ScopeSummary::Flow { trace_ids } => trace_ids,
        }
    }
    /// Run `read` against the shared unfiltered index. A poisoned lock means a
    /// previous reader panicked mid-read: report a technical failure.
    pub(crate) fn with_index<T>(
        &self,
        read: impl FnOnce(&mut JsonlReportIndex) -> Result<T, ErrorCode>,
    ) -> Result<T, ErrorCode> {
        read(&mut *self.index.lock().map_err(|_| ErrorCode::TechnicalFailure)?)
    }
}
pub(crate) enum Completion {
    Validation {
        outcome: Box<ValidationRunOutcome>,
        report: Option<Arc<Report>>,
    },
    NotStarted,
    /// The historical service was entered and stopped on the cancel: the core
    /// returns no summary, so there is no outcome and no report to show.
    Cancelled,
}
pub(crate) type WorkerResult = Result<Completion, ErrorCode>;
/// Evidence the capturing preparer recorded during one run.
pub(crate) type CapturedEvidence = Arc<Mutex<Option<Arc<PreparedReferenceEvidence>>>>;
/// Body of one worker after the D09 gate: the ordinary run or the
/// historical one (U-CAD-05). It reports progress to the observer and honours
/// the token; the spool root is `Some` only in tests.
pub(crate) type Work = Box<
    dyn FnOnce(
            &mut dyn ProgressObserver,
            &CancellationToken,
            Option<&std::path::Path>,
            Option<&AcceptedResourcePreflight>,
        ) -> WorkerResult
        + Send,
>;

/// Wraps `inner` so the run records the exact evidence it prepared.
pub(crate) fn capturing(
    inner: Arc<dyn ReferenceDataPreparer>,
) -> (Arc<dyn ReferenceDataPreparer>, CapturedEvidence) {
    let captured = CapturedEvidence::default();
    (
        Arc::new(CapturingReferences {
            inner,
            captured: captured.clone(),
        }),
        captured,
    )
}

/// Records the exact evidence the service prepared, as the Slint worker does.
/// The clone shares the lookup `Arc`s: a dataset changed on disk after the
/// run is never reread, so the detail shows what the validation consulted.
struct CapturingReferences {
    inner: Arc<dyn ReferenceDataPreparer>,
    captured: Arc<Mutex<Option<Arc<PreparedReferenceEvidence>>>>,
}
impl ReferenceDataPreparer for CapturingReferences {
    fn prepare(
        &self,
        dependencies: &[ReferenceDependency],
        policy: DatasetPreparationPolicy,
    ) -> Result<PreparedReferenceEvidence, ReferencePreparationError> {
        let prepared = self.inner.prepare(dependencies, policy)?;
        *self
            .captured
            .lock()
            .map_err(|_| ReferencePreparationError::InconsistentEvidence)? =
            Some(Arc::new(prepared.clone()));
        Ok(prepared)
    }
}

/// Keep captured evidence only when it is exactly the evidence the summary
/// audit declares (same datasets, digests, availability and declared keys).
/// Anything else is dropped, so a domain can never come from other bytes.
fn confirmed_references(
    captured: Option<Arc<PreparedReferenceEvidence>>,
    summary: &ValidationSummary,
) -> Option<Arc<PreparedReferenceEvidence>> {
    captured.filter(|captured| {
        summary.reference_validation.as_ref().is_some_and(|audit| {
            audit.datasets.len() == captured.datasets().len()
                && audit.datasets.iter().all(|item| {
                    captured.evidence(&item.requested).is_some_and(|e| {
                        e.expected_sha256() == &item.expected_sha256
                            && e.actual_sha256() == item.actual_sha256.as_ref()
                            && e.availability() == item.availability
                            && e.declared_key() == item.declared.as_ref()
                    })
                })
        })
    })
}

/// Run in the system temporary directory. The production worker calls
/// `execute_in` with its configured root; this form serves unit tests that
/// drive the validation without the job manager.
#[cfg(test)]
fn execute(
    intent: Arc<PreparedIntent>,
    references: Arc<dyn ReferenceDataPreparer>,
    observer: &mut dyn ProgressObserver,
    token: &CancellationToken,
) -> WorkerResult {
    execute_in(intent, references, observer, token, None, None)
}

/// Private directory of one run's canonical JSONL (it holds diagnostic values).
///
/// tempfile 3.27 creates directories with the process umask (0755 under the
/// usual 022), and the system /tmp is shared by every local account, so on
/// Unix the mode is set to owner-only at creation (T-MIG-P7-03, ADR-MIG-003:
/// private temporaries). The files inside keep their own mode: the directory
/// alone denies other accounts any traversal. On Windows the directory
/// inherits the protected user/System DACL of the per-account `spool` the
/// core provisioned (U-OPS-03); with `None` (tests only) that of %TEMP%.
pub(crate) fn run_spool(root: Option<&std::path::Path>) -> std::io::Result<tempfile::TempDir> {
    let mut builder = tempfile::Builder::new();
    builder.prefix("lintra-desktop-run-");
    #[cfg(unix)]
    builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700));
    match root {
        Some(root) => builder.tempdir_in(root),
        None => builder.tempdir(),
    }
}

/// Where the spools of a run or a diff may go: the per-account `spool`
/// (U-OPS-03). Without it a `production` build refuses (`IPC_INVALID_STATE`)
/// rather than fall back to the system temporary directory, which every
/// local account shares; unit tests that set no root use that directory.
pub(crate) fn spool_parent(
    root: Option<&std::path::Path>,
    production: bool,
) -> Result<Option<&std::path::Path>, ErrorCode> {
    match root {
        None if production => Err(ErrorCode::InvalidState),
        root => Ok(root),
    }
}

/// `spool_root` is the per-account `spool` in production (U-OPS-03); tests
/// pass a private directory so cleanup of every run spool is observable, or
/// `None` for the system temporary directory.
fn execute_in(
    intent: Arc<PreparedIntent>,
    references: Arc<dyn ReferenceDataPreparer>,
    observer: &mut dyn ProgressObserver,
    token: &CancellationToken,
    spool_root: Option<&std::path::Path>,
    accepted: Option<&AcceptedResourcePreflight>,
) -> WorkerResult {
    let registry = registry(&intent)?;
    // M-FLUSSI-02 (D-07): LocalOnly resolves as the core's LocalOnly run
    // does, so a historical profile (CAD, SIOC) compiles through its
    // historical producer path; Full stays ordinary (a historical Full runs
    // on the historical worker, never here).
    let key = &intent.request.schema_key;
    let expected = match intent.request.mode {
        ValidationMode::LocalOnly => registry.resolve_local_only(key),
        ValidationMode::Full => registry.resolve_with_hash(key),
    }
    .map_err(|_| ErrorCode::TechnicalFailure)?;
    let (references, captured_references) = capturing(references);
    let service = ValidationService::new(registry).with_reference_data(
        references,
        DatasetPreparationPolicy::ContinueWithAvailableEvidence,
    );
    // D09: the accepted preflight must still describe these exact files and
    // request right before the validator opens them (no reuse on replaced
    // files). The validator still reads to EOF and audits on its own.
    if let Some(accepted) = accepted {
        match accepted.verify_unchanged(&service, &intent.request, token) {
            Ok(()) => {}
            Err(ResourcePreflightError::Cancelled) => return Ok(Completion::NotStarted),
            Err(_) => return Err(ErrorCode::TechnicalFailure),
        }
    }
    let (request, parameters) = (intent.request.clone(), intent.parameters.clone());
    let (outcome, report) = run_to_report(
        intent,
        expected.schema().clone(),
        expected.schema_hash(),
        &captured_references,
        spool_root,
        |sink| {
            service
                .validate_with_typed_parameters(request, parameters, sink, observer, token)
                .map_err(|_| ErrorCode::TechnicalFailure)
        },
        |outcome| outcome,
    )?;
    Ok(Completion::Validation {
        outcome: Box::new(outcome),
        report,
    })
}

/// Private spool, canonical JSONL sink and report publication of one run,
/// shared by the ordinary worker and the historical one (U-CAD-05). `run`
/// writes the diagnostics into the sink and returns its value; `outcome`
/// reads the validation outcome inside it. The summary must name the schema
/// the worker resolved (key and hash), or nothing is published. On any error
/// the partial spool is deleted; an unpublished report leaves no directory.
pub(crate) fn run_to_report<T>(
    intent: Arc<PreparedIntent>,
    schema: Arc<CompiledFlowSchema>,
    schema_hash: &Sha256Digest,
    captured_references: &CapturedEvidence,
    spool_root: Option<&std::path::Path>,
    run: impl FnOnce(&mut dyn ValidationSink) -> Result<T, ErrorCode>,
    outcome: impl Fn(&T) -> &ValidationRunOutcome,
) -> Result<(T, Option<Arc<Report>>), ErrorCode> {
    let directory = run_spool(spool_root).map_err(|_| ErrorCode::TechnicalFailure)?;
    let mut pending = AtomicReportFile::create_replacing(
        &directory.path().join("errors.jsonl"),
        PartialOutputPolicy::Delete,
    )
    .map_err(|_| ErrorCode::TechnicalFailure)?;
    let result = (|| {
        let mut sink = JsonlSink::new(BufWriter::new(pending.writer()));
        let value = run(&mut sink)?;
        drop(sink.finish().map_err(|_| ErrorCode::TechnicalFailure)?);
        let summary = &outcome(&value).summary;
        if summary.schema_hash != schema_hash.to_string()
            || summary.schema_key != intent.request.schema_key
        {
            return Err(ErrorCode::TechnicalFailure);
        }
        Ok(value)
    })();
    let value = match result {
        Ok(value) => value,
        Err(code) => {
            pending.abort().map_err(|_| ErrorCode::TechnicalFailure)?;
            directory.close().map_err(|_| ErrorCode::TechnicalFailure)?;
            return Err(code);
        }
    };
    let done = outcome(&value);
    let published = pending
        .complete(ReportCompletion {
            run_status: done.status,
            truncated: done.summary.truncated,
        })
        .map_err(|_| ErrorCode::TechnicalFailure)?;
    let report = match published {
        AtomicOutputOutcome::Published => {
            // The final service checkpoint fixes the outcome: late cancellation
            // must not discard a published report during index preparation.
            let references = captured_references
                .lock()
                .map_err(|_| ErrorCode::TechnicalFailure)?
                .take();
            let captured = Captured {
                schema,
                references: confirmed_references(references, &done.summary),
            };
            Some(Arc::new(Report::publish(
                directory,
                done.summary.clone(),
                intent,
                captured,
            )?))
        }
        AtomicOutputOutcome::Unpublished { .. } => {
            directory.close().map_err(|_| ErrorCode::TechnicalFailure)?;
            None
        }
    };
    Ok((value, report))
}

struct Job {
    run: RunRef,
    request_id: String,
    plan: String,
    mode: ValidationMode,
    // D09: budget captured at start (thresholds shown with the warning), the
    // one-time confirmation handle and the channel of the single decision.
    budget: Option<ResourceBudget>,
    confirmation: String,
    decision: Option<mpsc::Sender<bool>>,
    shared: Arc<Mutex<WorkerState>>,
    token: CancellationToken,
    thread: Option<JoinHandle<WorkerResult>>,
    result: Option<WorkerResult>,
    acknowledged: bool,
    // Files this run reads, captured when it starts: paths for the key
    // exclusion of U-CAD-03, identities for the export destinations
    // (U-CAD-07 R1-01).
    inputs: Vec<ProtectedInput>,
}
impl Job {
    /// Identities of the files this run read: captured at its start and, once
    /// published, by its report right after the validation.
    fn read(&self) -> impl Iterator<Item = &ProtectedInput> {
        let report = match &self.result {
            Some(Ok(Completion::Validation {
                report: Some(report),
                ..
            })) => report.inputs(),
            _ => &[],
        };
        self.inputs.iter().chain(report)
    }
    fn poll(&mut self) {
        if self.thread.as_ref().is_some_and(JoinHandle::is_finished) {
            // is_finished avoids waiting on input/report I/O in the live UI loop.
            self.result = Some(
                self.thread
                    .take()
                    .expect("finished owned thread")
                    .join()
                    .unwrap_or(Err(ErrorCode::TechnicalFailure)),
            );
        }
    }
    fn outcome(&self) -> Value {
        match self.result.as_ref() {
            None => Value::Null,
            Some(Err(_)) => {
                json!({"schemaVersion":1,"kind":"technical_failure","error":{"schemaVersion":1,"category":"technical","code":"IPC_TECHNICAL_FAILURE"}})
            }
            Some(Ok(Completion::NotStarted)) => {
                json!({"schemaVersion":1,"kind":"not_started","reason":"cancelled"})
            }
            // LIFECYCLE.md: `not_started` is only a cancel before the service;
            // a cancelled validation is always partial and without a report.
            Some(Ok(Completion::Cancelled)) => {
                json!({"schemaVersion":1,"kind":"validation","status":"cancelled","completeness":"partial","truncated":false,"report_available":false})
            }
            Some(Ok(Completion::Validation { outcome, report })) => {
                json!({"schemaVersion":1,"kind":"validation","status":outcome.status,"completeness":outcome.summary.completeness(),"truncated":outcome.summary.truncated,"report_available":report.is_some()})
            }
        }
    }
    fn snapshot(&self) -> Result<Value, ErrorCode> {
        // A broken progress lock must never hide an already joined terminal.
        let stage = if self.result.is_some() {
            "terminal"
        } else {
            self.shared
                .lock()
                .map_err(|_| ErrorCode::TechnicalFailure)?
                .stage
        };
        Ok(
            json!({"schemaVersion":1,"run":self.run.dto(),"plan_ref":self.plan,"mode":self.mode,
            "state":stage,"cancel_requested":self.token.is_cancelled(),"outcome":self.outcome()}),
        )
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        self.token.cancel();
        if let Some(thread) = self.thread.take() {
            // Only replacement after terminal or shutdown reaches this blocking join.
            let _ = thread.join();
        }
    }
}

#[derive(Default)]
pub(crate) struct Jobs {
    number: u64,
    current: Option<Job>,
    // Queries and their worker are dropped (cancelled and joined) before the
    // report they borrow through Arc.
    results: crate::results::Results,
    // The export job is cancelled and joined before the report it holds.
    exports: crate::exports::Exports,
    last_report: Option<(RunRef, Arc<Report>)>,
    // Identities of the inputs read by every run replaced so far, kept for
    // the instance's life: a later rename or a new file at the old path
    // never turns one into an export destination (U-CAD-07 R1-01).
    read: Vec<ProtectedInput>,
    // Test-only observation point for the integration tests of the Full
    // lifecycle (T-MIG-P4-12): a probe called by the worker after each
    // progress event is recorded.
    #[cfg(test)]
    probe: Option<Probe>,
    /// Holds the worker before its first check (tests only).
    #[cfg(test)]
    entry: Option<Arc<std::sync::Barrier>>,
    // `spool` of the per-account data root (U-OPS-03). Without it no run
    // starts in production; unit tests without one use the system temporary
    // directory.
    spool_root: Option<std::path::PathBuf>,
}
/// Test probe: runs on the worker thread after the event updated the shared
/// state and released its lock, so it may block to hold the worker at a point.
#[cfg(test)]
pub(crate) type Probe = Arc<dyn Fn(&ProgressEvent) + Send + Sync>;
impl Jobs {
    pub(crate) fn cancel_on_close(&self) {
        if let Some(job) = &self.current {
            job.token.cancel();
        }
        self.results.cancel_on_close();
        self.exports.cancel_on_close();
    }
    /// Join a finished worker without blocking and retain its published report.
    /// A different published run invalidates every query of the previous one.
    fn refresh(&mut self) {
        let Some(job) = &mut self.current else {
            return;
        };
        job.poll();
        if let Some(Ok(Completion::Validation {
            report: Some(report),
            ..
        })) = &job.result
            && self
                .last_report
                .as_ref()
                .is_none_or(|(run, _)| run != &job.run)
        {
            self.results.reset();
            self.exports.replaced();
            self.last_report = Some((job.run.clone(), report.clone()));
        }
    }
    /// Filtered queries and pages over the last published report (P4-08).
    pub(crate) fn results(
        &mut self,
        request: crate::results::ResultsRequest,
        id: &str,
    ) -> Result<Vec<u8>, ErrorCode> {
        self.refresh();
        self.results
            .dispatch(request, self.last_report.as_ref(), id)
    }
    /// Terminal outcome of `run` as `validation_state` reports it, once its
    /// worker is joined; `None` while it runs. Callers observe before every
    /// job request, so the job cannot be replaced unseen; should it be, its
    /// outcome is unknown here and is reported as a technical failure, never
    /// as valid.
    pub(crate) fn terminal(&mut self, run: &RunRef) -> Option<Value> {
        self.refresh();
        match &self.current {
            Some(job) if &job.run == run => job.result.is_some().then(|| job.outcome()),
            _ => Some(
                json!({"schemaVersion":1,"kind":"technical_failure","error":{"schemaVersion":1,"category":"technical","code":"IPC_TECHNICAL_FAILURE"}}),
            ),
        }
    }
    /// Last published report, after joining a finished worker (tests only).
    #[cfg(test)]
    pub(crate) fn published(&mut self) -> Option<(RunRef, Arc<Report>)> {
        self.refresh();
        self.last_report.clone()
    }
    /// Private root of the run spools: the per-account `spool` (U-OPS-03),
    /// or in tests a directory whose spools they count (T-MIG-P7-05).
    pub(crate) fn set_spool_root(&mut self, root: std::path::PathBuf) {
        self.spool_root = Some(root);
    }
    /// Called by the worker after each progress event (tests only).
    #[cfg(test)]
    pub(crate) fn set_probe(&mut self, probe: Probe) {
        self.probe = Some(probe);
    }
    /// Provenance and native export of the published report (P4-10).
    /// Whether an export worker may still write; see `Exports::writing`.
    pub(crate) fn export_writing(&mut self) -> bool {
        self.exports.writing()
    }
    /// Tests only: the export state, to hold its next worker.
    #[cfg(test)]
    pub(crate) fn exports_mut(&mut self) -> &mut crate::exports::Exports {
        &mut self.exports
    }
    pub(crate) fn export(
        &mut self,
        request: crate::exports::ExportRequest,
        dialogs: &dyn crate::exports::ExportDialogs,
        id: &str,
        secrets: &[lintra::ProtectedInput],
    ) -> Result<Vec<u8>, ErrorCode> {
        self.refresh();
        self.exports
            .dispatch(request, self.last_report.as_ref(), dialogs, id, secrets)
    }
    /// Selected detail, texts, context and domains of the current query (P4-09).
    /// `refresh` first, so a newly published report has already dropped them.
    pub(crate) fn detail(
        &mut self,
        request: crate::results::DetailRequest,
        id: &str,
    ) -> Result<Vec<u8>, ErrorCode> {
        self.refresh();
        self.results.detail(request, id)
    }
    /// Start without a soft budget (unit tests of the lifecycle).
    #[cfg(test)]
    pub(crate) fn start(
        &mut self,
        instance: &str,
        request_id: &str,
        plan: String,
        intent: Arc<PreparedIntent>,
        references: Arc<dyn ReferenceDataPreparer>,
    ) -> Result<Vec<u8>, ErrorCode> {
        self.start_budgeted(instance, request_id, plan, intent, references, None)
    }
    /// Start a run; with `preflight` the worker runs the D09 gate first.
    pub(crate) fn start_budgeted(
        &mut self,
        instance: &str,
        request_id: &str,
        plan: String,
        intent: Arc<PreparedIntent>,
        references: Arc<dyn ReferenceDataPreparer>,
        preflight: Option<Preflight>,
    ) -> Result<Vec<u8>, ErrorCode> {
        let captured = intent.clone();
        let work: Work = Box::new(move |observer, token, spool_root, accepted| {
            execute_in(captured, references, observer, token, spool_root, accepted)
        });
        self.spawn(instance, request_id, plan, intent, preflight, work, |run| {
            ipc::response(request_id, run.dto())
        })
    }
    /// Run `work` on the single validation worker of the instance, with the
    /// lifecycle every run shares: one active run, acknowledgement before the
    /// next, D09 gate, progress, cancellation, terminal join and report
    /// retention, for the ordinary and the historical run (U-CAD-05). `respond`
    /// builds the reply before the worker starts, so a reply that cannot be
    /// built starts nothing.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn spawn(
        &mut self,
        instance: &str,
        request_id: &str,
        plan: String,
        intent: Arc<PreparedIntent>,
        preflight: Option<Preflight>,
        work: Work,
        respond: impl FnOnce(&RunRef) -> Result<Vec<u8>, ErrorCode>,
    ) -> Result<Vec<u8>, ErrorCode> {
        spool_parent(self.spool_root.as_deref(), cfg!(not(test)))?;
        if let Some(job) = &mut self.current {
            job.poll();
            if job.result.is_none() {
                return Err(ErrorCode::Busy);
            }
            if !job.acknowledged || job.request_id == request_id {
                return Err(ErrorCode::InvalidState);
            }
        }
        let number = self
            .number
            .checked_add(1)
            .ok_or(ErrorCode::TechnicalFailure)?;
        let run = RunRef {
            instance: instance.into(),
            number,
        };
        let bytes = respond(&run)?;
        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce).map_err(|_| ErrorCode::TechnicalFailure)?;
        let confirmation: String = nonce.iter().map(|byte| format!("{byte:02x}")).collect();
        let (decision, decisions) = mpsc::channel();
        let budget = preflight.as_ref().map(|p| p.budget.clone());
        let shared = Arc::new(Mutex::new(WorkerState {
            stage: "preparing",
            sealed: false,
            progress: Progress::new(&intent.request.scope, &intent.trace_refs),
            // Published before the run is observable: a configured budget is
            // "checking" until the worker decides, never "unconfigured" (P505-01).
            gate: if preflight.is_some() {
                Gate::Checking
            } else {
                Gate::Unconfigured
            },
        }));
        let state = shared.clone();
        let token = CancellationToken::default();
        let cancellation = token.clone();
        let mode = intent.request.mode;
        let inputs: Vec<_> = scope_paths(&intent.request.scope)
            .iter()
            .map(|path| ProtectedInput::capture(path))
            .collect();
        #[cfg(test)]
        let probe = self.probe.clone();
        #[cfg(test)]
        let entry = self.entry.clone();
        let spool_root = self.spool_root.clone();
        let thread = thread::Builder::new()
            .name("lintra-desktop-validation".into())
            .spawn(move || {
                #[cfg(test)]
                if let Some(entry) = &entry {
                    entry.wait();
                }
                if cancellation.is_cancelled() {
                    // The preflight never ran: its gate says so too, or it
                    // would stay "checking" for good (T-UR-105).
                    if preflight.is_some() {
                        let mut state = state.lock().map_err(|_| ErrorCode::TechnicalFailure)?;
                        state.gate = Gate::NotCompleted;
                    }
                    return Ok(Completion::NotStarted);
                }
                let accepted = match &preflight {
                    None => None,
                    Some(preflight) => {
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            soft_budget_gate(&state, preflight, &intent, &cancellation, &decisions)
                        }))
                        .unwrap_or(Err(ErrorCode::TechnicalFailure))?
                        {
                            Some(accepted) => Some(accepted),
                            None => return Ok(Completion::NotStarted),
                        }
                    }
                };
                {
                    let mut state = state.lock().map_err(|_| ErrorCode::TechnicalFailure)?;
                    if cancellation.is_cancelled() {
                        return Ok(Completion::NotStarted);
                    }
                    state.stage = "running";
                }
                let mut observer = |event| {
                    if let Ok(mut state) = state.lock()
                        && !state.sealed
                    {
                        state.progress.update(&event);
                        if matches!(
                            event,
                            ProgressEvent::PhaseStarted(ValidationPhase::FinalizingReport)
                                | ProgressEvent::RunCompleted
                        ) {
                            state.stage = "finalizing";
                        }
                        if event == ProgressEvent::RunCompleted {
                            state.sealed = true;
                        }
                    }
                    #[cfg(test)]
                    if let Some(probe) = &probe {
                        probe(&event);
                    }
                };
                // Unwinding drops pending report guards; a panic is never normative invalidity.
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    work(
                        &mut observer,
                        &cancellation,
                        spool_root.as_deref(),
                        accepted.as_ref(),
                    )
                }))
                .unwrap_or(Err(ErrorCode::TechnicalFailure))
            })
            .map_err(|_| ErrorCode::TechnicalFailure)?;
        self.number = number;
        if let Some(old) = &self.current {
            for input in old.read() {
                if !self.read.contains(input) {
                    self.read.push(input.clone());
                }
            }
        }
        self.current = Some(Job {
            run,
            request_id: request_id.into(),
            plan,
            mode,
            budget,
            confirmation,
            decision: Some(decision),
            shared,
            token,
            thread: Some(thread),
            result: None,
            acknowledged: false,
            inputs,
        });
        Ok(bytes)
    }
    /// Inputs of the current run and of the last published report: files
    /// whose bytes may already be in diagnostics, reports or exports.
    pub(crate) fn input_paths(&self) -> Vec<std::path::PathBuf> {
        let mut paths: Vec<_> = self
            .current
            .iter()
            .flat_map(|job| job.inputs.iter().map(|i| i.path().to_owned()))
            .collect();
        if let Some((_, report)) = &self.last_report {
            paths.extend(report.inputs().iter().map(|i| i.path().to_owned()));
        }
        paths
    }
    /// Identities of every input this instance has read, as captured when
    /// it was read: the current run's and those of every run before it.
    /// Never recaptured from today's paths, which may name another file.
    pub(crate) fn read_inputs(&self) -> Vec<ProtectedInput> {
        let mut inputs = self.read.clone();
        inputs.extend(self.current.iter().flat_map(Job::read).cloned());
        inputs
    }
    pub(crate) fn dispatch(&mut self, request: JobRequest, id: &str) -> Result<Vec<u8>, ErrorCode> {
        let requested = match &request {
            JobRequest::State { run } => run.as_ref(),
            JobRequest::Acknowledge { run }
            | JobRequest::Cancel { run }
            | JobRequest::Progress { run }
            | JobRequest::Budget { run }
            | JobRequest::Decide { run, .. } => Some(run),
            _ => return Err(ErrorCode::InvalidState),
        };
        if requested.is_some_and(|run| self.current.as_ref().is_none_or(|job| &job.run != run)) {
            return Err(ErrorCode::StaleContext);
        }
        self.refresh();
        let Some(job) = &mut self.current else {
            return ipc::response(
                id,
                json!({"schemaVersion":1,"state":"idle","run":null,"outcome":null}),
            );
        };
        match request {
            JobRequest::State { .. } => ipc::response(id, job.snapshot()?),
            JobRequest::Progress { .. } => {
                let sample = job
                    .shared
                    .lock()
                    .map_err(|_| ErrorCode::TechnicalFailure)?
                    .progress
                    .clone();
                ipc::response(id, sample.dto(job.run.dto())?)
            }
            JobRequest::Cancel { .. } => {
                let disposition = if job.result.is_some() {
                    "already_terminal"
                } else {
                    let mut state = job.shared.lock().map_err(|_| ErrorCode::TechnicalFailure)?;
                    if state.sealed {
                        "too_late"
                    } else if job.token.is_cancelled() {
                        "already_requested"
                    } else {
                        job.token.cancel();
                        state.stage = "cancelling";
                        "requested"
                    }
                };
                ipc::response(
                    id,
                    json!({"schemaVersion":1,"run":job.run.dto(),"disposition":disposition}),
                )
            }
            JobRequest::Budget { .. } => {
                let gate = job
                    .shared
                    .lock()
                    .map_err(|_| ErrorCode::TechnicalFailure)?
                    .gate
                    .clone();
                ipc::response(
                    id,
                    gate.dto(job.run.dto(), job.budget.as_ref(), Some(&job.confirmation)),
                )
            }
            JobRequest::Decide {
                handle, proceed, ..
            } => {
                let mut state = job.shared.lock().map_err(|_| ErrorCode::TechnicalFailure)?;
                let Gate::ConfirmationRequired(audit) = state.gate else {
                    // Decided, cancelled, failed or not yet warned: the handle
                    // is no longer (or not yet) the pending decision.
                    return Err(if job.decision.is_none() || job.result.is_some() {
                        ErrorCode::StaleContext
                    } else {
                        ErrorCode::InvalidState
                    });
                };
                if handle != job.confirmation || job.token.is_cancelled() {
                    return Err(ErrorCode::StaleContext);
                }
                // One-time: the sender is consumed, a second decision is stale.
                let sender = job.decision.take().ok_or(ErrorCode::StaleContext)?;
                sender
                    .send(proceed)
                    .map_err(|_| ErrorCode::TechnicalFailure)?;
                state.gate = if proceed {
                    Gate::Proceeded(audit)
                } else {
                    // Annulla is a cancel request of this run: the terminal
                    // is not_started with cancel_requested, as for cancel.
                    job.token.cancel();
                    state.stage = "cancelling";
                    Gate::Declined(audit)
                };
                ipc::response(
                    id,
                    json!({"schemaVersion":1,"run":job.run.dto(),
                        "disposition":if proceed {"proceeding"} else {"cancelled"}}),
                )
            }
            JobRequest::Acknowledge { .. } => {
                if job.result.is_none() {
                    return Err(ErrorCode::InvalidState);
                }
                let bytes = ipc::response(
                    id,
                    json!({"schemaVersion":1,"run":job.run.dto(),"acknowledged":true}),
                )?;
                job.acknowledged = true;
                Ok(bytes)
            }
            _ => Err(ErrorCode::InvalidState),
        }
    }
}

#[cfg(test)]
mod budget_lifecycle;
#[cfg(test)]
mod full_lifecycle;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::{
        fs,
        sync::mpsc,
        time::{Duration, Instant},
    };
    const INSTANCE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    pub(crate) fn fixture() -> (
        tempfile::TempDir,
        Arc<PreparedIntent>,
        Arc<dyn ReferenceDataPreparer>,
    ) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("SYNTHETIC.txt");
        fs::write(&path, b"001A  \nX\n").unwrap();
        let source = crate::configuration::synthetic_source();
        let raw: RawFlowSchema = serde_json::from_str(include_str!(
            "../../../../tests/golden/synthetic/v1/schema.json"
        ))
        .unwrap();
        let intent = Arc::new(PreparedIntent {
            trace_refs: vec!["config_1_trace_0".into()],
            request: ValidationRequest {
                schema_key: SchemaKey {
                    flow_id: FlowId(raw.flow_id.clone()),
                    version: SchemaVersion(raw.schema_version.clone()),
                },
                scope: ValidationScope::Trace(TraceValidationInput {
                    trace_id: TraceId("T1".into()),
                    source: InputSource::Path(path),
                }),
                mode: ValidationMode::LocalOnly,
                options: ValidationOptions {
                    record_length_policy: RecordLengthPolicy::StrictSkipRecord,
                    newline_policy: NewlinePolicy::AutoLfOrCrlf,
                    max_errors: None,
                },
            },
            parameters: Default::default(),
            raw: Arc::new(raw),
            audit: source.audit().clone(),
            source: source.clone(),
        });
        (directory, intent, source.references())
    }

    /// Compile the intent's schema exactly as the worker does, without a run;
    /// synthetic reports published by tests capture no reference evidence.
    pub(crate) fn captured(intent: &PreparedIntent) -> Captured {
        let mut repository = InMemorySchemaRepository::new();
        repository.insert((*intent.raw).clone()).unwrap();
        let registry = SchemaRegistry::new(
            Arc::new(repository),
            SchemaCompiler,
            RawResolvedEncoding::Utf8,
        );
        Captured {
            schema: registry
                .resolve_with_hash(&intent.request.schema_key)
                .unwrap()
                .schema()
                .clone(),
            references: None,
        }
    }

    mod full_schema {
        include!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../tests/support/full_schema.rs"
        ));
    }
    /// Captured Full intent over the shared synthetic two-trace schema
    /// (`S` joins `T` on KEY and compares DATA), inputs in schema order.
    pub(crate) fn full_fixture(
        source: &[u8],
        target: &[u8],
    ) -> (
        tempfile::TempDir,
        Arc<PreparedIntent>,
        Arc<dyn ReferenceDataPreparer>,
    ) {
        let directory = tempfile::tempdir().unwrap();
        let raw: RawFlowSchema = serde_json::from_value(full_schema::raw()).unwrap();
        let traces = [("S", source), ("T", target)]
            .into_iter()
            .map(|(id, bytes)| {
                let path = directory.path().join(format!("{id}=synthetic.txt"));
                fs::write(&path, bytes).unwrap();
                TraceValidationInput {
                    trace_id: TraceId(id.into()),
                    source: InputSource::Path(path),
                }
            })
            .collect();
        let source = crate::configuration::synthetic_source();
        let intent = Arc::new(PreparedIntent {
            trace_refs: vec!["config_1_trace_0".into(), "config_1_trace_1".into()],
            request: ValidationRequest {
                schema_key: SchemaKey {
                    flow_id: FlowId(raw.flow_id.clone()),
                    version: SchemaVersion(raw.schema_version.clone()),
                },
                scope: ValidationScope::Flow(FlowValidationInput { traces }),
                mode: ValidationMode::Full,
                options: ValidationOptions {
                    record_length_policy: RecordLengthPolicy::StrictSkipRecord,
                    newline_policy: NewlinePolicy::AutoLfOrCrlf,
                    max_errors: None,
                },
            },
            parameters: Default::default(),
            raw: Arc::new(raw),
            audit: source.audit().clone(),
            source: source.clone(),
        });
        (directory, intent, source.references())
    }
    /// Direct call to the public service with the same captured request,
    /// parameters and reference preparer used by the native worker.
    fn direct(
        intent: &PreparedIntent,
        refs: Arc<dyn ReferenceDataPreparer>,
    ) -> (ValidationRunOutcome, Vec<u8>) {
        let mut repo = InMemorySchemaRepository::new();
        repo.insert((*intent.raw).clone()).unwrap();
        let service = ValidationService::new(Arc::new(SchemaRegistry::new(
            Arc::new(repo),
            SchemaCompiler,
            RawResolvedEncoding::Utf8,
        )))
        .with_reference_data(
            refs,
            DatasetPreparationPolicy::ContinueWithAvailableEvidence,
        );
        let mut sink = JsonlSink::new(Vec::new());
        let outcome = service
            .validate_with_typed_parameters(
                intent.request.clone(),
                intent.parameters.clone(),
                &mut sink,
                &mut |_| {},
                &CancellationToken::default(),
            )
            .unwrap();
        (outcome, sink.finish().unwrap())
    }
    /// Wall clock and elapsed are runtime metadata, not diagnostics.
    fn normalize(bytes: &[u8]) -> Vec<Value> {
        String::from_utf8_lossy(bytes)
            .lines()
            .map(|line| {
                let mut row: Value = serde_json::from_str(line).unwrap();
                if let Some(obj) = row.as_object_mut() {
                    obj.remove("started_at");
                    obj.remove("elapsed");
                }
                row
            })
            .collect()
    }
    fn value(bytes: Vec<u8>) -> Value {
        serde_json::from_slice(&bytes).unwrap()
    }
    fn current(jobs: &mut Jobs) -> Value {
        value(
            jobs.dispatch(JobRequest::State { run: None }, "state")
                .unwrap(),
        )["payload"]
            .clone()
    }
    fn wait(jobs: &mut Jobs) -> Value {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let state = current(jobs);
            if state["state"] == "terminal" {
                return state;
            }
            assert!(Instant::now() < deadline, "worker did not terminate");
            thread::yield_now();
        }
    }
    fn run(jobs: &Jobs) -> RunRef {
        jobs.current.as_ref().unwrap().run.clone()
    }
    fn start(
        jobs: &mut Jobs,
        intent: Arc<PreparedIntent>,
        refs: Arc<dyn ReferenceDataPreparer>,
        id: &str,
    ) {
        jobs.start(INSTANCE, id, "plan_1".into(), intent, refs)
            .unwrap();
    }

    /// U-OPS-03: no production spool outside the per-account folder.
    #[test]
    fn a_production_spool_needs_the_account_folder() {
        let account = std::path::Path::new("/account/spool");
        assert_eq!(spool_parent(None, true), Err(ErrorCode::InvalidState));
        assert_eq!(spool_parent(Some(account), true), Ok(Some(account)));
        assert_eq!(spool_parent(None, false), Ok(None));
    }

    /// T-MIG-P7-03: the spool of a run in the system temporary directory
    /// (tests without a root) and in a given root is owner-only, whatever
    /// the directory it is created in allows.
    #[cfg(unix)]
    #[test]
    fn run_spool_is_owner_only_in_the_system_and_in_a_given_temporary_root() {
        use std::os::unix::fs::PermissionsExt;
        let mode =
            |path: &std::path::Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        let (_directory, intent, refs) = fixture();
        let mut jobs = Jobs::default();
        start(&mut jobs, intent, refs, "start_1");
        assert_eq!(wait(&mut jobs)["outcome"]["report_available"], true);
        let (_, report) = jobs.last_report.as_ref().unwrap();
        assert_eq!(mode(report.directory.path()), 0o700);
        assert!(report.directory.path().join("errors.jsonl").is_file());
        let shared = tempfile::tempdir().unwrap();
        fs::set_permissions(shared.path(), fs::Permissions::from_mode(0o777)).unwrap();
        let spool = run_spool(Some(shared.path())).unwrap();
        assert_eq!(mode(spool.path()), 0o700);
        assert!(spool.path().starts_with(shared.path()));
        assert!(
            spool
                .path()
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("lintra-desktop-run-")
        );
    }

    #[test]
    fn actual_local_worker_retains_terminal_report_identity_and_matches_core_jsonl() {
        let (_directory, intent, refs) = fixture();
        let mut jobs = Jobs::default();
        start(&mut jobs, intent.clone(), refs.clone(), "start_1");
        let terminal = wait(&mut jobs);
        assert_eq!(terminal["outcome"]["status"], "completed_invalid");
        assert_eq!(terminal["outcome"]["report_available"], true);
        let first = run(&jobs);
        let (identity, report) = jobs.last_report.as_ref().unwrap();
        assert_eq!(*identity, first);
        {
            let index = report.index.lock().unwrap();
            assert_eq!(index.row_count(), 1);
            assert_eq!(index.total(), 1);
            assert_eq!(index.cache_len(), 0);
            assert_eq!(index.decoded_rows(), 0);
        }
        let old_path = report.directory.path().to_owned();
        let bytes = fs::read(old_path.join("errors.jsonl")).unwrap();
        assert!(!terminal.to_string().contains(old_path.to_str().unwrap()));
        // Compare canonical output with a direct call to the same public service.
        let mut repo = InMemorySchemaRepository::new();
        repo.insert((*intent.raw).clone()).unwrap();
        let registry = Arc::new(SchemaRegistry::new(
            Arc::new(repo),
            SchemaCompiler,
            RawResolvedEncoding::Utf8,
        ));
        let service = ValidationService::new(registry).with_reference_data(
            refs.clone(),
            DatasetPreparationPolicy::ContinueWithAvailableEvidence,
        );
        let mut sink = JsonlSink::new(Vec::new());
        service
            .validate_with_typed_parameters(
                intent.request.clone(),
                intent.parameters.clone(),
                &mut sink,
                &mut |_| {},
                &CancellationToken::default(),
            )
            .unwrap();
        let direct = sink.finish().unwrap();
        // Wall clock and elapsed are intentionally runtime metadata, not diagnostics.
        fn normalize(bytes: &[u8]) -> Vec<Value> {
            String::from_utf8_lossy(bytes)
                .lines()
                .map(|line| {
                    let mut row: Value = serde_json::from_str(line).unwrap();
                    if let Some(obj) = row.as_object_mut() {
                        obj.remove("started_at");
                        obj.remove("elapsed");
                    }
                    row
                })
                .collect()
        }
        assert_eq!(normalize(&bytes), normalize(&direct));
        assert_eq!(current(&mut jobs), terminal);
        assert_eq!(
            jobs.start(
                INSTANCE,
                "start_2",
                "plan_1".into(),
                intent.clone(),
                refs.clone()
            ),
            Err(ErrorCode::InvalidState)
        );
        jobs.dispatch(JobRequest::Acknowledge { run: first.clone() }, "ack")
            .unwrap();
        jobs.dispatch(JobRequest::Acknowledge { run: first.clone() }, "ack_again")
            .unwrap();
        assert_eq!(
            jobs.start(
                INSTANCE,
                "start_1",
                "plan_1".into(),
                intent.clone(),
                refs.clone()
            ),
            Err(ErrorCode::InvalidState)
        );
        // Failed new input keeps the previous report under its original run identity.
        let InputSource::Path(path) = &match &intent.request.scope {
            ValidationScope::Trace(t) => t,
            _ => unreachable!(),
        }
        .source;
        fs::remove_file(path).unwrap();
        start(&mut jobs, intent, refs, "start_2");
        assert_eq!(run(&jobs).number, 2);
        assert_eq!(
            jobs.dispatch(
                JobRequest::State {
                    run: Some(first.clone())
                },
                "stale"
            ),
            Err(ErrorCode::StaleContext)
        );
        assert_eq!(wait(&mut jobs)["outcome"]["kind"], "technical_failure");
        assert_eq!(jobs.last_report.as_ref().unwrap().0, first);
        assert!(old_path.exists());
        drop(jobs);
        assert!(!old_path.exists());
    }

    #[test]
    fn cancellation_after_final_checkpoint_preserves_completed_report() {
        let (_directory, intent, refs) = fixture();
        let token = CancellationToken::default();
        let mut observer = |event| {
            // RunCompleted follows the final checkpoint and precedes index preparation.
            if event == ProgressEvent::RunCompleted {
                token.cancel();
            }
        };
        let completion = execute(intent, refs, &mut observer, &token).unwrap();
        assert!(token.is_cancelled());
        let Completion::Validation { outcome, report } = completion else {
            panic!("service was entered")
        };
        assert_eq!(outcome.status, RunStatus::CompletedInvalid);
        assert_eq!(
            outcome.summary.completeness(),
            ValidationCompleteness::Complete
        );
        let mut report = report.unwrap();
        let report = Arc::get_mut(&mut report).unwrap();
        assert!(report.directory.path().join("errors.jsonl").exists());
        let index = report.index.get_mut().unwrap();
        assert_eq!(index.row_count(), 1);
        assert!(index.read_row(0).unwrap().is_some());
    }

    #[test]
    fn native_report_owns_shared_lazy_index_for_valid_and_invalid_output() {
        for valid in [true, false] {
            let (_input_directory, intent, refs) = fixture();
            if valid {
                let ValidationScope::Trace(input) = &intent.request.scope else {
                    unreachable!()
                };
                let InputSource::Path(path) = &input.source;
                fs::write(path, b"001A  \n").unwrap();
            }
            let completion =
                execute(intent, refs, &mut |_| {}, &CancellationToken::default()).unwrap();
            let Completion::Validation { outcome, report } = completion else {
                panic!("service was entered")
            };
            assert_eq!(
                outcome.status,
                if valid {
                    RunStatus::CompletedValid
                } else {
                    RunStatus::CompletedInvalid
                }
            );
            let mut report = report.unwrap();
            let path = report.directory.path().to_owned();
            let index = Arc::get_mut(&mut report).unwrap().index.get_mut().unwrap();
            assert_eq!(index.row_count(), usize::from(!valid));
            assert_eq!(index.offset_bytes(), usize::from(!valid) * 8);
            assert_eq!(index.decoded_rows(), 0);
            assert_eq!(index.cache_len(), 0);
            if valid {
                assert_eq!(index.read_row(0).unwrap(), None);
            } else {
                let error = index.read_row(0).unwrap().unwrap();
                assert_eq!(error.code.as_symbol().unwrap(), "E_RECORD_LENGTH");
                assert_eq!(error.line_number, 2);
                assert_eq!(index.read_row(0).unwrap().unwrap(), error);
                assert_eq!(index.decoded_rows(), 1);
                assert_eq!(index.cache_len(), 1);
            }
            let retained = report.clone();
            drop(report);
            assert!(
                path.exists(),
                "a retained report still owns reader and spool"
            );
            drop(retained);
            assert!(
                !path.exists(),
                "dropping the last reader releases the spool"
            );
        }
    }

    // A real owned thread holds finalization open so control races are deterministic.
    fn held_job(sealed: bool) -> (Jobs, mpsc::SyncSender<WorkerResult>) {
        let (tx, rx) = mpsc::sync_channel(0);
        let (_directory, intent, _) = fixture();
        let shared = Arc::new(Mutex::new(WorkerState {
            stage: "finalizing",
            sealed,
            progress: Progress::new(&intent.request.scope, &intent.trace_refs),
            gate: Gate::Unconfigured,
        }));
        let job = Job {
            run: RunRef {
                instance: INSTANCE.into(),
                number: 1,
            },
            request_id: "start".into(),
            plan: "plan_1".into(),
            mode: ValidationMode::LocalOnly,
            budget: None,
            confirmation: "h".repeat(32),
            decision: None,
            shared,
            token: CancellationToken::default(),
            thread: Some(thread::spawn(move || rx.recv().unwrap())),
            result: None,
            acknowledged: false,
            inputs: Vec::new(),
        };
        (
            Jobs {
                number: 1,
                current: Some(job),
                results: Default::default(),
                exports: Default::default(),
                last_report: None,
                read: Vec::new(),
                probe: None,
                entry: None,
                spool_root: None,
            },
            tx,
        )
    }
    #[test]
    fn cancel_is_idempotent_and_service_completion_is_not_terminal() {
        let (mut jobs, release) = held_job(false);
        let run = run(&jobs);
        let (_directory, intent, refs) = fixture();
        assert_eq!(
            jobs.start(INSTANCE, "second", "plan_1".into(), intent, refs),
            Err(ErrorCode::Busy)
        );
        assert_eq!(jobs.number, 1);
        for expected in ["requested", "already_requested"] {
            assert_eq!(
                value(
                    jobs.dispatch(JobRequest::Cancel { run: run.clone() }, "cancel")
                        .unwrap()
                )["payload"]["disposition"],
                expected
            );
        }
        assert_eq!(current(&mut jobs)["state"], "cancelling");
        assert_eq!(
            jobs.dispatch(JobRequest::Acknowledge { run: run.clone() }, "ack"),
            Err(ErrorCode::InvalidState)
        );
        jobs.current.as_ref().unwrap().shared.lock().unwrap().sealed = true;
        assert_eq!(
            value(
                jobs.dispatch(JobRequest::Cancel { run: run.clone() }, "late")
                    .unwrap()
            )["payload"]["disposition"],
            "too_late"
        );
        release.send(Err(ErrorCode::TechnicalFailure)).unwrap();
        assert_eq!(wait(&mut jobs)["outcome"]["kind"], "technical_failure");
        assert_eq!(
            value(jobs.dispatch(JobRequest::Cancel { run }, "done").unwrap())["payload"]["disposition"],
            "already_terminal"
        );
    }
    #[test]
    fn failed_progress_does_not_replace_reliable_terminal_and_drop_joins_owned_worker() {
        let (mut jobs, release) = held_job(true);
        let run = run(&jobs);
        jobs.current
            .as_ref()
            .unwrap()
            .shared
            .lock()
            .unwrap()
            .progress
            .update(&ProgressEvent::CrossRecordsProcessed { count: 1 });
        assert_eq!(
            jobs.dispatch(JobRequest::Progress { run }, "progress"),
            Err(ErrorCode::TechnicalFailure)
        );
        assert_eq!(current(&mut jobs)["state"], "finalizing");
        let token = jobs.current.as_ref().unwrap().token.clone();
        let (dropped_tx, dropped_rx) = mpsc::channel();
        let dropper = thread::spawn(move || {
            drop(jobs);
            dropped_tx.send(()).unwrap();
        });
        let deadline = Instant::now() + Duration::from_secs(5);
        while !token.is_cancelled() {
            assert!(Instant::now() < deadline);
            thread::yield_now();
        }
        assert!(dropped_rx.try_recv().is_err());
        release.send(Err(ErrorCode::TechnicalFailure)).unwrap();
        dropped_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        dropper.join().unwrap();
    }
    #[test]
    fn terminal_survives_poisoned_progress_and_cancelled_service_never_publishes() {
        let (mut jobs, release) = held_job(true);
        let shared = jobs.current.as_ref().unwrap().shared.clone();
        let _ = std::panic::catch_unwind(move || {
            let _guard = shared.lock().unwrap();
            panic!("synthetic progress panic");
        });
        release.send(Err(ErrorCode::TechnicalFailure)).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while !jobs
            .current
            .as_ref()
            .unwrap()
            .thread
            .as_ref()
            .unwrap()
            .is_finished()
        {
            assert!(Instant::now() < deadline);
            thread::yield_now();
        }
        assert_eq!(wait(&mut jobs)["outcome"]["kind"], "technical_failure");
        let run = run(&jobs);
        assert_eq!(
            value(jobs.dispatch(JobRequest::Cancel { run }, "cancel").unwrap())["payload"]["disposition"],
            "already_terminal"
        );
        let (_directory, intent, refs) = fixture();
        let token = CancellationToken::default();
        token.cancel();
        let completion = execute(intent, refs, &mut |_| {}, &token).unwrap();
        match completion {
            Completion::Validation { outcome, report } => {
                assert_eq!(outcome.status, RunStatus::Cancelled);
                assert_eq!(
                    outcome.summary.completeness(),
                    ValidationCompleteness::Partial
                );
                assert!(report.is_none());
            }
            _ => panic!("service was entered"),
        }
    }
    #[test]
    fn truncated_service_output_is_partial_and_has_no_published_report() {
        let (_directory, mut intent, refs) = fixture();
        Arc::get_mut(&mut intent)
            .unwrap()
            .request
            .options
            .max_errors = Some(1);
        let completion = execute(intent, refs, &mut |_| {}, &CancellationToken::default()).unwrap();
        match completion {
            Completion::Validation { outcome, report } => {
                assert_eq!(outcome.status, RunStatus::CompletedInvalid);
                assert!(outcome.summary.truncated);
                assert_eq!(
                    outcome.summary.completeness(),
                    ValidationCompleteness::Partial
                );
                assert!(report.is_none());
            }
            _ => panic!("service was entered"),
        }
    }
    #[test]
    fn strict_run_dtos_reject_paths_versions_and_noncanonical_or_overflow_ids() {
        let valid = json!({"schemaVersion":1,"instance_id":INSTANCE,"run_id":"1"});
        for operation in [
            "validation_progress",
            "validation_cancel",
            "validation_acknowledge",
        ] {
            assert!(
                JobRequest::decode(
                    operation,
                    json!({"schemaVersion":1,"run":valid}).as_object().unwrap()
                )
                .is_ok()
            );
            for run in [
                json!({"schemaVersion":2,"instance_id":INSTANCE,"run_id":"1"}),
                json!({"schemaVersion":1,"instance_id":INSTANCE,"run_id":"01"}),
                json!({"schemaVersion":1,"instance_id":INSTANCE,"run_id":"18446744073709551616"}),
                json!({"schemaVersion":1,"instance_id":INSTANCE,"run_id":"1","path":"SYNTHETIC"}),
            ] {
                assert!(
                    JobRequest::decode(
                        operation,
                        json!({"schemaVersion":1,"run":run}).as_object().unwrap()
                    )
                    .is_err()
                );
            }
        }
        let (_directory, intent, refs) = fixture();
        let mut jobs = Jobs {
            number: u64::MAX,
            ..Default::default()
        };
        assert_eq!(
            jobs.start(INSTANCE, "start", "plan_1".into(), intent, refs),
            Err(ErrorCode::TechnicalFailure)
        );
        assert!(jobs.current.is_none());
    }

    /// P4-11 acceptance: one owned Full worker per bundle produces exactly the
    /// outcome, summary and canonical JSONL of a direct call to the public
    /// service, across valid, cross-invalid, missing-related and Unknown/Partial
    /// synthetic bundles. Only wall clock/elapsed runtime metadata may differ.
    #[test]
    fn full_worker_matches_direct_service_outcome_summary_and_canonical_jsonl() {
        for (source, target, status, completeness, code) in [
            (
                &b"01AAOK\n"[..],
                &b"11AAOK\n"[..],
                RunStatus::CompletedValid,
                ValidationCompleteness::Complete,
                None,
            ),
            (
                b"01AANO\n02BBOK\n",
                b"11AAOK\n12BBOK\n",
                RunStatus::CompletedInvalid,
                ValidationCompleteness::Complete,
                Some("E_CROSS_FIELD"),
            ),
            (
                b"01CCOK\n",
                b"11AAOK\n",
                RunStatus::CompletedInvalid,
                ValidationCompleteness::Complete,
                Some("E_RELATED_RECORD_MISSING"),
            ),
            (
                b"01AAOK\n",
                b"bad\n11BBOK\n",
                RunStatus::CompletedInvalid,
                ValidationCompleteness::Partial,
                Some("E_RECORD_LENGTH"),
            ),
        ] {
            let (directory, intent, refs) = full_fixture(source, target);
            let mut jobs = Jobs::default();
            start(&mut jobs, intent.clone(), refs.clone(), "start_full");
            let terminal = wait(&mut jobs);
            assert_eq!(terminal["mode"], "full");
            assert_eq!(terminal["outcome"]["report_available"], true);
            // Per-trace/pass progress stays a valid single sample of one run.
            let run = run(&jobs);
            let progress = value(
                jobs.dispatch(JobRequest::Progress { run: run.clone() }, "progress")
                    .unwrap(),
            )["payload"]
                .clone();
            assert_eq!(progress["run"], run.dto());
            assert!(
                ["cross_record_validation", "finalizing_report"]
                    .contains(&progress["phase"].as_str().unwrap()),
                "{progress}"
            );
            let job = jobs.current.as_ref().unwrap();
            let Some(Ok(Completion::Validation {
                outcome,
                report: Some(report),
            })) = &job.result
            else {
                panic!("Full run must publish its report")
            };
            let (expected, expected_jsonl) = direct(&intent, refs);
            assert_eq!(outcome.status, status);
            assert_eq!(outcome.summary.completeness(), completeness);
            assert_eq!(outcome.summary.validation_mode, ValidationMode::Full);
            assert!(matches!(
                &outcome.summary.scope_summary,
                ScopeSummary::Flow { trace_ids }
                    if trace_ids.iter().map(|t| t.0.as_str()).collect::<Vec<_>>() == ["S", "T"]
            ));
            let mut actual = outcome.summary.clone();
            actual.started_at = expected.summary.started_at;
            actual.elapsed = expected.summary.elapsed;
            assert_eq!(outcome.status, expected.status);
            assert_eq!(actual, expected.summary);
            let bytes = fs::read(report.directory.path().join("errors.jsonl")).unwrap();
            assert_eq!(normalize(&bytes), normalize(&expected_jsonl));
            // The report is shared (Arc) since P4-08: read the unfiltered index
            // through its Mutex accessor, without consuming any row.
            let (total, rows, decoded) = report
                .with_index(|index| Ok((index.total(), index.row_count(), index.decoded_rows())))
                .unwrap();
            assert_eq!(total, outcome.summary.total_errors);
            assert_eq!(rows as u64, outcome.summary.total_errors);
            assert_eq!(decoded, 0, "no eager decoding");
            assert!(
                !terminal
                    .to_string()
                    .contains(directory.path().to_str().unwrap())
            );
            // Canonical service order is preserved: no adapter merge or sort.
            let codes = normalize(&bytes)
                .iter()
                .filter_map(|row| row.get("code").and_then(Value::as_str).map(str::to_owned))
                .collect::<Vec<_>>();
            match code {
                None => assert!(codes.is_empty(), "{codes:?}"),
                Some(code) => assert!(codes.iter().any(|c| c == code), "{codes:?}"),
            }
        }
    }

    /// Cooperative cancellation inside PASS1 and PASS2 of a Full bundle stays
    /// a Cancelled/Partial outcome without a published report; a missing
    /// bundle input is technical, never completed_valid/invalid.
    #[test]
    fn full_cancel_in_each_pass_and_input_failure_never_publish_or_complete() {
        for phase in [
            ValidationPhase::LocalValidation,
            ValidationPhase::CrossRecordValidation,
        ] {
            let (_directory, intent, refs) = full_fixture(b"01AANO\n", b"11AAOK\n");
            let token = CancellationToken::default();
            let mut observer = |event| {
                if event == ProgressEvent::PhaseStarted(phase) {
                    token.cancel();
                }
            };
            match execute(intent, refs, &mut observer, &token).unwrap() {
                Completion::Validation { outcome, report } => {
                    assert_eq!(outcome.status, RunStatus::Cancelled, "{phase:?}");
                    assert_eq!(
                        outcome.summary.completeness(),
                        ValidationCompleteness::Partial
                    );
                    assert!(report.is_none(), "{phase:?}");
                }
                _ => panic!("service was entered"),
            }
        }
        let (_directory, intent, refs) = full_fixture(b"01AAOK\n", b"11AAOK\n");
        let ValidationScope::Flow(flow) = &intent.request.scope else {
            unreachable!()
        };
        let InputSource::Path(path) = &flow.traces[1].source;
        fs::remove_file(path).unwrap();
        let mut jobs = Jobs::default();
        start(&mut jobs, intent, refs, "start_missing");
        let terminal = wait(&mut jobs);
        assert_eq!(terminal["outcome"]["kind"], "technical_failure");
        assert!(jobs.last_report.is_none());
    }

    /// The operational error limit truncates a Full bundle: Partial, never
    /// exportable, and no report is published.
    #[test]
    fn truncated_full_bundle_is_partial_without_published_report() {
        let (_directory, mut intent, refs) = full_fixture(b"01AANO\n02BBNO\n", b"11AAOK\n12BBOK\n");
        Arc::get_mut(&mut intent)
            .unwrap()
            .request
            .options
            .max_errors = Some(1);
        match execute(intent, refs, &mut |_| {}, &CancellationToken::default()).unwrap() {
            Completion::Validation { outcome, report } => {
                assert!(outcome.summary.truncated);
                assert_eq!(
                    outcome.summary.completeness(),
                    ValidationCompleteness::Partial
                );
                assert!(report.is_none());
            }
            _ => panic!("service was entered"),
        }
    }
}
