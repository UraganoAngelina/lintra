//! Two-pass, single-run execution. Historical storage and application request
//! handling remain outside this module. All input I/O goes through TraceValidator.
use super::{
    deferred::DeferredDiagnostics,
    flow_validator::{CrossPassControl, run_cross_record_rules},
    trace_validator::{FullRecordCollector, TracePassOnePorts},
};
use crate::domain::ExecutionStop;
use crate::*;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    error::Error,
    fmt,
    path::Path,
};

type TechnicalError = Box<dyn Error + Send + Sync>;

/// Borrowed pass-one evidence for an explicit application producer. No storage,
/// cryptography or regulatory decision is owned by this neutral engine hook.
pub(crate) trait FlowRecordObserver {
    /// Policy producers can exclude rejected rows from valid join contexts.
    fn record_eligible(&self, _trace: &TraceId, _line: u64) -> bool {
        true
    }
    /// Diagnostics of the record just observed that belong to pass two.
    fn take_deferred(&mut self) -> Vec<ValidationError> {
        Vec::new()
    }
    fn cross_run_summary(&self) -> Option<CrossRunValidationSummary> {
        None
    }
    fn historical_context(&self) -> Option<&dyn super::projected_context::HistoricalSetContext> {
        None
    }
    fn finish_pass_one(
        &mut self,
        _coverage: &[TraceCoverageEvidence],
    ) -> Result<(), TechnicalError> {
        Ok(())
    }
    fn on_record(
        &mut self,
        trace: &CompiledRecordSchema,
        record: &RawRecord<'_>,
        key: &JoinKey,
        operands: &[super::record_validator::OperandValidity],
    ) -> Result<(), TechnicalError>;
    /// The record just observed repeats the key of an earlier one.
    fn duplicate_record(&mut self) {}
}

pub struct FlowTraceInput<'a> {
    pub trace_id: &'a TraceId,
    pub path: &'a Path,
}
#[derive(Debug)]
pub enum FlowValidationError {
    UnknownTrace(TraceId),
    DuplicateTrace(TraceId),
    MissingTrace(TraceId),
    EmptyPath(TraceId),
    ReferencesNotConfigured,
    ReferenceObserver(TechnicalError),
    Trace(TraceValidationError),
    Cross(CrossRecordValidationError),
    Summary(SummaryBuildError),
    Inputs(RelatedContextError),
    InvalidPlan,
}
impl fmt::Display for FlowValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnknownTrace(_) => "i file contengono un tracciato sconosciuto",
            Self::DuplicateTrace(_) => "i file contengono un tracciato duplicato",
            Self::MissingTrace(_) => "manca un tracciato obbligatorio",
            Self::EmptyPath(_) => "un tracciato ha il percorso vuoto",
            Self::ReferencesNotConfigured => {
                "l’analisi completa richiede dati di riferimento già preparati"
            }
            Self::ReferenceObserver(_) => {
                "registrazione dei controlli sui dati di riferimento non riuscita"
            }
            Self::Trace(_) => "analisi di un tracciato non riuscita",
            Self::Cross(_) => "controlli fra tracciati non riusciti",
            Self::Summary(_) => "aggiornamento del riepilogo non riuscito",
            Self::Inputs(_) => "collegamento dei parametri ai file di input non riuscito",
            Self::InvalidPlan => "il piano dell’analisi completa non è coerente",
        })
    }
}
impl Error for FlowValidationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::ReferenceObserver(e) => Some(e.as_ref()),
            Self::Trace(e) => Some(e),
            Self::Cross(e) => Some(e),
            Self::Summary(e) => Some(e),
            Self::Inputs(e) => Some(e),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlowEvent {
    Trace(TraceEvent),
    CrossStarted,
    CrossRecordsProcessed { count: u64 },
    Completed,
    Cancelled,
}
pub struct FlowControl<'a> {
    pub is_cancelled: &'a dyn Fn() -> bool,
    pub on_event: &'a mut dyn FnMut(FlowEvent),
}
/// Actual per-trace aggregation ports: provenance is never assigned using a
/// single trace collector for the entire bundle.
pub trait FlowReferenceObservers {
    fn for_trace(
        &mut self,
        trace: &TraceId,
    ) -> Result<&mut dyn ReferenceEvaluationObserver, TechnicalError>;
}
pub struct FlowExecutionPorts<'a, 'control> {
    pub sink: &'a mut dyn ValidationSink,
    pub summary: &'a mut ValidationSummaryBuilder,
    pub audits: &'a InputAuditSession,
    pub control: &'a mut FlowControl<'control>,
    pub reference_observers: Option<&'a mut dyn FlowReferenceObservers>,
    pub cross_observer: Option<&'a mut dyn CrossRecordEvaluationObserver>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowCompletion {
    Completed,
    Cancelled,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NonDefinitiveCrossResult {
    Unknown(UnknownReason),
    NotApplicable,
}
#[derive(Debug, Clone)]
pub struct CrossEvidenceCause {
    pub result: NonDefinitiveCrossResult,
    pub join_id: Option<JoinId>,
    pub diagnostic: Option<RelatedDiagnostic>,
    pub evaluations: u64,
}
#[derive(Debug, Clone)]
pub struct CrossControlEvidence {
    pub trace_id: TraceId,
    pub rule_id: String,
    pub counts: CrossRecordPassSummary,
    /// Source-record/rule evaluations not performed (unprojectable rows or a
    /// controlled stop), distinct from the number of declared rule IDs.
    pub skipped_evaluations: u64,
    pub non_definitive: Vec<CrossEvidenceCause>,
}
#[derive(Debug, Clone)]
pub struct RecordKeyEvidence {
    pub trace_id: TraceId,
    pub checked: u64,
    pub duplicates: u64,
    pub inconclusive: u64,
}
#[derive(Debug)]
pub struct FlowValidationArtifacts {
    pub completion: FlowCompletion,
    pub counters: ValidationCounters,
    pub traces: Vec<TraceCoverageEvidence>,
    pub record_keys: Vec<RecordKeyEvidence>,
    pub cross: Vec<CrossControlEvidence>,
    pub cross_totals: CrossRecordPassSummary,
}

/// Private bounded result. Keeping it separate preserves every field and enum
/// variant of the public unlimited engine API; application alone maps the stop
/// into the existing summary.truncated/Partial contract.
#[derive(Debug)]
pub(crate) struct FlowRunArtifacts {
    pub cross_run_validation: Option<CrossRunValidationSummary>,
    pub completion: ExecutionStop,
    pub counters: ValidationCounters,
    pub traces: Vec<TraceCoverageEvidence>,
    pub record_keys: Vec<RecordKeyEvidence>,
    pub cross: Vec<CrossControlEvidence>,
    pub cross_totals: CrossRecordPassSummary,
}
impl FlowRunArtifacts {
    fn into_unlimited(self) -> Result<FlowValidationArtifacts, FlowValidationError> {
        let completion = match self.completion {
            ExecutionStop::Completed => FlowCompletion::Completed,
            ExecutionStop::Cancelled => FlowCompletion::Cancelled,
            ExecutionStop::ErrorLimit => return Err(FlowValidationError::InvalidPlan),
        };
        Ok(FlowValidationArtifacts {
            completion,
            counters: self.counters,
            traces: self.traces,
            record_keys: self.record_keys,
            cross: self.cross,
            cross_totals: self.cross_totals,
        })
    }
}

pub struct FlowValidator<'a> {
    schema: &'a CompiledFlowSchema,
    references: Option<&'a PreparedReferenceEvidence>,
    newline: NewlinePolicy,
}
impl<'a> FlowValidator<'a> {
    pub fn new(
        schema: &'a CompiledFlowSchema,
        newline: NewlinePolicy,
    ) -> Result<Self, FlowValidationError> {
        if !schema.required_reference_data().is_empty() {
            return Err(FlowValidationError::ReferencesNotConfigured);
        }
        Ok(Self {
            schema,
            references: None,
            newline,
        })
    }
    pub fn with_reference_data(
        schema: &'a CompiledFlowSchema,
        references: &'a PreparedReferenceEvidence,
        newline: NewlinePolicy,
    ) -> Result<Self, FlowValidationError> {
        if references.datasets().len() != schema.required_reference_data().len() {
            return Err(FlowValidationError::ReferencesNotConfigured);
        }
        // Reuse the real record preflight, including expected digest binding.
        for trace in schema.traces() {
            ReferenceRecordValidator::new(schema, trace.id(), references)
                .map_err(|e| FlowValidationError::Trace(TraceValidationError::Record(e)))?;
        }
        Ok(Self {
            schema,
            references: Some(references),
            newline,
        })
    }
    pub fn validate(
        &self,
        inputs: &[FlowTraceInput<'_>],
        parameters: &BTreeMap<String, JoinParameterValue>,
        ports: FlowExecutionPorts<'_, '_>,
    ) -> Result<FlowValidationArtifacts, FlowValidationError> {
        if ports.summary.error_budget().is_some() {
            return Err(FlowValidationError::InvalidPlan);
        }
        self.validate_with_record_observer(inputs, parameters, ports, None)
            .and_then(FlowRunArtifacts::into_unlimited)
    }
    pub(crate) fn validate_with_record_observer(
        &self,
        inputs: &[FlowTraceInput<'_>],
        parameters: &BTreeMap<String, JoinParameterValue>,
        mut ports: FlowExecutionPorts<'_, '_>,
        mut record_observer: Option<&mut dyn FlowRecordObserver>,
    ) -> Result<FlowRunArtifacts, FlowValidationError> {
        if !self.schema.history_existence().is_empty()
            && record_observer
                .as_deref()
                .and_then(|o| o.historical_context())
                .is_none()
        {
            return Err(FlowValidationError::InvalidPlan);
        }
        // A mandatory cross-run policy needs its producer before any input is
        // read: without it no Full outcome can be definitive.
        let cross_run = self
            .schema
            .persistence_policy()
            .as_ref()
            .is_some_and(|p| p.cross_run_validation.is_some());
        if cross_run
            && record_observer
                .as_deref()
                .and_then(|o| o.cross_run_summary())
                .is_none()
        {
            return Err(FlowValidationError::InvalidPlan);
        }
        let context = crate::VerifiedRunContext::new(
            self.schema,
            parameters.clone(),
            crate::ValidationMode::Full,
        )
        .map_err(FlowValidationError::Inputs)?;
        let prepared = prepare_flow(self.schema, inputs, context.parameters())?;
        let available = prepared
            .iter()
            .map(|(index, _)| self.schema.traces()[*index].id().clone())
            .collect::<Vec<_>>();
        if !self.schema.required_reference_data().is_empty() {
            let observers = ports
                .reference_observers
                .as_deref_mut()
                .ok_or(FlowValidationError::ReferencesNotConfigured)?;
            for trace in &available {
                observers
                    .for_trace(trace)
                    .map_err(FlowValidationError::ReferenceObserver)?;
            }
        }
        ports
            .summary
            .begin_full(
                self.schema.key(),
                &available,
                self.schema
                    .traces()
                    .iter()
                    .map(|trace| trace.id().clone())
                    .collect(),
                self.schema
                    .cross_record_plan()
                    .rules
                    .iter()
                    .map(|plan| {
                        (
                            self.schema.traces()[plan.source_trace].id().clone(),
                            plan.rule.id.to_string(),
                        )
                    })
                    .collect(),
                cross_run,
            )
            .map_err(FlowValidationError::Summary)?;
        let mut state = FlowState::new(self.schema);
        for (index, path) in prepared {
            if ports.summary.error_limit_reached() {
                return state.finish_interrupted(
                    ExecutionStop::ErrorLimit,
                    ports,
                    record_observer.as_deref(),
                );
            }
            if (ports.control.is_cancelled)() {
                return state.finish_interrupted(
                    ExecutionStop::Cancelled,
                    ports,
                    record_observer.as_deref(),
                );
            }
            let trace = &self.schema.traces()[index];
            let mut collector = ProjectionCollector {
                flow: self.schema,
                trace_index: index,
                state: &mut state,
                keys: HashMap::new(),
                record_observer: &mut record_observer,
            };
            let mut on_event = |event| (ports.control.on_event)(FlowEvent::Trace(event));
            let mut control = TraceControl {
                is_cancelled: ports.control.is_cancelled,
                on_event: &mut on_event,
            };
            let mut validator = match self.references {
                Some(references) => {
                    // A reference snapshot can be supplied for a flow with no
                    // dependencies without inventing an observer.
                    if self.schema.required_reference_data().is_empty() {
                        TraceValidator::new(self.schema, trace.id(), self.newline)
                    } else {
                        let observer = ports
                            .reference_observers
                            .as_deref_mut()
                            .ok_or(FlowValidationError::ReferencesNotConfigured)?
                            .for_trace(trace.id())
                            .map_err(FlowValidationError::ReferenceObserver)?;
                        TraceValidator::with_reference_data(
                            self.schema,
                            trace.id(),
                            self.newline,
                            references,
                            observer,
                        )
                    }
                }
                None => TraceValidator::new(self.schema, trace.id(), self.newline),
            }
            .map_err(FlowValidationError::Trace)?
            .with_run_context(&context)
            .map_err(FlowValidationError::Trace)?;
            let completion = validator
                .validate_full_path(
                    path,
                    TracePassOnePorts {
                        sink: ports.sink,
                        summary: ports.summary,
                        control: &mut control,
                        audits: ports.audits,
                        collector: &mut collector,
                    },
                )
                .map_err(FlowValidationError::Trace)?;
            drop(validator);
            if completion.completion != ExecutionStop::Completed {
                return state.finish_interrupted(
                    completion.completion,
                    ports,
                    record_observer.as_deref(),
                );
            }
            let evidence = &mut state.traces[index];
            evidence.coverage = if evidence.unprojectable_records == 0 {
                TraceContextCoverage::Complete
            } else {
                TraceContextCoverage::Partial
            };
        }
        if (ports.control.is_cancelled)() {
            return state.finish_interrupted(
                ExecutionStop::Cancelled,
                ports,
                record_observer.as_deref(),
            );
        }
        (ports.control.on_event)(FlowEvent::CrossStarted);
        let coverage = state
            .traces
            .iter()
            .map(|trace| (trace.trace_id.clone(), trace.coverage))
            .collect::<HashMap<_, _>>();
        if let Some(producer) = record_observer.as_deref_mut() {
            producer
                .finish_pass_one(&state.traces)
                .map_err(FlowValidationError::ReferenceObserver)?;
        }
        // All normative historical errors are emitted in pass two, sharing the
        // existing cancellation, error budget and checked record accounting.
        if let Some(producer) = record_observer.as_deref() {
            state.cross_run_validation = producer.cross_run_summary();
        }
        let report = |e| FlowValidationError::Cross(CrossRecordValidationError::Report(e));
        let deferred = std::mem::replace(&mut state.deferred, DeferredDiagnostics::new());
        let pending = deferred.count();
        let mut deferred = deferred.read().map_err(report)?;
        for emitted in 0..pending {
            let stop = if (ports.control.is_cancelled)() {
                Some(ExecutionStop::Cancelled)
            } else if ports.summary.error_limit_reached() {
                Some(ExecutionStop::ErrorLimit)
            } else {
                None
            };
            if let Some(stop) = stop {
                if let Some(evidence) = &mut state.cross_run_validation {
                    evidence.unreported_errors = pending - emitted;
                }
                return state.finish(stop, ports);
            }
            let error = deferred
                .next()
                .map_err(FlowValidationError::ReferenceObserver)?;
            ports.sink.on_error(&error).map_err(report)?;
            ports
                .summary
                .error_emitted(&error.code)
                .map_err(FlowValidationError::Summary)?;
            if state
                .invalid
                .insert((error.trace_id.clone(), error.line_number))
            {
                ports
                    .summary
                    .invalidate_previously_valid_record()
                    .map_err(FlowValidationError::Summary)?;
            }
        }
        if ports.summary.error_limit_reached() {
            return state.finish(ExecutionStop::ErrorLimit, ports);
        }
        let error_budget = ports.summary.error_budget();
        let mut observer = FullCrossObserver {
            invalid: &mut state.invalid,
            summary: ports.summary,
            external: &mut ports.cross_observer,
            evidence: &mut state.cross,
        };
        let mut on_record =
            |count| (ports.control.on_event)(FlowEvent::CrossRecordsProcessed { count });
        let (totals, completion) = run_cross_record_rules(
            self.schema,
            &state.store,
            CrossRecordInputs {
                available_traces: &available,
                parameters,
            },
            ports.sink,
            &mut observer,
            CrossPassControl {
                history: record_observer
                    .as_deref()
                    .and_then(|o| o.historical_context()),
                error_budget,
                coverage: Some(&coverage),
                is_cancelled: ports.control.is_cancelled,
                on_record: &mut on_record,
            },
        )
        .map_err(FlowValidationError::Cross)?;
        state.totals = totals;
        state.finish(completion, ports)
    }
}

struct FlowState {
    store: InMemoryContextStore,
    invalid: HashSet<(TraceId, u64)>,
    traces: Vec<TraceCoverageEvidence>,
    record_keys: Vec<RecordKeyEvidence>,
    cross: Vec<CrossControlEvidence>,
    totals: CrossRecordPassSummary,
    deferred: DeferredDiagnostics,
    cross_run_validation: Option<CrossRunValidationSummary>,
}
impl FlowState {
    fn new(flow: &CompiledFlowSchema) -> Self {
        Self {
            store: InMemoryContextStore::new(),
            invalid: HashSet::new(),
            traces: flow
                .traces()
                .iter()
                .map(|trace| TraceCoverageEvidence {
                    trace_id: trace.id().clone(),
                    coverage: TraceContextCoverage::Unavailable,
                    records_processed: 0,
                    unprojectable_records: 0,
                })
                .collect(),
            record_keys: flow
                .traces()
                .iter()
                .map(|trace| RecordKeyEvidence {
                    trace_id: trace.id().clone(),
                    checked: 0,
                    duplicates: 0,
                    inconclusive: 0,
                })
                .collect(),
            cross: flow
                .cross_record_plan()
                .rules
                .iter()
                .map(|plan| CrossControlEvidence {
                    trace_id: flow.traces()[plan.source_trace].id().clone(),
                    rule_id: plan.rule.id.to_string(),
                    counts: CrossRecordPassSummary::default(),
                    skipped_evaluations: 0,
                    non_definitive: Vec::new(),
                })
                .collect(),
            deferred: DeferredDiagnostics::new(),
            cross_run_validation: None,
            totals: CrossRecordPassSummary::default(),
        }
    }
    fn finish_interrupted(
        mut self,
        completion: ExecutionStop,
        ports: FlowExecutionPorts<'_, '_>,
        producer: Option<&dyn FlowRecordObserver>,
    ) -> Result<FlowRunArtifacts, FlowValidationError> {
        // Pass one may stop after detecting deferred duplicates or historical
        // mismatches. Keep their evidence, but never emit pass-two diagnostics
        // during cancellation or turn them into fictitious emitted errors.
        if let Some(mut evidence) = producer.and_then(|p| p.cross_run_summary()) {
            evidence.unreported_errors = self.deferred.count();
            self.cross_run_validation = Some(evidence);
        }
        self.finish(completion, ports)
    }
    fn finish(
        mut self,
        completion: ExecutionStop,
        ports: FlowExecutionPorts<'_, '_>,
    ) -> Result<FlowRunArtifacts, FlowValidationError> {
        if completion == ExecutionStop::Cancelled {
            ports.summary.cancel();
        }
        // Account only known source records not evaluated after a controlled
        // stop or failed projection; never estimate unread rows.
        for control in &mut self.cross {
            let source = self
                .traces
                .iter()
                .find(|trace| trace.trace_id == control.trace_id)
                .ok_or(FlowValidationError::InvalidPlan)?;
            control.skipped_evaluations = source
                .records_processed
                .checked_sub(control.counts.evaluations)
                .ok_or(FlowValidationError::InvalidPlan)?;
            ports
                .summary
                .rules_skipped(control.skipped_evaluations)
                .map_err(FlowValidationError::Summary)?;
        }
        match completion {
            ExecutionStop::Cancelled => (ports.control.on_event)(FlowEvent::Cancelled),
            ExecutionStop::Completed => (ports.control.on_event)(FlowEvent::Completed),
            ExecutionStop::ErrorLimit => {} // No fake Completed/Cancelled event.
        }
        Ok(FlowRunArtifacts {
            cross_run_validation: self.cross_run_validation,
            completion,
            counters: ports.summary.counters(),
            traces: self.traces,
            record_keys: self.record_keys,
            cross: self.cross,
            cross_totals: self.totals,
        })
    }
}

/// Hand one record to its producer and keep what it defers to pass two.
fn observe(
    deferred: &mut DeferredDiagnostics,
    observer: &mut dyn FlowRecordObserver,
    trace: &CompiledRecordSchema,
    record: &RawRecord<'_>,
    key: &JoinKey,
    operands: &[super::record_validator::OperandValidity],
) -> Result<(), TechnicalError> {
    observer.on_record(trace, record, key, operands)?;
    for error in observer.take_deferred() {
        deferred.push(&error)?;
    }
    Ok(())
}
struct ProjectionCollector<'a, 'schema, 'observer> {
    flow: &'schema CompiledFlowSchema,
    trace_index: usize,
    state: &'a mut FlowState,
    keys: HashMap<JoinKey, u64>,
    record_observer: &'a mut Option<&'observer mut dyn FlowRecordObserver>,
}
impl FullRecordCollector for ProjectionCollector<'_, '_, '_> {
    fn collect(
        &mut self,
        record: RawRecord<'_>,
        local: LocalRecordValidationArtifacts,
        namespace_compatible: bool,
        operands: &[super::record_validator::OperandValidity],
        sink: &mut dyn ValidationSink,
        summary: &mut ValidationSummaryBuilder,
    ) -> Result<(), TechnicalError> {
        let trace = &self.flow.traces()[self.trace_index];
        let evidence = &mut self.state.traces[self.trace_index];
        evidence.records_processed = record.line_number;
        evidence.coverage = TraceContextCoverage::Partial; // Complete only after observed EOF.
        if !local.valid {
            self.state
                .invalid
                .insert((trace.id().clone(), record.line_number));
        }
        if summary.error_limit_reached() {
            // Stopping before key/projection does not make a full-width row
            // physically malformed. Keep that counter restricted to width.
            evidence.unprojectable_records +=
                u64::from(record.bytes.len() != trace.record_length());
            self.state.record_keys[self.trace_index].inconclusive += 1;
            return Ok(());
        }
        // A row without verified membership is not eligible for this scoped
        // store or its historical observer, even if its physical PK is readable.
        // Retain its local diagnostics/counts and expose Partial context/keys.
        if record.bytes.len() != trace.record_length() || !namespace_compatible {
            evidence.unprojectable_records += 1;
            self.state.record_keys[self.trace_index].inconclusive += 1;
            return Ok(());
        }
        let deferred_duplicate = self
            .flow
            .persistence_policy()
            .as_ref()
            .and_then(|p| p.cross_run_validation.as_ref())
            .is_some_and(|p| {
                p.traces
                    .iter()
                    .any(|t| t.trace_index == self.trace_index && t.duplicate_in_second_pass)
            });
        let view = RecordView::new(record.bytes);
        let identity = local.identity.unwrap_or_default();
        let key_evidence = &mut self.state.record_keys[self.trace_index];
        match build_join_key(&view, &trace.record_key().field_indexes, trace) {
            Ok(key) => {
                key_evidence.checked += 1;
                // The exact PK already extracted for uniqueness is borrowed;
                // the producer must finish before this row buffer is reused.
                if !deferred_duplicate && let Some(observer) = self.record_observer.as_deref_mut() {
                    observe(
                        &mut self.state.deferred,
                        observer,
                        trace,
                        &record,
                        &key,
                        operands,
                    )?;
                }
                if let Some(first) = self.keys.get(&key) {
                    key_evidence.duplicates += 1;
                    let factory = super::error_factory::ErrorFactory {
                        flow_id: &self.flow.key().flow_id,
                        schema_version: &self.flow.key().version,
                        trace_id: trace.id(),
                        encoding: self.flow.encoding(),
                    };
                    let mut error = factory.duplicate_record_key_error(
                        record.line_number,
                        &identity,
                        &trace.record_key().error_code,
                        *first,
                    );
                    let key_fields = trace.record_key().field_indexes.iter();
                    super::rule_diagnostics::name_fields(
                        &mut error.message,
                        key_fields.map(|&index| (&trace.fields()[index], None)),
                    );
                    if deferred_duplicate {
                        self.state.deferred.push(&error)?;
                        // Input byte/hash evidence remains physical; this row
                        // cannot become a second logical identity or join row.
                        return Ok(());
                    }
                    if let Some(observer) = self.record_observer.as_deref_mut() {
                        observer.duplicate_record();
                    }
                    sink.on_error(&error)?;
                    summary.error_emitted(&error.code)?;
                    if self
                        .state
                        .invalid
                        .insert((trace.id().clone(), record.line_number))
                    {
                        summary.invalidate_previously_valid_record()?;
                    }
                } else {
                    if deferred_duplicate
                        && let Some(observer) = self.record_observer.as_deref_mut()
                    {
                        observe(
                            &mut self.state.deferred,
                            observer,
                            trace,
                            &record,
                            &key,
                            operands,
                        )?;
                    }
                    self.keys.insert(key, record.line_number);
                }
            }
            Err(JoinKeyError::MissingComponent(_)) => {
                key_evidence.inconclusive += 1;
            }
            Err(error) => return Err(Box::new(error)),
        }
        if summary.error_limit_reached() {
            return Ok(());
        }
        if self
            .record_observer
            .as_deref()
            .is_some_and(|o| !o.record_eligible(trace.id(), record.line_number))
        {
            return Ok(());
        }
        // Invalid full-width records still contribute independent byte evidence.
        if trace.projection_plan().required() {
            let projected = project_record(&view, trace, identity, record.line_number)?;
            self.state.store.insert(projected)?;
        }
        Ok(())
    }
}
struct FullCrossObserver<'a, 'observer> {
    invalid: &'a mut HashSet<(TraceId, u64)>,
    summary: &'a mut ValidationSummaryBuilder,
    external: &'a mut Option<&'observer mut dyn CrossRecordEvaluationObserver>,
    evidence: &'a mut [CrossControlEvidence],
}
impl CrossRecordEvaluationObserver for FullCrossObserver<'_, '_> {
    fn on_evaluation(
        &mut self,
        trace: &TraceId,
        line: u64,
        rule: &str,
        outcome: &CrossRuleOutcome<'_>,
    ) -> Result<(), TechnicalError> {
        let entry = self
            .evidence
            .iter_mut()
            .find(|entry| &entry.trace_id == trace && entry.rule_id == rule)
            .ok_or(FlowValidationError::InvalidPlan)?;
        entry.counts = entry.counts.after(outcome)?;
        if let CrossRuleOutcome::Violated { error, .. } = outcome {
            self.summary.error_emitted(&error.code)?;
            if self.invalid.insert((trace.clone(), line)) {
                self.summary.invalidate_previously_valid_record()?;
            }
        }
        let cause = match outcome {
            CrossRuleOutcome::Unknown {
                reason,
                join_id,
                diagnostic,
            } => Some((
                NonDefinitiveCrossResult::Unknown(*reason),
                *join_id,
                *diagnostic,
            )),
            CrossRuleOutcome::NotApplicable {
                join_id,
                diagnostic,
            } => Some((
                NonDefinitiveCrossResult::NotApplicable,
                Some(*join_id),
                Some(*diagnostic),
            )),
            _ => None,
        };
        if let Some((result, join, diagnostic)) = cause {
            if let Some(cause) = entry.non_definitive.iter_mut().find(|cause| {
                cause.result == result
                    && cause.join_id.as_ref() == join
                    && cause.diagnostic.as_ref().map(|d| d.code.as_ref())
                        == diagnostic.map(|d| d.code.as_ref())
            }) {
                cause.evaluations = cause
                    .evaluations
                    .checked_add(1)
                    .ok_or(CrossRecordValidationError::CounterOverflow)?;
            } else {
                entry.non_definitive.push(CrossEvidenceCause {
                    result,
                    join_id: join.cloned(),
                    diagnostic: diagnostic.cloned(),
                    evaluations: 1,
                });
            }
        }
        match &mut self.external {
            Some(observer) => observer.on_evaluation(trace, line, rule, outcome),
            None => Ok(()),
        }
    }
}

fn prepare_flow<'b>(
    schema: &CompiledFlowSchema,
    inputs: &'b [FlowTraceInput<'b>],
    parameters: &BTreeMap<String, JoinParameterValue>,
) -> Result<Vec<(usize, &'b Path)>, FlowValidationError> {
    crate::VerifiedRunContext::new(schema, parameters.clone(), crate::ValidationMode::Full)
        .map_err(FlowValidationError::Inputs)?;
    let mut paths = HashMap::new();
    for input in inputs {
        if schema.trace(input.trace_id).is_none() {
            return Err(FlowValidationError::UnknownTrace(input.trace_id.clone()));
        }
        if paths.insert(input.trace_id, input.path).is_some() {
            return Err(FlowValidationError::DuplicateTrace(input.trace_id.clone()));
        }
        if input.path.as_os_str().is_empty() {
            return Err(FlowValidationError::EmptyPath(input.trace_id.clone()));
        }
    }
    for &index in &schema.cross_record_plan().required_traces {
        let trace = schema
            .traces()
            .get(index)
            .ok_or(FlowValidationError::InvalidPlan)?;
        if !paths.contains_key(trace.id()) {
            return Err(FlowValidationError::MissingTrace(trace.id().clone()));
        }
    }
    let available = inputs
        .iter()
        .map(|input| input.trace_id.clone())
        .collect::<Vec<_>>();
    super::projected_context::validate_cross_inputs(
        schema,
        &CrossRecordInputs {
            available_traces: &available,
            parameters,
        },
    )
    .map_err(FlowValidationError::Inputs)?;
    // Required parameters must be checked even for empty files or before cancellation.
    for join in &schema.cross_record_plan().joins {
        for &index in &join.namespace_parameters {
            let definition = schema
                .parameters()
                .get(index)
                .ok_or(FlowValidationError::InvalidPlan)?;
            let id = match definition {
                ParameterDefinition::String { id, .. }
                | ParameterDefinition::Integer { id, .. } => id,
            };
            if !parameters.contains_key(id.as_ref()) {
                return Err(FlowValidationError::Inputs(
                    RelatedContextError::MissingNamespaceParameter,
                ));
            }
        }
    }
    Ok(schema
        .traces()
        .iter()
        .enumerate()
        .filter_map(|(index, trace)| paths.get(trace.id()).map(|path| (index, *path)))
        .collect())
}

/// Same preparation used by execution, exposed for application preflight before
/// reference loading. Returned IDs are schema ordered; no input is opened.
pub fn preflight_flow_inputs(
    schema: &CompiledFlowSchema,
    inputs: &[FlowTraceInput<'_>],
    parameters: &BTreeMap<String, JoinParameterValue>,
) -> Result<Vec<TraceId>, FlowValidationError> {
    Ok(prepare_flow(schema, inputs, parameters)?
        .into_iter()
        .map(|(index, _)| schema.traces()[index].id().clone())
        .collect())
}
