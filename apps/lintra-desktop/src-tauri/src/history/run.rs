//! Historical CAD run: inputs, worker, preview and gating (U-CAD-05,
//! G-CADUI2; contract `docs/migration/ipc-v1/HISTORY.md`).
//!
//! Decisions of the author (9 December 2026): the run has its own input
//! choice, apart from the ordinary plan (a CAD schema never becomes a plan,
//! U-CAD-03); the reference-data policy is chosen at each run; no approval
//! before U-CAD-06.
//!
//! The worker runs `validate_snapshot_with_missing_origins` on the archive
//! the preflight verified and owns the preview for its whole life
//! (U-CAD-01 D-3). Gating is the core's: only `Preview` is a candidate.
//! `ValidationOnly` (Unknown, Partial, PROCEED, incomplete evidence) is shown
//! with its facts and is never offered for approval; the adapter computes no
//! completeness of its own.
//!
//! Invariants:
//! - inputs come from native dialogs opened by Rust; a file loaded as key is
//!   never an input (`Configuration::history_run`), and no path, record value
//!   or correlation value crosses the IPC;
//! - the run occupies the single validation slot of the instance (`Jobs`),
//!   with its D09 gate, progress, cancellation and report; it is active until
//!   that job is terminal, whether or not the worker reached the historical
//!   body (a cancel before it ends the job too), and key and archive cannot
//!   change while it is active;
//! - a `Validated` preview is published in the candidate slot and waits for
//!   the operator; abandon, cancel and app close cancel the preview. An
//!   approval request writes nothing until U-CAD-06 wires `approve_reviewed`;
//! - the archive is never written here.
use super::{Candidates, Decision, DecisionReceiver, ReviewSummary};
use crate::{
    configuration::{PreparedIntent, fields, handle, parameter_value, preview_dto},
    ipc::{self, ErrorCode},
    jobs::{self, Completion, Work, WorkerResult},
};
use lintra::*;
use serde_json::{Map, Value, json};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{Arc, Mutex, mpsc::RecvTimeoutError},
    time::Duration,
};

/// Longest submission or trace ID accepted on the wire; the core applies its
/// own rules (no surrounding space, no control character).
const MAX_TEXT: usize = 128;
/// Most namespace values in one start; profiles declare a handful.
const MAX_VALUES: usize = 32;

fn text(payload: &Map<String, Value>, name: &str) -> Result<String, ErrorCode> {
    payload
        .get(name)
        .and_then(Value::as_str)
        .filter(|t| !t.is_empty() && t.len() <= MAX_TEXT && !t.chars().any(char::is_control))
        .map(str::to_owned)
        .ok_or(ErrorCode::InvalidMessage)
}

pub(crate) enum RunRequest {
    Traces {
        schema_ref: String,
    },
    ChooseInput {
        schema_ref: String,
        trace_id: String,
    },
    Start {
        schema_ref: String,
        archive_ref: String,
        submission_id: String,
        values: BTreeMap<String, JoinParameterValue>,
        policy: DatasetPreparationPolicy,
    },
    State,
}
impl RunRequest {
    /// Exact, versioned DTOs, decoded before any state access.
    pub(crate) fn decode(operation: &str, payload: &Map<String, Value>) -> Result<Self, ErrorCode> {
        ipc::version(payload)?;
        match operation {
            "history_run_traces" => {
                fields(payload, &["schema_ref"])?;
                Ok(Self::Traces {
                    schema_ref: handle(payload, "schema_ref")?,
                })
            }
            "history_input_choose" => {
                fields(payload, &["schema_ref", "trace_id"])?;
                Ok(Self::ChooseInput {
                    schema_ref: handle(payload, "schema_ref")?,
                    trace_id: text(payload, "trace_id")?,
                })
            }
            "history_run_start" => {
                fields(
                    payload,
                    &[
                        "schema_ref",
                        "archive_ref",
                        "submission_id",
                        "values",
                        "reference_policy",
                    ],
                )?;
                let list = payload["values"]
                    .as_array()
                    .filter(|l| l.len() <= MAX_VALUES)
                    .ok_or(ErrorCode::InvalidMessage)?;
                let mut values = BTreeMap::new();
                for entry in list {
                    let entry = entry.as_object().ok_or(ErrorCode::InvalidMessage)?;
                    ipc::version(entry)?;
                    fields(entry, &["parameter_id", "value"])?;
                    let id = text(entry, "parameter_id")?;
                    if values
                        .insert(id, parameter_value(&entry["value"])?)
                        .is_some()
                    {
                        return Err(ErrorCode::InvalidMessage);
                    }
                }
                Ok(Self::Start {
                    schema_ref: handle(payload, "schema_ref")?,
                    archive_ref: super::hex32(&payload["archive_ref"])?,
                    submission_id: text(payload, "submission_id")?,
                    values,
                    policy: match payload["reference_policy"].as_str() {
                        Some("strict") => DatasetPreparationPolicy::Strict,
                        Some("continue_with_available_evidence") => {
                            DatasetPreparationPolicy::ContinueWithAvailableEvidence
                        }
                        _ => return Err(ErrorCode::InvalidMessage),
                    },
                })
            }
            "history_run_state" => {
                fields(payload, &[])?;
                Ok(Self::State)
            }
            _ => Err(ErrorCode::UnknownOperation),
        }
    }
    /// The catalog schema the request names, if any.
    pub(crate) fn schema_ref(&self) -> Option<&str> {
        match self {
            Self::Traces { schema_ref }
            | Self::ChooseInput { schema_ref, .. }
            | Self::Start { schema_ref, .. } => Some(schema_ref),
            Self::State => None,
        }
    }
}

/// Trace IDs of a catalog schema resolved as a historical snapshot, in
/// schema order; `None` when it has no historical profile.
pub(crate) fn traces(
    raw: RawFlowSchema,
    key: &SchemaKey,
) -> Result<Option<Vec<TraceId>>, ErrorCode> {
    Ok(super::preflight::registry(raw)?
        .resolve_historical_snapshot(key)
        .ok()
        .map(|resolved| resolved.profile().trace_ids().to_vec()))
}

/// The files chosen for one catalog schema; another schema starts empty.
#[derive(Default)]
pub(crate) struct Inputs {
    schema_ref: String,
    chosen: BTreeMap<String, (PathBuf, InputPreview)>,
}
impl Inputs {
    /// Inputs of `schema_ref`, dropping those of any other schema.
    pub(crate) fn of(
        &mut self,
        schema_ref: &str,
    ) -> &mut BTreeMap<String, (PathBuf, InputPreview)> {
        if self.schema_ref != schema_ref {
            self.schema_ref = schema_ref.to_owned();
            self.chosen.clear();
        }
        &mut self.chosen
    }
    /// Every chosen path, for the key exclusion of U-CAD-03.
    pub(crate) fn paths(&self) -> impl Iterator<Item = &PathBuf> {
        self.chosen.values().map(|(path, _)| path)
    }
    pub(crate) fn dto(&mut self, schema_ref: &str, traces: Option<Vec<TraceId>>) -> Value {
        let Some(traces) = traces else {
            return json!({"schemaVersion":1,"schema_ref":schema_ref,"traces":null,
                "rejection":"not_historical"});
        };
        let chosen = self.of(schema_ref);
        let traces: Vec<Value> = traces
            .iter()
            .map(|id| {
                json!({"schemaVersion":1,"trace_id":id.0,
                    "input":chosen.get(&id.0).map(|(_, preview)| preview_dto(preview))})
            })
            .collect();
        json!({"schemaVersion":1,"schema_ref":schema_ref,"traces":traces,"rejection":null})
    }
}

/// What the worker reports, read by `history_run_state`.
#[derive(Default)]
pub(crate) struct Facts {
    awaiting: bool,
    /// Evaluation facts, once the input was evaluated.
    outcome: Option<Value>,
    /// What ended the preview: abandoned, cancelled, approval_unavailable.
    decision: Option<&'static str>,
    /// A core rejection after the start (the job ends technical).
    rejection: Option<&'static str>,
    /// Missing origins and absent traces, to publish into `Origins`.
    publication: Option<Vec<MissingHistoricalOrigin>>,
}

/// The current historical run of the instance.
pub(crate) struct Current {
    run: jobs::RunRef,
    /// Terminal outcome of its job, as `validation_state` reports it, kept
    /// once seen: the job may be replaced by a later run.
    terminal: Option<Value>,
    archive_ref: String,
    scope: String,
    period: (u16, u8),
    absent: Vec<TraceId>,
    facts: Arc<Mutex<Facts>>,
}
impl Current {
    /// Active until its job is terminal (`observe`).
    pub(crate) fn active(&self) -> bool {
        self.terminal.is_none()
    }
    /// Records the terminal of the run's job once `Jobs` has joined it.
    pub(crate) fn observe(&mut self, jobs: &mut jobs::Jobs) {
        if self.terminal.is_none() {
            self.terminal = jobs.terminal(&self.run);
        }
    }
    /// Moves what the run left open into `origins`, once, while the archive
    /// it ran on is still the verified one.
    pub(crate) fn publish(
        &self,
        origins: &mut super::origins::Origins,
        current_archive: bool,
    ) -> Result<(), ErrorCode> {
        let missing = self
            .facts
            .lock()
            .map_err(|_| ErrorCode::TechnicalFailure)?
            .publication
            .take();
        match missing {
            Some(missing) if current_archive => origins.publish(
                &self.archive_ref,
                &self.scope,
                self.period,
                missing,
                self.absent.clone(),
            ),
            _ => Ok(()),
        }
    }
    pub(crate) fn archive_ref(&self) -> &str {
        &self.archive_ref
    }
    pub(crate) fn dto(&self) -> Result<Value, ErrorCode> {
        let facts = self.facts.lock().map_err(|_| ErrorCode::TechnicalFailure)?;
        let phase = match (&self.terminal, facts.awaiting) {
            (Some(_), _) => "finished",
            (None, true) => "awaiting_decision",
            (None, false) => "running",
        };
        Ok(
            json!({"schemaVersion":1,"run":self.run.dto(),"archive_ref":self.archive_ref,
            "phase":phase,"rejection":facts.rejection,"outcome":facts.outcome,
            "decision":facts.decision,"terminal":self.terminal}),
        )
    }
}

/// Scope of origins and consent: the schema and the namespace values the
/// core bound, in key order. Equal scopes name the same namespace and period.
pub(crate) fn scope(key: &SchemaKey, parameters: &BTreeMap<String, NamespaceValue>) -> String {
    let values: BTreeMap<&str, String> = parameters
        .iter()
        .map(|(id, value)| {
            let value = match value {
                NamespaceValue::String(v) => format!("s:{v}"),
                NamespaceValue::Integer(v) => format!("i:{v}"),
            };
            (id.as_str(), value)
        })
        .collect();
    json!({"flow":key.flow_id.0,"version":key.version.0,"values":values}).to_string()
}

/// Everything the worker needs, taken on the IPC thread at start.
pub(crate) struct Launch {
    pub(crate) intent: Arc<PreparedIntent>,
    pub(crate) repository: Arc<SQLitePersistenceAdapter>,
    pub(crate) references: Arc<dyn ReferenceDataPreparer>,
    pub(crate) policy: DatasetPreparationPolicy,
    pub(crate) parameters: BTreeMap<String, NamespaceValue>,
    pub(crate) submission_id: String,
    pub(crate) origins: Vec<HistoricalOriginAttestation>,
    pub(crate) consent: Option<MissingTraceProceedConsent>,
    pub(crate) instance: String,
    pub(crate) candidates: Arc<Mutex<Candidates>>,
}
impl Launch {
    /// The worker body and the state `history_run_state` reads.
    pub(crate) fn work(
        self,
        archive_ref: &str,
        scope: String,
        period: (u16, u8),
        absent: Vec<TraceId>,
    ) -> (Work, impl FnOnce(jobs::RunRef) -> Current) {
        let facts = Arc::new(Mutex::new(Facts::default()));
        let shared = facts.clone();
        let absent_traces = absent.clone();
        let work: Work = Box::new(move |observer, token, root, accepted| {
            let result = execute(
                &self,
                &shared,
                &absent_traces,
                observer,
                token,
                root,
                accepted,
            );
            if let Ok(mut facts) = shared.lock() {
                facts.awaiting = false;
            }
            result
        });
        let archive_ref = archive_ref.to_owned();
        (work, move |run| Current {
            run,
            terminal: None,
            archive_ref,
            scope,
            period,
            absent,
            facts,
        })
    }
}

fn scope_traces(intent: &PreparedIntent) -> Vec<TraceId> {
    match &intent.request.scope {
        ValidationScope::Flow(flow) => flow.traces.iter().map(|t| t.trace_id.clone()).collect(),
        ValidationScope::Trace(t) => vec![t.trace_id.clone()],
    }
}

/// The CLI declares a preview failed when the audit summary never reached
/// its sink (`src/cli/historical.rs`); the adapter does the same. The diffs
/// themselves are reports published with the approval (U-CAD-06).
#[derive(Default)]
struct AuditSeen(bool);
impl HistoricalAuditSink for AuditSeen {
    fn on_diff(&mut self, _: &HistoricalDiff) -> Result<(), ReportError> {
        Ok(())
    }
    fn on_summary(&mut self, _: &HistoricalAuditSummary) -> Result<(), ReportError> {
        self.0 = true;
        Ok(())
    }
}

/// Core rejections after the start that the operator can act on.
fn run_reason(error: &HistoricalValidationError) -> Option<&'static str> {
    match error {
        HistoricalValidationError::Persistence(PersistenceError::GenerationConflict { .. })
        | HistoricalValidationError::Approval(SessionApprovalError::Persistence(
            PersistenceError::GenerationConflict { .. },
        )) => Some("generation_conflict"),
        error => super::preflight::preflight_reason(error).ok(),
    }
}

/// Facts of an evaluated run, all read from what the core returned.
fn outcome_dto(
    outcome: &HistoricalValidationOutcome<'_>,
    traces: &[TraceId],
    absent: &[TraceId],
    missing: usize,
) -> Value {
    let (run, candidate) = match outcome {
        HistoricalValidationOutcome::ValidationOnly(run) => (&**run, Value::Null),
        HistoricalValidationOutcome::Preview(preview) => {
            let counts = &preview.audit().counts;
            let origins: Vec<Value> = preview
                .history_origins()
                .iter()
                .map(|o| {
                    json!({"schemaVersion":1,"year":o.year,"quarter":o.quarter,
                        "reference":o.reference,"responsible":o.responsible,
                        "evidence_sha256":o.evidence_sha256.to_string(),"recorded_at":o.recorded_at})
                })
                .collect();
            let state = match preview.state() {
                Some(SessionState::ApprovedImmutable) => "already_committed",
                _ => "validated",
            };
            (
                preview.outcome(),
                json!({"schemaVersion":1,"state":state,
                    "audit":{"schemaVersion":1,"inserted":counts.inserted.to_string(),
                        "updated":counts.updated.to_string(),"disappeared":counts.disappeared.to_string(),
                        "reactivated":counts.reactivated.to_string(),"unchanged":counts.unchanged.to_string()},
                    "origins":origins}),
            )
        }
    };
    let summary = &run.summary;
    let full = summary.full_validation.as_ref();
    let total = |pick: fn(&CrossControlSummary) -> u64| {
        full.map_or(0u64, |f| {
            f.controls.iter().map(pick).fold(0, u64::saturating_add)
        })
    };
    let mut all: Vec<&TraceId> = traces.iter().chain(absent).collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    let traces: Vec<Value> = all
        .into_iter()
        .map(|id| {
            let records = full
                .and_then(|f| f.traces.iter().find(|t| &t.trace_id == id))
                .map(|t| t.records_processed.to_string());
            let present = !absent.contains(id);
            json!({"schemaVersion":1,"trace_id":id.0,
                "presence":if present {"present"} else {"absent"},
                "records":if present {records} else {None}})
        })
        .collect();
    json!({"schemaVersion":1,
        "approvable":matches!(outcome, HistoricalValidationOutcome::Preview(_)),
        "status":run.status,"completeness":summary.completeness(),"truncated":summary.truncated,
        "non_definitive":full.is_some_and(|f| f.has_non_definitive_evaluations()),
        "unknown_evaluations":total(|c| c.unknown).to_string(),
        "skipped_evaluations":total(|c| c.skipped).to_string(),
        "reference_completeness":summary.reference_validation.as_ref().map(|r| r.completeness),
        "missing_origins":missing.to_string(),
        "traces":traces,"candidate":candidate})
}

/// Waits for the operator's decision, still honouring cancel and app close.
fn decision(decisions: &DecisionReceiver, token: &CancellationToken) -> &'static str {
    loop {
        if token.is_cancelled() {
            return "cancelled";
        }
        match decisions.receiver.recv_timeout(Duration::from_millis(50)) {
            Ok(Decision::Abandon) => return "abandoned",
            // shortcut: no approval before U-CAD-06 (author, 9/12); the
            // request writes nothing and the preview is cancelled. U-CAD-06
            // replaces this arm with `approve_reviewed` on the kept review.
            Ok(Decision::Approve) => return "approval_unavailable",
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return "cancelled",
        }
    }
}

fn execute(
    launch: &Launch,
    facts: &Mutex<Facts>,
    absent: &[TraceId],
    observer: &mut dyn ProgressObserver,
    token: &CancellationToken,
    spool_root: Option<&std::path::Path>,
    accepted: Option<&AcceptedResourcePreflight>,
) -> WorkerResult {
    let failed = |reason: Option<&'static str>| {
        if let Ok(mut facts) = facts.lock() {
            facts.rejection = reason;
        }
        ErrorCode::TechnicalFailure
    };
    let intent = &launch.intent;
    let registry = jobs::registry(intent)?;
    let resolved = registry
        .resolve_historical_snapshot(&intent.request.schema_key)
        .map_err(|_| ErrorCode::TechnicalFailure)?;
    let (references, captured) = jobs::capturing(launch.references.clone());
    let validation =
        ValidationService::new(registry).with_reference_data(references, launch.policy);
    // D09, as `execute_in`: the accepted preflight must still describe these
    // exact files and request (resolved on the historical path) right before
    // the validator opens them.
    if let Some(accepted) = accepted {
        match accepted.verify_unchanged(&validation, &intent.request, token) {
            Ok(()) => {}
            Err(ResourcePreflightError::Cancelled) => return Ok(Completion::NotStarted),
            Err(_) => return Err(ErrorCode::TechnicalFailure),
        }
    }
    let repository = &*launch.repository;
    let service = HistoricalValidationService::new(&validation, repository, repository.protector());
    let request = HistoricalSnapshotValidationRequest {
        validation: HistoricalValidationRequest {
            validation: intent.request.clone(),
            parameters: launch.parameters.clone(),
            submission_id: launch.submission_id.clone(),
        },
        proceed_consent: launch.consent.clone(),
        origins: launch.origins.clone(),
    };
    let mut missing = Vec::new();
    let mut audit = AuditSeen::default();
    let mut cancelled = false;
    let result = jobs::run_to_report(
        intent.clone(),
        resolved.schema().clone(),
        resolved.schema_hash(),
        &captured,
        spool_root,
        |sink| {
            service
                .validate_snapshot_with_missing_origins(
                    request,
                    sink,
                    &mut audit,
                    observer,
                    token,
                    &mut missing,
                )
                .map_err(|error| {
                    cancelled = matches!(error, HistoricalValidationError::Cancelled);
                    failed(run_reason(&error))
                })
        },
        |outcome| match outcome {
            HistoricalValidationOutcome::Preview(preview) => preview.outcome(),
            HistoricalValidationOutcome::ValidationOnly(run) => run,
        },
    );
    let (outcome, report) = match result {
        Ok(done) => done,
        Err(_) if cancelled => return Ok(Completion::NotStarted),
        Err(code) => return Err(code),
    };
    let dto = outcome_dto(
        &outcome,
        &scope_traces(&launch.intent),
        absent,
        missing.len(),
    );
    {
        let mut facts = facts.lock().map_err(|_| ErrorCode::TechnicalFailure)?;
        facts.outcome = Some(dto);
        facts.publication = Some(missing);
    }
    let run = match outcome {
        HistoricalValidationOutcome::ValidationOnly(run) => *run,
        HistoricalValidationOutcome::Preview(mut preview) => {
            if !audit.0 {
                return Err(failed(None));
            }
            let summary = ReviewSummary::of(&preview.review());
            let (_, decisions) = launch
                .candidates
                .lock()
                .map_err(|_| ErrorCode::TechnicalFailure)?
                .publish(&launch.instance, summary, preview.state())?;
            if let Some(decisions) = decisions {
                facts
                    .lock()
                    .map_err(|_| ErrorCode::TechnicalFailure)?
                    .awaiting = true;
                let ended = decision(&decisions, token);
                preview.cancel().map_err(|_| ErrorCode::TechnicalFailure)?;
                facts
                    .lock()
                    .map_err(|_| ErrorCode::TechnicalFailure)?
                    .decision = Some(ended);
            }
            preview.outcome().clone()
        }
    };
    Ok(Completion::Validation {
        outcome: Box::new(run),
        report,
    })
}

#[cfg(test)]
mod tests;
