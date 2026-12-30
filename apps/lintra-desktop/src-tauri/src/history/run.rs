//! Historical CAD run: inputs, worker, preview and gating (U-CAD-05,
//! G-CADUI2; contract `docs/migration/ipc-v1/HISTORY.md`).
//!
//! Decisions of the author (9 December 2026): the run has its own input
//! choice, apart from the ordinary plan (a CAD schema never becomes a plan,
//! U-CAD-03); the reference-data policy is chosen at each run. Approval
//! (U-CAD-06) publishes the reports by native export inside the core's
//! approval callback (`history/approval.rs`).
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
//!   the operator; abandon, cancel and app close cancel the preview;
//! - the archive is written only by `approve_reviewed` on the review this
//!   worker kept, after the four approval files were published; every CAS
//!   outcome is reported as the core gives it (`settle`): a generation
//!   conflict writes nothing, an ambiguous commit gets one read-only
//!   reconciliation and no automatic retry, and only a reconciliation that
//!   finds the candidate not written lets the operator decide again.
use super::{
    Candidates, Decision, DecisionReceiver, ReviewSummary,
    approval::{self, AuditSpool, Pending},
    preflight::Kind,
};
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
    /// M-FLUSSI-02 (author, 16/12): Full of the prepared Analisi plan on a
    /// historical profile, with the flow's archive and automatic commit.
    AnalysisStart {
        plan_ref: String,
    },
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
            "analysis_history_start" => {
                fields(payload, &["plan_ref"])?;
                Ok(Self::AnalysisStart {
                    plan_ref: handle(payload, "plan_ref")?,
                })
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
            Self::State | Self::AnalysisStart { .. } => None,
        }
    }
}

/// Trace IDs of a catalog schema resolved as a historical profile
/// (snapshot or cross-run), in schema order; `None` when it has none.
pub(crate) fn traces(
    raw: RawFlowSchema,
    key: &SchemaKey,
) -> Result<Option<Vec<TraceId>>, ErrorCode> {
    Ok(super::preflight::resolve(raw, key)?
        .map(|(_, resolved)| resolved.profile().trace_ids().to_vec()))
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
    /// What ended the preview: abandoned, cancelled, approved, not_approved
    /// or outcome_unknown (the last two end the job as a technical failure).
    decision: Option<&'static str>,
    /// The last approval attempt (U-CAD-06), as `settle` reports it.
    approval: Option<Value>,
    /// Report and audit of the candidate awaiting a decision, for the
    /// native part of `history_candidate_approve`.
    pending: Option<Arc<Pending>>,
    /// The plan that request prepared, taken by the worker with `Approve`.
    plan: Option<approval::Plan>,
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
    /// The CAD quarter its origins and consent belong to; `None` for a
    /// cross-run run, which has neither (U-NORM-04).
    period: Option<(u16, u8)>,
    absent: Vec<TraceId>,
    facts: Arc<Mutex<Facts>>,
}
impl Current {
    /// Report and audit of the candidate awaiting a decision.
    pub(crate) fn pending(&self) -> Result<Arc<Pending>, ErrorCode> {
        self.facts
            .lock()
            .map_err(|_| ErrorCode::TechnicalFailure)?
            .pending
            .clone()
            .ok_or(ErrorCode::InvalidState)
    }
    /// Hands the worker the plan of the approval about to be requested, or
    /// withdraws it (`None`) when the request did not reach the worker.
    pub(crate) fn offer(&self, plan: Option<approval::Plan>) -> Result<(), ErrorCode> {
        self.facts
            .lock()
            .map_err(|_| ErrorCode::TechnicalFailure)?
            .plan = plan;
        Ok(())
    }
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
        match (missing, self.period) {
            (Some(missing), Some(period)) if current_archive => origins.publish(
                &self.archive_ref,
                &self.scope,
                period,
                missing,
                self.absent.clone(),
            ),
            _ => Ok(()),
        }
    }
    pub(crate) fn archive_ref(&self) -> &str {
        &self.archive_ref
    }
    /// The worker settles the approval and the decision before its job is
    /// joined: until the terminal is known the run still reports neither, so
    /// every answer is a state of HISTORY.md (T-UR-125). A commit found not
    /// written is the one attempt an open run shows: the operator decides
    /// again.
    pub(crate) fn dto(&self) -> Result<Value, ErrorCode> {
        let facts = self.facts.lock().map_err(|_| ErrorCode::TechnicalFailure)?;
        let ended = self.terminal.is_some();
        let decision = facts.decision.filter(|_| ended);
        let approval = facts
            .approval
            .as_ref()
            .filter(|a| ended || a["resolution"] == "not_published");
        let phase = match (&self.terminal, facts.awaiting) {
            (Some(_), _) => "finished",
            (None, true) => "awaiting_decision",
            (None, false) => "running",
        };
        Ok(
            json!({"schemaVersion":1,"run":self.run.dto(),"archive_ref":self.archive_ref,
            "phase":phase,"rejection":facts.rejection,"outcome":facts.outcome,
            "decision":decision,"approval":approval,"terminal":self.terminal}),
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
    /// Snapshot (CAD) or cross-run (SIOC), as the preflight bound it.
    pub(crate) kind: super::preflight::Kind,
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
    /// Canonical archive folder, never an approval destination.
    pub(crate) archive: PathBuf,
    /// M-FLUSSI-02 (author, 16/12): a Full run started from Analisi commits
    /// by itself when the core offers a preview; `None` for Storico, where
    /// the operator decides.
    pub(crate) automatic: Option<Automatic>,
}

/// Where an automatic commit publishes its approval files, and the files
/// they may never replace.
pub(crate) struct Automatic {
    /// New folder in the account's `storico/approvazioni` (created by
    /// `approval::automatic`, never an existing one).
    pub(crate) folder: PathBuf,
    pub(crate) secrets: Vec<ProtectedInput>,
}
impl Launch {
    /// The worker body and the state `history_run_state` reads.
    pub(crate) fn work(
        self,
        archive_ref: &str,
        scope: String,
        period: Option<(u16, u8)>,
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

/// Core rejections after the start that the operator can act on.
fn run_reason(error: &HistoricalValidationError) -> Option<&'static str> {
    match error {
        HistoricalValidationError::Persistence(PersistenceError::GenerationConflict { .. })
        | HistoricalValidationError::Approval(SessionApprovalError::Persistence(
            PersistenceError::GenerationConflict { .. },
        )) => Some("generation_conflict"),
        // The submission ID already names an approved, different source
        // (its creation time included): the core's immutable session.
        HistoricalValidationError::Approval(SessionApprovalError::Rejected(
            SessionRejection::ApprovedSessionImmutable,
        )) => Some("submission_already_approved"),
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
        "cross_run":full.and_then(|f| f.cross_run_validation.as_ref()).map(cross_run_dto),
        "traces":traces,"candidate":candidate})
}

/// The core's cross-run counts of a SIOC or HOSPICE run (U-NORM-04), as the summary
/// reports them: counts only, never a key or a record. Counters as decimal
/// strings, as every u64 of the contract.
fn cross_run_dto(c: &CrossRunValidationSummary) -> Value {
    let traces: Vec<Value> = c
        .traces
        .iter()
        .map(|t| {
            json!({"schemaVersion":1,"trace_id":t.trace_id.0,
                "baseline_revision":t.baseline_revision.map(|r| r.value().to_string()),
                "carry_forward_identical":t.carry_forward_identical.to_string(),
                "new_records":t.new_records.to_string(),
                "historical_key_content_mismatch":t.historical_key_content_mismatch.to_string(),
                "reused_records":t.reused_records.to_string(),
                "missing_previous_records":t.missing_previous_records.to_string(),
                "indeterminate":t.indeterminate,"unknown_reason":t.unknown_reason})
        })
        .collect();
    json!({"schemaVersion":1,
        "base_generation":c.namespace_generation.map(|r| r.value().to_string()),
        "reporting_year":c.reporting_year.to_string(),
        "reporting_month":c.reporting_month.map(|m| m.to_string()),
        "reporting_quarter":c.reporting_quarter.map(|q| q.to_string()),
        "initial_baseline":c.initial_baseline,
        "unreported_errors":c.unreported_errors.to_string(),"traces":traces})
}

/// Waits for the operator's decision, still honouring cancel and app close
/// (`None`).
fn decision(decisions: &DecisionReceiver, token: &CancellationToken) -> Option<Decision> {
    loop {
        if token.is_cancelled() {
            return None;
        }
        match decisions.receiver.recv_timeout(Duration::from_millis(50)) {
            Ok(decision) => return Some(decision),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return None,
        }
    }
}

/// After an approval attempt: the preview is closed with this decision, or
/// it awaits a new explicit one.
#[derive(Debug, PartialEq, Eq)]
enum Next {
    End(&'static str),
    Again,
}

/// What an approval attempt means, exactly as the core reported it. No
/// rollback is claimed and nothing is retried: an ambiguous commit gets one
/// read-only reconciliation (`resolve`), and only `NotPublished` reopens the
/// decision (author, 9/12), never automatically.
fn settle(
    result: Result<CommitReceipt, SessionApprovalError>,
    resolve: impl FnOnce() -> Result<CommitResolution, SessionApprovalError>,
) -> (
    &'static str,
    Option<SnapshotRevision>,
    Option<&'static str>,
    Next,
) {
    match result {
        Ok(receipt) => (
            "committed",
            Some(receipt.revision()),
            None,
            Next::End("approved"),
        ),
        Err(SessionApprovalError::Cancelled) => ("cancelled", None, None, Next::End("cancelled")),
        // The callback refused: not every file was published, no transaction.
        Err(SessionApprovalError::Report(_)) => {
            ("publication_failed", None, None, Next::End("not_approved"))
        }
        Err(SessionApprovalError::Persistence(PersistenceError::GenerationConflict { .. })) => {
            ("generation_conflict", None, None, Next::End("not_approved"))
        }
        Err(SessionApprovalError::Persistence(PersistenceError::CommitOutcomeUnknown {
            ..
        })) => {
            let unknown = "commit_outcome_unknown";
            match resolve() {
                Ok(CommitResolution::Published(receipt)) => (
                    unknown,
                    Some(receipt.revision()),
                    Some("published"),
                    Next::End("outcome_unknown"),
                ),
                Ok(CommitResolution::NotPublished) => {
                    (unknown, None, Some("not_published"), Next::Again)
                }
                Ok(CommitResolution::ConflictingSubmission) => (
                    unknown,
                    None,
                    Some("conflicting_submission"),
                    Next::End("outcome_unknown"),
                ),
                Err(_) => (
                    unknown,
                    None,
                    Some("unavailable"),
                    Next::End("outcome_unknown"),
                ),
            }
        }
        Err(_) => ("technical_failure", None, None, Next::End("not_approved")),
    }
}

/// One approval of the kept review: the four files are published inside the
/// core's callback, then the CAS commit. Returns what comes next.
fn approve(
    preview: &mut HistoricalValidationPreview<'_>,
    plan: approval::Plan,
    pending: &Pending,
    facts: &Mutex<Facts>,
    token: &CancellationToken,
) -> Result<Next, ErrorCode> {
    let review = preview.review();
    let mut publication = None;
    let result = preview.approve_reviewed(&review, token, |_, _, _| {
        let done = approval::publish(plan, pending, token);
        let complete = done.complete;
        publication = Some(done);
        if complete {
            Ok(())
        } else {
            Err(ReportError::PreviousFailure)
        }
    });
    let (outcome, revision, resolution, next) = settle(result, || preview.resolve_outcome());
    facts
        .lock()
        .map_err(|_| ErrorCode::TechnicalFailure)?
        .approval = Some(json!({"schemaVersion":1,"outcome":outcome,
            "revision":revision.map(|r| r.value().to_string()),"resolution":resolution,
            "files":publication.as_ref().map(approval::Publication::dto)}));
    Ok(next)
}

/// The automatic commit of a preview (author, 16/12): the review the core
/// produced is approved once, through the same `approve_reviewed`, report
/// publication, CAS and `settle` as an operator's approval, without a
/// dialog. Nothing is retried: a commit the reconciliation found not written
/// ends as not approved, never as a new attempt. The job ends as the manual
/// path's (`terminal`, Codex R1-02): a commit closes it as the validation,
/// a commit that did not happen or stays uncertain as a technical failure,
/// with its reason in `approval`.
fn commit_automatically(
    preview: &mut HistoricalValidationPreview<'_>,
    automatic: &Automatic,
    facts: &Mutex<Facts>,
    pending: &Arc<Pending>,
    token: &CancellationToken,
) -> Result<(), ErrorCode> {
    let lock = || facts.lock().map_err(|_| ErrorCode::TechnicalFailure);
    let ended = match approval::automatic(pending, &automatic.folder, &automatic.secrets)? {
        approval::Prepared::Ready(plan) => match approve(preview, *plan, pending, facts, token)? {
            Next::End(ended) => ended,
            Next::Again => "not_approved",
        },
        approval::Prepared::NotRequested(reason) => {
            lock()?.approval = Some(json!({"schemaVersion":1,"outcome":reason,
                "revision":null,"resolution":null,"files":null}));
            "not_approved"
        }
    };
    if preview.state() == Some(SessionState::Validated) {
        preview.cancel().map_err(|_| ErrorCode::TechnicalFailure)?;
    }
    lock()?.decision = Some(ended);
    terminal(ended)
}

/// Publishes the candidate and follows the operator until the preview is
/// closed: abandon, cancel, an approval outcome; a commit the core found not
/// written publishes the candidate again for a new explicit decision.
fn review(
    preview: &mut HistoricalValidationPreview<'_>,
    launch: &Launch,
    facts: &Mutex<Facts>,
    pending: &Arc<Pending>,
    token: &CancellationToken,
) -> Result<(), ErrorCode> {
    let lock = || facts.lock().map_err(|_| ErrorCode::TechnicalFailure);
    let ended = loop {
        let summary = ReviewSummary::of(&preview.review());
        let (_, decisions) = launch
            .candidates
            .lock()
            .map_err(|_| ErrorCode::TechnicalFailure)?
            .publish(&launch.instance, summary, preview.state())?;
        // A replay of an approved submission accepts no decision.
        let Some(decisions) = decisions else {
            return Ok(());
        };
        {
            let mut facts = lock()?;
            facts.awaiting = true;
            facts.pending = Some(pending.clone());
        }
        let received = decision(&decisions, token);
        let plan = {
            let mut facts = lock()?;
            facts.pending = None;
            facts.plan.take()
        };
        match (received, plan) {
            (None, _) => break "cancelled",
            (Some(Decision::Abandon), _) => break "abandoned",
            // The request handler offers the plan before sending `Approve`.
            (Some(Decision::Approve), None) => return Err(ErrorCode::TechnicalFailure),
            (Some(Decision::Approve), Some(plan)) => {
                match approve(preview, plan, pending, facts, token)? {
                    Next::End(ended) => break ended,
                    Next::Again => {}
                }
            }
        }
    };
    if preview.state() == Some(SessionState::Validated) {
        preview.cancel().map_err(|_| ErrorCode::TechnicalFailure)?;
    }
    lock()?.decision = Some(ended);
    terminal(ended)
}

/// How a closed preview ends its job. As the CLI (exit 1) and U-CAD-01 D-3:
/// an approval that did not commit, or whose commit stays uncertain after
/// the reconciliation, ends the run as a technical failure; its facts stay
/// in `approval` (Codex U-CAD-06 R1-03). Approved, abandoned and cancelled
/// previews end as the validation they are.
fn terminal(decision: &str) -> Result<(), ErrorCode> {
    match decision {
        "not_approved" | "outcome_unknown" => Err(ErrorCode::TechnicalFailure),
        _ => Ok(()),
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
    let resolved = match launch.kind {
        Kind::Snapshot => registry.resolve_historical_snapshot(&intent.request.schema_key),
        Kind::CrossRun => registry.resolve_historical_validation(&intent.request.schema_key),
    }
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
    let request = HistoricalValidationRequest {
        validation: intent.request.clone(),
        parameters: launch.parameters.clone(),
        submission_id: launch.submission_id.clone(),
    };
    let mut missing = Vec::new();
    let mut audit = AuditSpool::create(spool_root, "historical_preview")?;
    let mut cancelled = false;
    let result = jobs::run_to_report(
        intent.clone(),
        resolved.schema().clone(),
        resolved.schema_hash(),
        &captured,
        spool_root,
        |sink| {
            match launch.kind {
                // CAD: C1 origins and PROCEED consent (U-CAD-04).
                Kind::Snapshot => service.validate_snapshot_with_missing_origins(
                    HistoricalSnapshotValidationRequest {
                        validation: request,
                        proceed_consent: launch.consent.clone(),
                        origins: launch.origins.clone(),
                    },
                    sink,
                    &mut audit,
                    observer,
                    token,
                    &mut missing,
                ),
                // SIOC: the normative cross-run producer; no origin, no
                // consent (every trace is required, U-NORM-04).
                Kind::CrossRun => service.validate(request, sink, &mut audit, observer, token),
            }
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
        Err(_) if cancelled => return Ok(Completion::Cancelled),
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
            // As the CLI: no audit summary, no preview.
            if !audit.completed() {
                return Err(failed(None));
            }
            let audit = audit.seal()?.ok_or(ErrorCode::TechnicalFailure)?;
            // A preview is a completed run: its report was published.
            let report = report.clone().ok_or(ErrorCode::TechnicalFailure)?;
            let pending = Arc::new(Pending {
                report,
                audit: Arc::new(audit),
                archive: launch.archive.clone(),
            });
            match &launch.automatic {
                Some(automatic) => {
                    commit_automatically(&mut preview, automatic, facts, &pending, token)?
                }
                None => review(&mut preview, launch, facts, &pending, token)?,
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
