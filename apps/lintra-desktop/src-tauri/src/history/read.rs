//! Read-only consultation of the committed history (U-CAD-07, G-CADUI2;
//! contract `docs/migration/ipc-v1/HISTORY.md`).
//!
//! Decisions of the author (9 December 2026):
//! - the diff of a committed revision is the core's audit of that revision
//!   against the history before it (`HistoricalAuditService::prepare_committed`),
//!   so it is the very audit its approval produced. The renderer receives
//!   counts and baselines only; the rows are exported through a native save
//!   dialog, under the destination rules of the approval audit (U-CAD-06);
//! - provenance is read per revision; a record is looked up by its key,
//!   whose components are typed in a native dialog opened by Rust. The
//!   renderer sends a trace and never sees a key value;
//! - every read goes through the archive verified with its key (`archive_ref`)
//!   and the namespace the core binds from exactly its parameters. The
//!   per-account root stays with U-OPS-03.
//!
//! Invariants:
//! - nothing here writes to the archive; a concurrent commit makes a diff
//!   fail (`history_changed`), never a mixed answer;
//! - the diff runs on a worker (it is proportional to the snapshots), at most
//!   one at a time, cancellable; a new key or archive cancels and drops it;
//! - a lookup that finds nothing says so for this archive and namespace only
//!   (`LocalRepositoryOnly`), never for an organization;
//! - exported files may not be inputs, key files, attested documents, the
//!   private spool or anything inside the archive folder.
use super::{
    approval::{self, Audit, AuditSpool},
    hex32,
    preflight::{Line, storage_reason, text, values},
};
use crate::{
    configuration::{fields, handle},
    exports::ExportDialogs,
    ipc::{self, ErrorCode},
};
use lintra::{
    AtomicOutputOutcome, AtomicReportFile, CancellationToken, HistoricalAuditError,
    HistoricalAuditService, HistoricalAuditSink, HistoricalProjectionError, JoinKeyError,
    JoinParameterValue, PartialOutputPolicy, PersistenceError, PersistentContextRepository,
    ProtectedInput, ReportCompletion, ReportDestinationAssessment, RunStatus, SnapshotRevision,
    SourceSubmission, TraceId, TracePresence,
};
use serde_json::{Map, Value, json};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// The key dialog of a record lookup: one text field per key component,
/// labelled and limited to the field width. `None` when cancelled.
pub(crate) trait KeyDialog {
    fn record_key(
        &self,
        title: &str,
        fields: &[(String, usize)],
    ) -> Result<Option<Vec<String>>, ErrorCode>;
}

pub(crate) enum ReadRequest {
    Snapshots {
        schema_ref: String,
        archive_ref: String,
        values: BTreeMap<String, JoinParameterValue>,
        after: Option<u64>,
    },
    Diff {
        schema_ref: String,
        archive_ref: String,
        values: BTreeMap<String, JoinParameterValue>,
        revision: u64,
    },
    DiffState,
    DiffCancel,
    DiffExport {
        archive_ref: String,
        revision: u64,
    },
    Record {
        schema_ref: String,
        archive_ref: String,
        values: BTreeMap<String, JoinParameterValue>,
        trace_id: String,
    },
}

/// A revision on the wire: decimal text of a positive u64, no sign or
/// leading zero (the same text the state DTOs send).
fn revision(value: &Value) -> Result<u64, ErrorCode> {
    let text = value.as_str().ok_or(ErrorCode::InvalidMessage)?;
    if text.is_empty() || text.len() > 20 || text.starts_with('0') {
        return Err(ErrorCode::InvalidMessage);
    }
    if !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ErrorCode::InvalidMessage);
    }
    text.parse().map_err(|_| ErrorCode::InvalidMessage)
}

impl ReadRequest {
    pub(crate) fn decode(operation: &str, payload: &Map<String, Value>) -> Result<Self, ErrorCode> {
        ipc::version(payload)?;
        let line = |payload: &Map<String, Value>| -> Result<_, ErrorCode> {
            Ok((
                handle(payload, "schema_ref")?,
                hex32(&payload["archive_ref"])?,
                values(&payload["values"])?,
            ))
        };
        match operation {
            "history_read_snapshots" => {
                fields(payload, &["schema_ref", "archive_ref", "values", "after"])?;
                let (schema_ref, archive_ref, values) = line(payload)?;
                let after = match &payload["after"] {
                    Value::Null => None,
                    value => Some(revision(value)?),
                };
                Ok(Self::Snapshots {
                    schema_ref,
                    archive_ref,
                    values,
                    after,
                })
            }
            "history_read_diff" => {
                fields(
                    payload,
                    &["schema_ref", "archive_ref", "values", "revision"],
                )?;
                let (schema_ref, archive_ref, values) = line(payload)?;
                Ok(Self::Diff {
                    schema_ref,
                    archive_ref,
                    values,
                    revision: revision(&payload["revision"])?,
                })
            }
            "history_read_diff_state" => {
                fields(payload, &[])?;
                Ok(Self::DiffState)
            }
            "history_read_diff_cancel" => {
                fields(payload, &[])?;
                Ok(Self::DiffCancel)
            }
            "history_read_diff_export" => {
                fields(payload, &["archive_ref", "revision"])?;
                Ok(Self::DiffExport {
                    archive_ref: hex32(&payload["archive_ref"])?,
                    revision: revision(&payload["revision"])?,
                })
            }
            "history_read_record" => {
                fields(
                    payload,
                    &["schema_ref", "archive_ref", "values", "trace_id"],
                )?;
                let (schema_ref, archive_ref, values) = line(payload)?;
                Ok(Self::Record {
                    schema_ref,
                    archive_ref,
                    values,
                    trace_id: text(payload, "trace_id")?,
                })
            }
            _ => Err(ErrorCode::UnknownOperation),
        }
    }
    /// The catalog schema a request names, if any.
    pub(crate) fn schema_ref(&self) -> Option<&str> {
        match self {
            Self::Snapshots { schema_ref, .. }
            | Self::Diff { schema_ref, .. }
            | Self::Record { schema_ref, .. } => Some(schema_ref),
            _ => None,
        }
    }
    /// The archive and namespace values of a request that reads a line.
    pub(crate) fn line(&self) -> Option<(&str, &BTreeMap<String, JoinParameterValue>)> {
        match self {
            Self::Snapshots {
                archive_ref,
                values,
                ..
            }
            | Self::Diff {
                archive_ref,
                values,
                ..
            }
            | Self::Record {
                archive_ref,
                values,
                ..
            } => Some((archive_ref, values)),
            _ => None,
        }
    }
}

/// Where a diff stands. `reason` is set when it failed.
#[derive(Default)]
struct Progress {
    phase: &'static str,
    reason: Option<&'static str>,
    counts: Option<Value>,
    traces: Option<Value>,
    audit: Option<Arc<Audit>>,
    /// Status of the run the revision recorded, for the export's completion.
    status: Option<RunStatus>,
    export: Option<Value>,
}

struct Diff {
    archive_ref: String,
    revision: u64,
    cancel: CancellationToken,
    progress: Arc<Mutex<Progress>>,
    /// Canonical archive folder of the line, for the export.
    archive: PathBuf,
}

/// Reads of this instance: at most one diff, its worker and its spool.
#[derive(Default)]
pub(crate) struct Reads {
    diff: Option<Diff>,
    /// Parent of the private spool: the per-account `spool` (U-OPS-03).
    /// Without it no diff starts in production; unit tests without one use
    /// the system temporary folder.
    pub(crate) spool_root: Option<PathBuf>,
}

/// The diff failures the operator can act on; any other is technical.
fn audit_reason(error: &HistoricalAuditError) -> &'static str {
    match error {
        HistoricalAuditError::Persistence(PersistenceError::GenerationConflict { .. }) => {
            "history_changed"
        }
        HistoricalAuditError::Persistence(error) => {
            storage_reason(error).unwrap_or("technical_failure")
        }
        HistoricalAuditError::InconsistentHistory => "history_inconsistent",
        HistoricalAuditError::NoComparableBaseline => "no_comparable_baseline",
        HistoricalAuditError::AuditNotDeclared => "not_historical",
        HistoricalAuditError::IncompatibleSchema | HistoricalAuditError::IncompatibleProjection => {
            "schema_incompatible"
        }
        HistoricalAuditError::Protection(_) => "protection_incompatible",
        _ => "technical_failure",
    }
}

fn presence(presence: &TracePresence) -> (&'static str, Option<String>) {
    match presence {
        TracePresence::Present { record_count } => ("present", Some(record_count.to_string())),
        TracePresence::Absent => ("absent", None),
    }
}

/// The provenance of one revision: what the core recorded at its approval,
/// without fingerprints or input hashes.
fn provenance(revision: SnapshotRevision, source: &SourceSubmission) -> Result<Value, ErrorCode> {
    fn enumerated(value: impl serde::Serialize) -> Result<Value, ErrorCode> {
        serde_json::to_value(value).map_err(|_| ErrorCode::TechnicalFailure)
    }
    Ok(
        json!({"schemaVersion":1,"revision":revision.value().to_string(),
        "submission_id":super::preflight::shown_label(source.submission_id()),
        "created_at":source.created_at().to_rfc3339(),
        "validator_version":source.validator_version(),
        "validation_mode":enumerated(source.validation_mode())?,
        "validation_status":enumerated(source.validation_status())?,
        "state":enumerated(source.state())?,
        "proceed_consent":source.missing_trace_consent().is_some(),
        "reference_data":source.reference_data_versions().iter().map(|(id, version)|
            json!({"schemaVersion":1,"dataset_id":id.0,"version":version.0})).collect::<Vec<_>>(),
        "traces":source.traces().iter().map(|t| {
            let (presence, count) = presence(&t.presence);
            json!({"schemaVersion":1,"trace_id":t.trace_id.0,"presence":presence,"record_count":count})
        }).collect::<Vec<_>>()}),
    )
}

impl Reads {
    /// Cancels and forgets the diff: a new key or archive was chosen.
    pub(crate) fn reset(&mut self) {
        if let Some(diff) = self.diff.take() {
            diff.cancel.cancel();
        }
    }

    /// Cancels a running diff when the application closes.
    pub(crate) fn cancel_on_close(&self) {
        if let Some(diff) = &self.diff {
            diff.cancel.cancel();
        }
    }

    fn running(&self) -> bool {
        self.diff.as_ref().is_some_and(|diff| {
            diff.progress
                .lock()
                .map(|p| p.phase == "running")
                .unwrap_or(false)
        })
    }

    /// A read of the bound `line`; `line` is `Err(reason)` when the core
    /// refused the binding. Diff state, cancel and export bind nothing.
    pub(crate) fn dispatch(
        &mut self,
        request: ReadRequest,
        request_id: &str,
        line: Option<Result<Line, &'static str>>,
        current_archive: Option<&str>,
        dialogs: &dyn ReadDialogs,
        protected: &[ProtectedInput],
    ) -> Result<Vec<u8>, ErrorCode> {
        // Analisi or a start may have changed or released the archive: its
        // diff goes with it.
        if let Some(diff) = &self.diff
            && current_archive != Some(diff.archive_ref.as_str())
        {
            self.reset();
        }
        let payload = match request {
            ReadRequest::DiffState => self.state()?,
            ReadRequest::DiffCancel => {
                if let Some(diff) = &self.diff {
                    diff.cancel.cancel();
                }
                self.state()?
            }
            ReadRequest::DiffExport {
                archive_ref,
                revision,
            } => {
                if current_archive != Some(archive_ref.as_str()) {
                    return Err(ErrorCode::StaleContext);
                }
                self.export(&archive_ref, revision, dialogs, protected)?
            }
            ReadRequest::Snapshots { after, .. } => match line.ok_or(ErrorCode::StaleContext)? {
                Err(reason) => json!({"schemaVersion":2,"generation":null,
                    "snapshots":null,"next":null,"rejection":reason}),
                Ok(line) => snapshots(&line, after)?,
            },
            ReadRequest::Diff {
                archive_ref,
                revision,
                ..
            } => match line.ok_or(ErrorCode::StaleContext)? {
                Err(reason) => json!({"schemaVersion":2,"started":false,"rejection":reason}),
                Ok(line) => {
                    if self.running() {
                        return Err(ErrorCode::Busy);
                    }
                    if line.read.generation.is_none_or(|g| g.value() < revision) {
                        json!({"schemaVersion":2,"started":false,"rejection":"revision_unknown"})
                    } else {
                        self.start(line, archive_ref, revision)?;
                        json!({"schemaVersion":2,"started":true,"rejection":null})
                    }
                }
            },
            ReadRequest::Record { trace_id, .. } => match line.ok_or(ErrorCode::StaleContext)? {
                Err(reason) => record_answer("rejected", Some(reason), None, None, None),
                Ok(line) => record(&line, &trace_id, dialogs)?,
            },
        };
        ipc::response(request_id, payload)
    }

    fn state(&self) -> Result<Value, ErrorCode> {
        let Some(diff) = &self.diff else {
            return Ok(json!({"schemaVersion":1,"diff":null}));
        };
        let p = diff
            .progress
            .lock()
            .map_err(|_| ErrorCode::TechnicalFailure)?;
        Ok(json!({"schemaVersion":1,"diff":{"schemaVersion":1,
            "archive_ref":diff.archive_ref,"revision":diff.revision.to_string(),
            "phase":p.phase,"reason":p.reason,"counts":p.counts,"traces":p.traces,
            "export":p.export}}))
    }

    /// Starts the worker of a diff, replacing a finished one.
    fn start(&mut self, line: Line, archive_ref: String, revision: u64) -> Result<(), ErrorCode> {
        crate::jobs::spool_parent(self.spool_root.as_deref(), cfg!(not(test)))?;
        let progress = Arc::new(Mutex::new(Progress {
            phase: "running",
            ..Default::default()
        }));
        let cancel = CancellationToken::default();
        let (shared, token, root) = (progress.clone(), cancel.clone(), self.spool_root.clone());
        let archive = line.archive.clone();
        std::thread::Builder::new()
            .name("lintra-history-diff".into())
            .spawn(move || {
                let outcome = diff(&line, revision, &token, root.as_deref());
                let Ok(mut p) = shared.lock() else { return };
                match outcome {
                    Ok((audit, counts, traces, status)) => {
                        p.phase = "ready";
                        p.counts = Some(counts);
                        p.traces = Some(traces);
                        p.audit = Some(Arc::new(audit));
                        p.status = Some(status);
                    }
                    Err(_) if token.is_cancelled() => p.phase = "cancelled",
                    Err(reason) => {
                        p.phase = "failed";
                        p.reason = Some(reason);
                    }
                }
            })
            .map_err(|_| ErrorCode::TechnicalFailure)?;
        self.diff = Some(Diff {
            archive_ref,
            revision,
            cancel,
            progress,
            archive,
        });
        Ok(())
    }

    /// Native export of the ready diff: the rows (JSONL) and the summary
    /// beside them (`<name>.summary.json`). Same checks as the approval
    /// audit; the two files are published atomically one by one, and what
    /// was published is reported.
    fn export(
        &mut self,
        archive_ref: &str,
        revision: u64,
        dialogs: &dyn ReadDialogs,
        protected: &[ProtectedInput],
    ) -> Result<Value, ErrorCode> {
        let diff = self
            .diff
            .as_ref()
            .filter(|d| d.archive_ref == archive_ref && d.revision == revision)
            .ok_or(ErrorCode::StaleContext)?;
        let (audit, status) = {
            let p = diff
                .progress
                .lock()
                .map_err(|_| ErrorCode::TechnicalFailure)?;
            match (&p.audit, p.status) {
                (Some(audit), Some(status)) => (audit.clone(), status),
                _ => return Err(ErrorCode::InvalidState),
            }
        };
        let answer = |disposition: &str, reason: Option<&str>, export: Option<Value>| json!({"schemaVersion":1,"disposition":disposition,"reason":reason,"export":export});
        let Some(path) = dialogs.save("jsonl")? else {
            return Ok(answer(
                "not_requested",
                Some("native_selection_cancelled"),
                None,
            ));
        };
        let files = [path.clone(), path.with_extension("summary.json")];
        let roots = [diff.archive.as_path(), audit.directory.path()]
            .into_iter()
            .map(|root| fs::canonicalize(root).map_err(|_| ErrorCode::TechnicalFailure))
            .collect::<Result<Vec<_>, _>>()?;
        if files[0] == files[1]
            || !files
                .iter()
                .all(|file| approval::allowed(file, &roots, protected))
        {
            return Ok(answer(
                "not_requested",
                Some("destination_not_allowed"),
                None,
            ));
        }
        let check = ReportDestinationAssessment::inspect(&files)
            .map_err(|_| ErrorCode::TechnicalFailure)?;
        let names = files
            .iter()
            .map(|f| f.display().to_string())
            .collect::<Vec<_>>()
            .join("\n");
        if check.requires_confirmation() {
            let undetermined = check.counts().undetermined_files > 0;
            let message = format!(
                "{}\n\nFile che verranno salvati:\n{names}",
                if undetermined {
                    "Non è possibile determinare se la destinazione è locale o condivisa. Verifica gli accessi alla cartella prima di confermare."
                } else {
                    "La destinazione è remota o condivisa: altre persone potrebbero accedere ai file. Verifica gli accessi prima di confermare."
                }
            );
            if !dialogs.confirm("Destinazione condivisa", &message)? {
                return Ok(answer(
                    "not_requested",
                    Some("native_confirmation_declined"),
                    None,
                ));
            }
        }
        let overwrite = files.iter().any(|f| f.exists());
        if overwrite
            && !dialogs.confirm(
                "Sostituire i file esistenti?",
                &format!("Uno o più file esistono già e verranno sostituiti:\n{names}"),
            )?
        {
            return Ok(answer(
                "not_requested",
                Some("native_confirmation_declined"),
                None,
            ));
        }
        let permission = if check.requires_confirmation() {
            check.acknowledge_warning()
        } else {
            check
                .allow_local()
                .map_err(|_| ErrorCode::TechnicalFailure)?
        };
        let receipt = permission.receipt();
        let mut published = Vec::new();
        // shortcut: the copy runs on the GUI thread; a diff of hundreds of MB
        // would block it for its duration. Move it to the worker if that shows.
        let ok = (|| -> Option<()> {
            let still = files
                .iter()
                .all(|f| approval::allowed(f, &roots, protected) && (overwrite || !f.exists()));
            if !still || permission.verify_unchanged(&files).is_err() {
                return None;
            }
            let mut staged = Vec::new();
            for file in &files {
                staged.push(
                    AtomicReportFile::create_replacing(file, PartialOutputPolicy::Delete).ok()?,
                );
            }
            let written = (|| -> Result<(), lintra::ReportError> {
                let mut rows = File::open(audit.directory.path().join(approval::DIFFS))
                    .map_err(lintra::ReportError::Write)?;
                approval::copy(&mut rows, staged[0].writer(), &CancellationToken::default())?;
                let summary = staged[1].writer();
                serde_json::to_writer(&mut *summary, &audit.summary)
                    .map_err(lintra::ReportError::Serialize)?;
                summary.write_all(b"\n").map_err(lintra::ReportError::Write)
            })();
            if written.is_err() {
                for guard in staged {
                    let _ = guard.abort();
                }
                return None;
            }
            let completion = ReportCompletion {
                run_status: status,
                truncated: false,
            };
            for (role, guard) in ["audit", "audit_summary"].into_iter().zip(staged) {
                match guard.complete(completion) {
                    Ok(AtomicOutputOutcome::Published) => published.push(role),
                    Ok(AtomicOutputOutcome::Unpublished { .. }) => return None,
                    Err(error) => {
                        // A rename followed by a failed sync is still on disk.
                        if error.output_was_published() {
                            published.push(role);
                        }
                        return None;
                    }
                }
            }
            Some(())
        })();
        let export = json!({"schemaVersion":1,"published_roles":published,
            "destination":{"schemaVersion":1,"local_files":receipt.local_files.to_string(),
                "remote_files":receipt.remote_files.to_string(),
                "undetermined_files":receipt.undetermined_files.to_string(),
                "warning_acknowledged":receipt.warning_acknowledged}});
        if let Ok(mut p) = diff.progress.lock() {
            p.export = Some(export.clone());
        }
        Ok(answer(
            if ok.is_some() { "published" } else { "failed" },
            None,
            Some(export),
        ))
    }
}

/// Dialogs of the reads: the export's save and confirmations, the key.
pub(crate) trait ReadDialogs: ExportDialogs + KeyDialog {}
impl<T: ExportDialogs + KeyDialog + ?Sized> ReadDialogs for T {}

/// One page (at most 128) of revisions after `after`, oldest first, read
/// through the core's port: metadata only, no record identity.
fn snapshots(line: &Line, after: Option<u64>) -> Result<Value, ErrorCode> {
    let generation = line.read.generation;
    let page = match line
        .repository
        .load_submission_page(&line.read.namespace, after.map(SnapshotRevision::new))
    {
        Ok(page) => page,
        Err(error) => {
            return Ok(json!({"schemaVersion":2,"generation":null,"snapshots":null,
                "next":null,"rejection":storage_reason(&error)?}));
        }
    };
    // The page is read on a later view than the binding: a commit in between
    // adds revisions past `generation` (Codex R1-03). Committed revisions
    // never change, only the generation advances, so the page stops at the
    // generation it reports and stays the history as of that generation.
    let bound = generation.map_or(0, |g| g.value());
    let (mut last, mut past) = (after.unwrap_or(0), false);
    let mut entries = Vec::with_capacity(page.len());
    for (revision, source) in &page {
        // A gap or a namespace mismatch is not an empty history.
        if revision.value() != last + 1 || source.namespace() != &line.read.namespace {
            return Err(ErrorCode::TechnicalFailure);
        }
        if revision.value() > bound {
            past = true;
            break;
        }
        entries.push(provenance(*revision, source)?);
        last = revision.value();
    }
    let next = (page.len() == 128 && !past).then(|| last.to_string());
    Ok(json!({"schemaVersion":2,
        "generation":generation.map(|g| g.value().to_string()),
        "snapshots":entries,"next":next,"rejection":null}))
}

/// The diff of `revision` on the worker: rows to the private spool, counts
/// and baselines for the state.
fn diff(
    line: &Line,
    revision: u64,
    cancel: &CancellationToken,
    spool_root: Option<&Path>,
) -> Result<(Audit, Value, Value, RunStatus), &'static str> {
    let repository = &*line.repository;
    let snapshot = repository
        .load_snapshot(&line.read.namespace, SnapshotRevision::new(revision))
        .map_err(|e| storage_reason(&e).unwrap_or("technical_failure"))?
        .ok_or("revision_unknown")?;
    let service =
        HistoricalAuditService::for_profile(&line.read.profile, repository.protector(), repository);
    let prepared = service
        .prepare_committed(&snapshot, cancel)
        .map_err(|e| audit_reason(&e))?;
    let traces = Value::Array(
        prepared
            .metadata()
            .traces
            .iter()
            .map(|t| {
                json!({"schemaVersion":1,"trace_id":t.trace_id.0,
                    "presence":presence(&t.candidate_presence).0,
                    "baseline_revision":t.revision.map(|r| r.value().to_string())})
            })
            .collect(),
    );
    let mut spool =
        AuditSpool::create(spool_root, "historical_revision").map_err(|_| "technical_failure")?;
    let summary = prepared
        .write_diffs(cancel, |diff| spool.on_diff(diff))
        .map_err(|e| audit_reason(&e))?;
    spool
        .on_summary(&summary)
        .map_err(|_| "technical_failure")?;
    let c = &summary.counts;
    let counts = json!({"schemaVersion":1,"inserted":c.inserted.to_string(),
        "updated":c.updated.to_string(),"disappeared":c.disappeared.to_string(),
        "reactivated":c.reactivated.to_string(),"unchanged":c.unchanged.to_string()});
    let audit = spool
        .seal()
        .map_err(|_| "technical_failure")?
        .ok_or("technical_failure")?;
    Ok((audit, counts, traces, snapshot.source().validation_status()))
}

fn record_answer(
    disposition: &str,
    reason: Option<&str>,
    field: Option<&str>,
    occurrence: Option<Value>,
    generation: Option<SnapshotRevision>,
) -> Value {
    json!({"schemaVersion":2,"disposition":disposition,"reason":reason,"field_id":field,
        "occurrence":occurrence,"generation":generation.map(|g| g.value().to_string())})
}

/// The last occurrence of one record of `trace` in the line, its key typed
/// in the native dialog. Only revision, submission and dates come back.
fn record(line: &Line, trace: &str, dialogs: &dyn ReadDialogs) -> Result<Value, ErrorCode> {
    let profile = &line.read.profile;
    let trace = TraceId(trace.to_owned());
    let fields = match lintra::historical_record_key_fields(profile, &trace) {
        Ok(fields) => fields,
        Err(_) => {
            return Ok(record_answer(
                "rejected",
                Some("not_declared"),
                None,
                None,
                None,
            ));
        }
    };
    let labels: Vec<(String, usize)> = fields
        .iter()
        .map(|f| {
            (
                format!("Campo {} (al più {} caratteri)", f.field_id.0, f.width),
                f.width,
            )
        })
        .collect();
    let Some(typed) = dialogs.record_key(
        &format!(
            "Cerca un record del tracciato {} (valori come nel file)",
            trace.0
        ),
        &labels,
    )?
    else {
        return Ok(record_answer("cancelled", None, None, None, None));
    };
    let invalid = |reason, index: usize| {
        Ok(record_answer(
            "invalid",
            Some(reason),
            Some(&fields[index].field_id.0),
            None,
            None,
        ))
    };
    // Only printable ASCII: other text cannot be turned back into the file's
    // bytes without its encoding, and a mismatch would look like "not found".
    if let Some(index) = typed
        .iter()
        .position(|v| !v.bytes().all(|b| (0x20..=0x7e).contains(&b)))
    {
        return invalid("component_not_ascii", index);
    }
    let components: Vec<&[u8]> = typed.iter().map(|v| v.as_bytes()).collect();
    let identity = match lintra::protect_historical_record_key(
        profile,
        &line.read.namespace,
        &trace,
        &components,
        line.repository.protector(),
    ) {
        Ok(identity) => identity,
        Err(HistoricalProjectionError::KeyComponent { index }) if index < fields.len() => {
            return invalid("component_too_long", index);
        }
        Err(HistoricalProjectionError::Key(JoinKeyError::MissingComponent(id))) => {
            let index = fields
                .iter()
                .position(|f| f.field_id == id)
                .ok_or(ErrorCode::TechnicalFailure)?;
            return invalid("component_missing", index);
        }
        Err(_) => return Err(ErrorCode::TechnicalFailure),
    };
    let (repository, namespace) = (&*line.repository, &line.read.namespace);
    // The generation brackets the lookup: a commit in between is reported.
    let read = (|| {
        let before = repository.current_generation(namespace)?;
        let occurrence = repository.lookup_identity_occurrence(namespace, &identity)?;
        Ok::<_, PersistenceError>((
            before,
            occurrence,
            repository.current_generation(namespace)?,
        ))
    })();
    let (before, occurrence, after) = match read {
        Ok(read) => read,
        Err(error) => {
            return Ok(record_answer(
                "rejected",
                Some(storage_reason(&error)?),
                None,
                None,
                None,
            ));
        }
    };
    if before != after {
        return Ok(record_answer(
            "rejected",
            Some("history_changed"),
            None,
            None,
            None,
        ));
    }
    Ok(match occurrence {
        None => record_answer("not_found", None, None, None, after),
        Some(o) => {
            let source = o.source();
            record_answer(
                "found",
                None,
                None,
                Some(
                    json!({"schemaVersion":1,"revision":o.revision().value().to_string(),
                    "submission_id":super::preflight::shown_label(source.submission_id()),
                    "created_at":source.created_at().to_rfc3339(),
                    "current":Some(o.revision()) == after}),
                ),
                after,
            )
        }
    })
}

#[cfg(test)]
mod tests;
