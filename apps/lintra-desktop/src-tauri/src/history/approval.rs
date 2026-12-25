//! Approval of a historical candidate (U-CAD-06, G-CADUI2; contract
//! `docs/migration/ipc-v1/HISTORY.md`).
//!
//! Decisions of the author (9 December 2026):
//! - the reports of an approval are published by a native export inside the
//!   core's approval callback, before the commit, under the destination
//!   policy of U-OPS-04 (local without a further question, remote or
//!   undetermined after a warning and explicit consent, overwrite as a
//!   separate choice). The run report and its summary, the historical audit
//!   diffs and the audit summary are four files; if one of them is not
//!   published the core opens no transaction;
//! - after an ambiguous commit that the read-only reconciliation finds not
//!   written, a new approval needs a new explicit decision and a new
//!   destination; nothing is retried automatically.
//!
//! Invariants:
//! - native dialogs run on the GUI thread (`prepare`); the worker that owns
//!   the preview only receives a ready `Plan` and writes (`publish`);
//! - the renderer never sends or receives a path, a confirmation flag or a
//!   report; it sends the candidate, the confirmation it was shown and a
//!   format;
//! - a destination may not be an input of the run, a file loaded as key, the
//!   private report or audit spool, or anything inside the archive folder;
//! - each file is published atomically; there is no transaction across the
//!   four files and the archive, and no rollback of a file already published
//!   is claimed. What was published is reported role by role.
use crate::{exports::ExportDialogs, ipc::ErrorCode, jobs::Report};
use lintra::{
    AtomicOutputOutcome, AtomicReportFile, AuthorizedReportDestinations, CancellationToken,
    ExportFormat, ExportSource, HistoricalAuditSink, HistoricalAuditSummary, HistoricalDiff,
    PartialOutputPolicy, ProtectedInput, ReportCompletion, ReportDestinationAssessment,
    ReportDestinationReceipt, ReportError,
};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::{self, BufWriter, Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

/// Private file of the audit diffs, inside the audit spool.
pub(super) const DIFFS: &str = "audit.jsonl";

/// Audit sink of the run worker: diffs streamed to a private owner-only
/// spool, the summary kept as the CLI envelope. A summary that never arrives
/// means the audit did not complete, and the preview is refused (as the CLI).
pub(crate) struct AuditSpool {
    directory: tempfile::TempDir,
    diffs: BufWriter<File>,
    /// `phase` of the summary envelope: `historical_preview` for a run, as
    /// the CLI; `historical_revision` for a committed revision (U-CAD-07).
    phase: &'static str,
    summary: Option<Value>,
}
impl AuditSpool {
    pub(crate) fn create(root: Option<&Path>, phase: &'static str) -> Result<Self, ErrorCode> {
        let directory = crate::jobs::run_spool(root).map_err(|_| ErrorCode::TechnicalFailure)?;
        let file = File::options()
            .write(true)
            .create_new(true)
            .open(directory.path().join(DIFFS))
            .map_err(|_| ErrorCode::TechnicalFailure)?;
        Ok(Self {
            directory,
            diffs: BufWriter::new(file),
            phase,
            summary: None,
        })
    }
    /// Whether the core delivered the audit summary.
    pub(crate) fn completed(&self) -> bool {
        self.summary.is_some()
    }
    /// The finished audit, flushed; `None` if the summary never arrived.
    pub(crate) fn seal(mut self) -> Result<Option<Audit>, ErrorCode> {
        self.diffs
            .flush()
            .map_err(|_| ErrorCode::TechnicalFailure)?;
        Ok(self.summary.map(|summary| Audit {
            directory: self.directory,
            summary,
        }))
    }
}
#[cfg(test)]
thread_local! {
    /// Tests only: called once by this worker at its next audit diff, after
    /// the validation is complete and before the preview exists.
    pub(crate) static AT_DIFF: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
}
impl HistoricalAuditSink for AuditSpool {
    fn on_diff(&mut self, diff: &HistoricalDiff) -> Result<(), ReportError> {
        #[cfg(test)]
        if let Some(call) = AT_DIFF.take() {
            call();
        }
        serde_json::to_writer(&mut self.diffs, diff).map_err(ReportError::Serialize)?;
        self.diffs.write_all(b"\n").map_err(ReportError::Write)
    }
    fn on_summary(&mut self, summary: &HistoricalAuditSummary) -> Result<(), ReportError> {
        // The envelope of `src/cli/historical.rs`: same phase, same content.
        self.summary = Some(json!({"format_version":1,"phase":self.phase,"audit":summary}));
        Ok(())
    }
}

/// The audit of a preview: diffs in the private spool and the summary.
pub(crate) struct Audit {
    pub(super) directory: tempfile::TempDir,
    pub(super) summary: Value,
}

/// What the GUI thread needs to prepare an approval of the awaiting
/// candidate, published by the worker that holds the preview.
pub(crate) struct Pending {
    pub(crate) report: Arc<Report>,
    pub(crate) audit: Arc<Audit>,
    /// Canonical archive folder: nothing may be written inside it.
    pub(crate) archive: PathBuf,
}

/// The two audit files beside the report the operator named.
fn audit_paths(report: &Path) -> [PathBuf; 2] {
    let with = |suffix: &str| {
        let mut name = report.as_os_str().to_os_string();
        name.push(suffix);
        PathBuf::from(name)
    };
    [with(".audit.jsonl"), with(".audit-summary.json")]
}

/// A destination the approval may write: absolute, an existing parent, a
/// regular file if it exists, and none of the protected files or folders.
/// Any doubt refuses it (fail closed).
pub(super) fn allowed(path: &Path, roots: &[PathBuf], protected: &[ProtectedInput]) -> bool {
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return false;
    };
    if !path.is_absolute() {
        return false;
    }
    let Ok(parent) = fs::canonicalize(parent) else {
        return false;
    };
    let canonical = match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => {
            match fs::canonicalize(path) {
                Ok(canonical) => canonical,
                Err(_) => return false,
            }
        }
        Ok(_) => return false,
        Err(error) if error.kind() == io::ErrorKind::NotFound => parent.join(name),
        Err(_) => return false,
    };
    !roots.iter().any(|root| canonical.starts_with(root))
        && !protected
            .iter()
            .any(|input| input.names(path) || input.names(&canonical))
}

/// Folders no approval file may enter: the archive, both private spools.
fn roots(pending: &Pending, report: &Report) -> Result<Vec<PathBuf>, ErrorCode> {
    [
        pending.archive.as_path(),
        pending.audit.directory.path(),
        report.private_root(),
    ]
    .into_iter()
    .map(|root| fs::canonicalize(root).map_err(|_| ErrorCode::TechnicalFailure))
    .collect()
}

/// Everything the worker needs to publish, fixed on the GUI thread.
pub(crate) struct Plan {
    format: ExportFormat,
    path: PathBuf,
    audit_paths: [PathBuf; 2],
    overwrite: bool,
    report: AuthorizedReportDestinations,
    audit: AuthorizedReportDestinations,
    protected: Vec<ProtectedInput>,
}

/// Outcome of the native part of an approval.
pub(crate) enum Prepared {
    Ready(Box<Plan>),
    /// Nothing was decided: `native_confirmation_declined`,
    /// `native_selection_cancelled` or `destination_not_allowed`.
    NotRequested(&'static str),
}

/// Native confirmation of the approval, destination and consents, on the
/// GUI thread. Destinations are checked before any consent is asked: a
/// protected choice is refused, never confirmed.
pub(crate) fn prepare(
    dialogs: &dyn ExportDialogs,
    pending: &Pending,
    revision: &str,
    base: Option<&str>,
    format: ExportFormat,
    secrets: &[ProtectedInput],
) -> Result<Prepared, ErrorCode> {
    let report = &*pending.report;
    let base = base.map_or_else(|| "nessuna".to_owned(), |base| format!("revisione {base}"));
    if !dialogs.confirm(
        "Approvare il candidato?",
        &format!(
            "La revisione {revision} (base: {base}) verrà scritta nell'archivio storico.\n\n\
             Prima scegli dove salvare report e audit: se non vengono salvati tutti, \
             l'archivio non cambia."
        ),
    )? {
        return Ok(Prepared::NotRequested("native_confirmation_declined"));
    }
    let Some(path) = dialogs.save(format.extension())? else {
        return Ok(Prepared::NotRequested("native_selection_cancelled"));
    };
    let protected: Vec<ProtectedInput> = report.inputs().iter().chain(secrets).cloned().collect();
    let spool = report.spool();
    let source = ExportSource {
        jsonl: &spool,
        private_root: report.private_root(),
        protected_inputs: &protected,
        audit: report.audit(),
    };
    let Ok(report_paths) = lintra::export_destinations(&source, &path, format) else {
        return Ok(Prepared::NotRequested("destination_not_allowed"));
    };
    let audit_paths = audit_paths(&path);
    let roots = roots(pending, report)?;
    if !report_paths
        .iter()
        .chain(&audit_paths)
        .all(|destination| allowed(destination, &roots, &protected))
    {
        return Ok(Prepared::NotRequested("destination_not_allowed"));
    }
    let inspect = |paths: &[PathBuf]| {
        ReportDestinationAssessment::inspect(paths).map_err(|_| ErrorCode::TechnicalFailure)
    };
    let (report_check, audit_check) = (inspect(&report_paths)?, inspect(&audit_paths)?);
    let shared = report_check.requires_confirmation() || audit_check.requires_confirmation();
    let all: Vec<&PathBuf> = report_paths.iter().chain(&audit_paths).collect();
    let overwrite = all.iter().any(|path| path.exists());
    let names = all
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join("\n");
    if shared {
        let undetermined =
            report_check.counts().undetermined_files + audit_check.counts().undetermined_files > 0;
        let message = format!(
            "{}\n\nFile che verranno salvati:\n{names}",
            if undetermined {
                "Non è possibile determinare se la destinazione è locale o condivisa. Verifica gli accessi alla cartella prima di confermare."
            } else {
                "La destinazione è remota o condivisa: altre persone potrebbero accedere ai file. Verifica gli accessi prima di confermare."
            }
        );
        if !dialogs.confirm("Destinazione condivisa", &message)? {
            return Ok(Prepared::NotRequested("native_confirmation_declined"));
        }
    }
    if overwrite
        && !dialogs.confirm(
            "Sostituire i file esistenti?",
            &format!("Uno o più file esistono già e verranno sostituiti:\n{names}"),
        )?
    {
        return Ok(Prepared::NotRequested("native_confirmation_declined"));
    }
    let authorize = |check: ReportDestinationAssessment| {
        if check.requires_confirmation() {
            Ok(check.acknowledge_warning())
        } else {
            check.allow_local().map_err(|_| ErrorCode::TechnicalFailure)
        }
    };
    Ok(Prepared::Ready(Box::new(Plan {
        format,
        path,
        audit_paths,
        overwrite,
        report: authorize(report_check)?,
        audit: authorize(audit_check)?,
        protected,
    })))
}

/// M-FLUSSI-02 (author, 16 December 2026): the plan of an automatic commit
/// from Analisi, with no dialog. The four files go into `folder`, a new
/// folder of the account's `storico/approvazioni` that this call creates
/// (never an existing one, so nothing is overwritten), the report as the
/// canonical JSONL. The checks are `prepare`'s: no protected file, nothing
/// inside the archive or a spool. A destination that would need the
/// operator's consent (remote or undetermined) refuses the commit: fail
/// closed, nothing is written to the archive.
pub(crate) fn automatic(
    pending: &Pending,
    folder: &Path,
    secrets: &[ProtectedInput],
) -> Result<Prepared, ErrorCode> {
    let report = &*pending.report;
    if fs::create_dir(folder).is_err() {
        return Ok(Prepared::NotRequested("destination_not_allowed"));
    }
    let Ok(folder) = fs::canonicalize(folder) else {
        return Ok(Prepared::NotRequested("destination_not_allowed"));
    };
    let format = ExportFormat::Jsonl;
    let path = folder.join(format!("report.{}", format.extension()));
    let protected: Vec<ProtectedInput> = report.inputs().iter().chain(secrets).cloned().collect();
    let spool = report.spool();
    let source = ExportSource {
        jsonl: &spool,
        private_root: report.private_root(),
        protected_inputs: &protected,
        audit: report.audit(),
    };
    let Ok(report_paths) = lintra::export_destinations(&source, &path, format) else {
        return Ok(Prepared::NotRequested("destination_not_allowed"));
    };
    let audit_paths = audit_paths(&path);
    let roots = roots(pending, report)?;
    if !report_paths
        .iter()
        .chain(&audit_paths)
        .all(|destination| allowed(destination, &roots, &protected) && !destination.exists())
    {
        return Ok(Prepared::NotRequested("destination_not_allowed"));
    }
    let inspect = |paths: &[PathBuf]| {
        ReportDestinationAssessment::inspect(paths).map_err(|_| ErrorCode::TechnicalFailure)
    };
    let (report_check, audit_check) = (inspect(&report_paths)?, inspect(&audit_paths)?);
    if report_check.requires_confirmation() || audit_check.requires_confirmation() {
        return Ok(Prepared::NotRequested("destination_not_local"));
    }
    let local = |check: ReportDestinationAssessment| {
        check.allow_local().map_err(|_| ErrorCode::TechnicalFailure)
    };
    Ok(Prepared::Ready(Box::new(Plan {
        format,
        path,
        audit_paths,
        overwrite: false,
        report: local(report_check)?,
        audit: local(audit_check)?,
        protected,
    })))
}
/// Files of an approval, by role, in publication order.
pub(crate) const ROLES: [&str; 4] = ["report", "summary", "audit", "audit_summary"];

/// What a publication attempt left on disk.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Publication {
    /// Roles published, in order (`ROLES`).
    pub(crate) published: Vec<&'static str>,
    /// Destination classification of the four files.
    pub(crate) destination: ReportDestinationReceipt,
    /// Whether every file was published (and made durable).
    pub(crate) complete: bool,
}
impl Publication {
    pub(crate) fn dto(&self) -> Value {
        let d = &self.destination;
        json!({"schemaVersion":1,"published_roles":self.published,
            "destination":{"schemaVersion":1,"local_files":d.local_files.to_string(),
                "remote_files":d.remote_files.to_string(),
                "undetermined_files":d.undetermined_files.to_string(),
                "warning_acknowledged":d.warning_acknowledged}})
    }
}

fn combined(a: ReportDestinationReceipt, b: ReportDestinationReceipt) -> ReportDestinationReceipt {
    ReportDestinationReceipt {
        local_files: a.local_files + b.local_files,
        remote_files: a.remote_files + b.remote_files,
        undetermined_files: a.undetermined_files + b.undetermined_files,
        warning_acknowledged: a.warning_acknowledged || b.warning_acknowledged,
    }
}

/// Publishes the four approval files, on the worker, inside the core's
/// approval callback. The audit files are staged first; the report pair is
/// published by the shared export engine (preflight, `verify_unchanged`,
/// canonical writers); the audit pair is published last, after the same
/// checks again. A failure aborts what is still staged; what was already
/// renamed stays and is reported.
pub(crate) fn publish(
    plan: Plan,
    pending: &Pending,
    cancellation: &CancellationToken,
) -> Publication {
    let report = &*pending.report;
    let Plan {
        format,
        path,
        audit_paths,
        overwrite,
        report: report_permission,
        audit: audit_permission,
        protected,
    } = plan;
    let mut result = Publication {
        published: Vec::new(),
        destination: combined(report_permission.receipt(), audit_permission.receipt()),
        complete: false,
    };
    let Ok(roots) = roots(pending, report) else {
        return result;
    };
    let audit_ok = || {
        audit_paths
            .iter()
            .all(|path| allowed(path, &roots, &protected) && (overwrite || !path.exists()))
            && audit_permission.verify_unchanged(&audit_paths).is_ok()
    };
    if cancellation.is_cancelled() || !audit_ok() {
        return result;
    }
    let mut staged = Vec::new();
    for path in &audit_paths {
        match AtomicReportFile::create_replacing(path, PartialOutputPolicy::Delete) {
            Ok(guard) => staged.push(guard),
            Err(_) => return abort(result, staged),
        }
    }
    let written = (|| -> Result<(), ReportError> {
        let mut diffs =
            File::open(pending.audit.directory.path().join(DIFFS)).map_err(ReportError::Write)?;
        copy(&mut diffs, staged[0].writer(), cancellation)?;
        let summary = staged[1].writer();
        serde_json::to_writer(&mut *summary, &pending.audit.summary)
            .map_err(ReportError::Serialize)?;
        summary.write_all(b"\n").map_err(ReportError::Write)
    })();
    if written.is_err() || cancellation.is_cancelled() {
        return abort(result, staged);
    }
    let spool = report.spool();
    let source = ExportSource {
        jsonl: &spool,
        private_root: report.private_root(),
        protected_inputs: &protected,
        audit: report.audit(),
    };
    let exported = lintra::export_captured_report_with_authorization(
        &source,
        report.summary(),
        format,
        &path,
        overwrite,
        cancellation,
        Some(report_permission),
    );
    let report_published = |files: &[PathBuf]| {
        files
            .iter()
            .map(|file| if file == &path { ROLES[0] } else { ROLES[1] })
            .collect::<Vec<_>>()
    };
    match exported {
        Ok(receipt) => result.published = report_published(&receipt.files),
        Err(failure) => {
            result.published = report_published(&failure.published);
            return abort(result, staged);
        }
    }
    if result.published.len() != 2 || cancellation.is_cancelled() || !audit_ok() {
        return abort(result, staged);
    }
    let completion = ReportCompletion {
        run_status: report.summary().run_status,
        truncated: false,
    };
    for (role, guard) in ROLES[2..].iter().zip(std::mem::take(&mut staged)) {
        match guard.complete(completion) {
            Ok(AtomicOutputOutcome::Published) => result.published.push(role),
            Ok(AtomicOutputOutcome::Unpublished { .. }) => return result,
            Err(error) => {
                // A rename followed by a failed sync is still on disk.
                if error.output_was_published() {
                    result.published.push(role);
                }
                return result;
            }
        }
    }
    result.complete = result.published.len() == ROLES.len();
    result
}

/// Drops what is still staged; a cleanup failure changes nothing published.
fn abort(result: Publication, staged: Vec<AtomicReportFile>) -> Publication {
    for guard in staged {
        let _ = guard.abort();
    }
    result
}

/// Streams the private diffs into the staged file, honouring cancellation.
pub(super) fn copy(
    from: &mut File,
    to: &mut dyn Write,
    cancellation: &CancellationToken,
) -> Result<(), ReportError> {
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        if cancellation.is_cancelled() {
            return Err(ReportError::PreviousFailure);
        }
        let read = from.read(&mut buffer).map_err(ReportError::Write)?;
        if read == 0 {
            return to.flush().map_err(ReportError::Write);
        }
        to.write_all(&buffer[..read]).map_err(ReportError::Write)?;
    }
}

#[cfg(test)]
mod tests;
