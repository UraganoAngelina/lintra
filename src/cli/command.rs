//! Wire public application/report APIs. No normative rule belongs in this adapter.
use super::{args::ValidateArgs, error_spool::ErrorSpool, paths};
use lintra::*;
use std::{
    error::Error,
    fmt, fs,
    io::{self, BufReader, Write},
    path::{Path, PathBuf},
};

type Failure = Box<dyn Error>;

/// Retain the upstream failure as well as every explicit cleanup failure.
/// Drop remains a last resort, rather than hiding a failed abort operation.
#[derive(Debug)]
struct FailedRun {
    primary: Failure,
    cleanup: Vec<ReportError>,
    /// Outputs visible at their destination, when the failure came while they
    /// were being published.
    published: Option<usize>,
}
impl fmt::Display for FailedRun {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&super::italian::failure(self.primary.as_ref()))?;
        if let Some(count) = self.published {
            write!(f, "; report già pubblicati: {count}")?;
        }
        for error in &self.cleanup {
            write!(
                f,
                "; eliminazione dei file temporanei non riuscita: {error}"
            )?;
        }
        Ok(())
    }
}
impl Error for FailedRun {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.primary.as_ref())
    }
}
/// Always attempt both aborts, even when the first fails. No old destination is
/// removed and the original error never becomes a successful validation outcome.
pub(super) fn abort(
    errors: Option<ErrorSpool>,
    outputs: Vec<AtomicReportFile>,
    primary: Failure,
) -> Failure {
    let mut cleanup: Vec<_> = outputs
        .into_iter()
        .filter_map(|output| output.abort().err())
        .collect();
    if let Some(errors) = errors
        && let Err(error) = errors.abort()
    {
        cleanup.push(error);
    }
    Box::new(FailedRun {
        primary,
        cleanup,
        published: None,
    })
}
/// Publish the outputs one by one, in this order. Each is atomic, the set is
/// not: a failure says how many are already visible, the one whose durability
/// could not be confirmed included (D15, T-UR-173), and aborts the others.
pub(super) fn publish(
    errors: ErrorSpool,
    reports: Vec<AtomicReportFile>,
    completion: ReportCompletion,
) -> Result<(), Failure> {
    let mut reports = reports.into_iter();
    let mut published = 0;
    let mut result = errors.complete(completion);
    loop {
        match result {
            Ok(AtomicOutputOutcome::Published) => published += 1,
            Ok(AtomicOutputOutcome::Unpublished { .. }) => {}
            Err(error) => {
                published += usize::from(error.output_was_published());
                return Err(Box::new(FailedRun {
                    primary: error.into(),
                    cleanup: reports.filter_map(|r| r.abort().err()).collect(),
                    published: Some(published),
                }));
            }
        }
        let Some(report) = reports.next() else {
            return Ok(());
        };
        result = report.complete(completion);
    }
}
fn invalid(message: &'static str) -> Failure {
    io::Error::new(io::ErrorKind::InvalidInput, message).into()
}
/// Controlled cancellation remains exit130 unless cleanup itself fails. All
/// guards are explicitly aborted and every cleanup error is retained.
pub(super) fn discard(errors: ErrorSpool, outputs: Vec<AtomicReportFile>) -> Result<(), Failure> {
    let mut cleanup: Vec<_> = outputs
        .into_iter()
        .filter_map(|report| report.abort().err())
        .collect();
    if let Err(error) = errors.abort() {
        cleanup.push(error);
    }
    if cleanup.is_empty() {
        Ok(())
    } else {
        Err(Box::new(FailedRun {
            primary: io::Error::other("eliminazione dei file del report annullato non riuscita")
                .into(),
            cleanup,
            published: None,
        }))
    }
}
/// Resolve an existing target (including symlinks), or its existing parent for
/// a new filename. Missing parents remain technical errors; none are created.
pub(super) fn resolved(path: &Path) -> io::Result<PathBuf> {
    match fs::canonicalize(path) {
        Ok(path) => Ok(path),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let name = path.file_name().ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "manca il nome del file di output",
                )
            })?;
            let parent = path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            Ok(fs::canonicalize(parent)?.join(name))
        }
        Err(error) => Err(error),
    }
}
/// Protect input and the selected bundle from both final destinations and part
/// filenames. Cross-output part collisions would otherwise depend on write order.
pub(super) fn check_outputs(
    args: &ValidateArgs,
    roots: &[PathBuf],
    manifest: Option<&Path>,
    extra_destinations: &[PathBuf],
    protected_inputs: &[PathBuf],
) -> Result<(), Failure> {
    let inputs = match &args.request.scope {
        ValidationScope::Trace(input) => vec![input],
        ValidationScope::Flow(flow) => flow.traces.iter().collect(),
    };
    let mut inputs = inputs
        .into_iter()
        .map(|input| {
            let InputSource::Path(path) = &input.source;
            fs::canonicalize(path)
        })
        .collect::<Result<Vec<_>, _>>()?;
    for input in protected_inputs {
        inputs.push(fs::canonicalize(input)?);
    }
    if let Some(manifest) = manifest {
        inputs.push(fs::canonicalize(manifest)?);
    }
    let roots = roots
        .iter()
        .map(fs::canonicalize)
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen = Vec::new();
    for destination in args
        .errors
        .iter()
        .chain(std::iter::once(&args.summary))
        .chain(args.xlsx.iter())
        .chain(args.csv.iter())
        .chain(extra_destinations.iter())
    {
        let mut part = destination.as_os_str().to_os_string();
        part.push(".part");
        for path in [destination.clone(), PathBuf::from(part)] {
            let path = resolved(&path)?;
            if inputs.contains(&path)
                || roots.iter().any(|root| path.starts_with(root))
                || seen.contains(&path)
            {
                return Err(invalid(
                    "i file di output devono essere distinti fra loro e fuori dall’input e dalla cartella dati",
                ));
            }
            seen.push(path);
        }
    }
    Ok(())
}

/// Same application policy for ordinary and historical report outputs. Only
/// user-selected output files are assessed: the private internal error spool
/// for XLSX-only commands is not an export destination. No path is logged.
pub(super) fn authorize_report_outputs(
    args: &ValidateArgs,
    extra: &[PathBuf],
) -> Result<(Vec<PathBuf>, AuthorizedReportDestinations), Failure> {
    let paths: Vec<_> = args
        .errors
        .iter()
        .chain(std::iter::once(&args.summary))
        .chain(args.xlsx.iter())
        .chain(args.csv.iter())
        .chain(extra.iter())
        .cloned()
        .collect();
    let assessment = ReportDestinationAssessment::inspect(&paths)?;
    let permission = if assessment.requires_confirmation() {
        if !args.allow_shared_export {
            return Err(invalid(
                "la destinazione del report è remota, condivisa o non determinabile: controlla chi può accedere alla cartella e conferma questo comando con --allow-shared-export",
            ));
        }
        let permission = assessment.acknowledge_warning();
        let receipt = permission.receipt();
        let stderr = io::stderr();
        let mut log = super::italian::screen(stderr.lock());
        writeln!(
            log,
            "{}",
            serde_json::json!({
                "event":"export_destination_confirmed",
                "local_files":receipt.local_files,
                "remote_files":receipt.remote_files,
                "undetermined_files":receipt.undetermined_files,
                "warning_acknowledged":receipt.warning_acknowledged,
            })
        )?;
        log.flush()?;
        permission
    } else {
        assessment.allow_local()?
    };
    permission.verify_unchanged(&paths)?;
    Ok((paths, permission))
}
/// The real service is composed with streaming JSONL and a separate summary.
/// Publication is atomic per file, as in T-P5-06; this is not a two-file transaction.
pub fn validate(args: ValidateArgs) -> Result<RunStatus, Failure> {
    let cancellation = super::signal::install()?;
    validate_with_token(args, &cancellation, &mut io::stdout().lock())
}
/// A run cancelled before it started has no summary to render, but the operator
/// is told the same two things on the same stream (T-UR-175).
fn cancelled_before_run(output: &mut dyn Write) -> Result<RunStatus, Failure> {
    writeln!(output, "Result: CANCELLED")?;
    writeln!(
        output,
        "Validazione annullata prima dell'avvio: i risultati sono incompleti."
    )?;
    output.flush()?;
    Ok(RunStatus::Cancelled)
}
/// Keep signal registration outside execution so tests can exercise the exact
/// filesystem/service path with a controlled cooperative token on either OS.
fn validate_with_token(
    args: ValidateArgs,
    cancellation: &CancellationToken,
    output: &mut dyn Write,
) -> Result<RunStatus, Failure> {
    let exe = std::env::current_exe()?;
    let source = paths::resolve_bundle_source(&args.dirs, &paths::SystemEnv, &exe)?;
    let selected = super::bundle::compose(&args, source)?;
    let protected_configuration = args.resource_budget.iter().cloned().collect::<Vec<_>>();
    check_outputs(
        &args,
        &selected.roots,
        selected.manifest_path.as_deref(),
        &[],
        &protected_configuration,
    )?;
    let resources = match super::resource_budget::prepare(&args, &selected, cancellation) {
        Err(error)
            if matches!(
                error.downcast_ref::<ResourcePreflightError>(),
                Some(ResourcePreflightError::Cancelled)
            ) =>
        {
            return cancelled_before_run(output);
        }
        other => other?,
    };
    let service = selected.service;
    if cancellation.is_cancelled() {
        return cancelled_before_run(output);
    }
    let (export_paths, export_permission) = authorize_report_outputs(&args, &[])?;
    let mut errors = ErrorSpool::create(args.errors.as_deref())?;
    let mut summary =
        match AtomicReportFile::create_replacing(&args.summary, PartialOutputPolicy::Delete) {
            Ok(output) => output,
            Err(error) => return Err(abort(Some(errors), vec![], error.into())),
        };
    let mut xlsx = match &args.xlsx {
        Some(path) => match AtomicReportFile::create_replacing(path, PartialOutputPolicy::Delete) {
            Ok(output) => Some(output),
            Err(error) => return Err(abort(Some(errors), vec![summary], error.into())),
        },
        None => None,
    };
    // Published before XLSX, which stays the last fallible action (below).
    let mut csv = match &args.csv {
        Some(path) => match AtomicReportFile::create_replacing(path, PartialOutputPolicy::Delete) {
            Ok(output) => Some(output),
            Err(error) => {
                let mut reports = vec![summary];
                reports.extend(xlsx);
                return Err(abort(Some(errors), reports, error.into()));
            }
        },
        None => None,
    };
    let result = (|| -> Result<ValidationRunOutcome, Failure> {
        if let Some(resources) = &resources {
            resources.verify_unchanged(&service, &args.request, cancellation)?;
        }
        // One write per diagnostic straight to the file cost the CLI 17-50x the
        // desktop on the same bytes (U-PERF-02); finish() flushes and reports errors.
        let mut sink = JsonlSink::new(io::BufWriter::new(errors.writer()));
        let stderr = io::stderr();
        let mut log = super::italian::screen(stderr.lock());
        let mut log_result = Ok(());
        // These fixed structured events contain no record, path or identifier.
        // Observer I/O cannot return through its trait: latch it and check before
        // publishing. This preserves errors without adding a core logging dependency.
        let mut progress = |event| {
            let event = match event {
                ProgressEvent::RunStarted => "run_started",
                ProgressEvent::TraceStarted { .. } => "trace_started",
                ProgressEvent::TraceCompleted { .. } => "trace_completed",
                ProgressEvent::RunCompleted => "run_completed",
                _ => return,
            };
            if log_result.is_ok() {
                log_result = writeln!(log, "{{\"event\":\"{event}\"}}");
            }
        };
        let outcome = service.validate_with_parameters(
            args.request,
            args.parameters,
            &mut sink,
            &mut progress,
            cancellation,
        )?;
        sink.finish()?;
        log_result?;
        log.flush()?;
        write_run_summary_with_bundle(summary.writer(), &outcome.summary, &selected.audit)?;
        // Human output uses its own stream. A broken pipe is a technical error
        // and must be observed while both report guards can still be aborted.
        let mut human = HumanReadableSink::new(&mut *output);
        human.on_summary(&outcome.summary)?;
        human.finish()?;
        if outcome.status != RunStatus::Cancelled
            && !outcome.summary.truncated
            && let Some(workbook) = xlsx.as_mut()
        {
            let reader = BufReader::new(errors.reader()?);
            XlsxReportWriter::new().write(reader, &outcome.summary, workbook.writer_send())?;
        }
        if let Some(csv) = csv.as_mut() {
            write_csv(&mut errors, &outcome.summary, csv)?;
        }
        Ok(outcome)
    })();
    let outcome = match result {
        Ok(outcome) => outcome,
        Err(error) => {
            let mut reports = vec![summary];
            reports.extend(csv);
            reports.extend(xlsx);
            if matches!(
                error.downcast_ref::<ResourcePreflightError>(),
                Some(ResourcePreflightError::Cancelled)
            ) {
                discard(errors, reports)?;
                return cancelled_before_run(output);
            }
            return Err(abort(Some(errors), reports, error));
        }
    };
    let completion = ReportCompletion {
        run_status: outcome.status,
        truncated: outcome.summary.truncated,
    };
    // XLSX last: a failure of the others cannot leave a new definitive workbook.
    let mut reports = vec![summary];
    reports.extend(csv);
    reports.extend(xlsx);
    if completion.run_status != RunStatus::Cancelled
        && !completion.truncated
        && let Err(error) = export_permission.verify_unchanged(&export_paths)
    {
        return Err(abort(Some(errors), reports, error.into()));
    }
    publish(errors, reports, completion)?;
    Ok(outcome.status)
}

/// The GUI's CSV export path (`report::export`): the canonical JSONL replayed
/// into `CsvSink`, so both write the same bytes for the same run. Skipped for a
/// cancelled or truncated run, as XLSX: the guard is then never published.
///
/// Runs only after `RunCompleted`, which fixes the outcome (T-P8-05): a signal
/// arriving now must not turn a finished run into a technical failure, so the
/// replay gets a token nobody cancels, as the XLSX writer has none. Real I/O
/// and integrity errors of the replay still fail the command.
pub(super) fn write_csv(
    errors: &mut ErrorSpool,
    summary: &ValidationSummary,
    output: &mut AtomicReportFile,
) -> Result<(), Failure> {
    if summary.run_status == RunStatus::Cancelled || summary.truncated {
        return Ok(());
    }
    let mut sink = CsvSink::new(io::BufWriter::new(output.writer_send()))?;
    replay_canonical_report(
        BufReader::new(errors.reader()?),
        summary,
        &mut sink,
        &CancellationToken::default(),
    )?;
    sink.finish()?;
    Ok(())
}

/// Lint follows the same repository/registry/compiler path as validate. Loading
/// or compilation failures are tooling errors (1), never record violations (2).
/// The issue sequence is retained verbatim; the CLI does not infer new rules.
pub fn schema_lint(args: super::args::LintArgs) -> Result<u8, Failure> {
    use std::sync::Arc;
    let registry = SchemaRegistry::new(
        Arc::new(FileSystemSchemaRepository::new(args.schema_root)?),
        SchemaCompiler,
        args.encoding,
    );
    let stdout = io::stdout();
    let mut output = super::italian::screen(stdout.lock());
    let code = match registry.resolve_with_hash(&args.key) {
        Ok(resolved) => {
            for issue in resolved.warnings() {
                writeln!(output, "{}", super::tooling::issue_json(issue))?;
            }
            writeln!(
                output,
                "{}",
                serde_json::json!({"result": "VALID", "scope": "compiler_supported_subset"})
            )?;
            0
        }
        Err(SchemaResolutionError::Compilation(error)) => {
            for issue in &error.issues {
                writeln!(output, "{}", super::tooling::issue_json(issue))?;
            }
            writeln!(
                output,
                "{}",
                serde_json::json!({"result": "INVALID", "issues": error.issues.len()})
            )?;
            1
        }
        Err(error) => return Err(error.into()),
    };
    output.flush()?;
    Ok(code)
}

#[cfg(test)]
mod cancellation_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    /// Exercise the same adapter with an already-cancelled token. No OS signal
    /// is needed on Windows to verify status 130 and atomic output preservation.
    #[test]
    fn controlled_cancellation_never_publishes_complete_reports() {
        for (persistent, budget_enabled) in [(false, false), (true, false), (true, true)] {
            let root = std::env::temp_dir().join(format!(
                "lintra cancelled {} {}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            fs::create_dir_all(root.join("schemas/SYNTHETIC/v1")).unwrap();
            fs::create_dir(root.join("reference-data")).unwrap();
            fs::write(
                root.join("schemas/SYNTHETIC/v1/flow.json"),
                include_bytes!("../../tests/fixtures/application/schema.json"),
            )
            .unwrap();
            fs::write(root.join("input.txt"), b"001A  \n").unwrap();
            fs::write(root.join("errors.jsonl"), b"old errors").unwrap();
            fs::write(root.join("summary.json"), b"old summary").unwrap();
            fs::write(root.join("report.xlsx"), b"old workbook").unwrap();
            fs::write(root.join("budget.json"), br#"{"version":1,"measurement_source":"synthetic cancellation probe","input_bytes":1,"reference_bytes":null}"#).unwrap();
            let args = ValidateArgs {
                allow_shared_export: false,
                resource_budget: budget_enabled.then(|| root.join("budget.json")),
                proceed_over_budget: budget_enabled,
                bundle_manifest: None,
                reference_policy: DatasetPreparationPolicy::ContinueWithAvailableEvidence,
                dirs: paths::CliDirs {
                    schema_dir: Some(root.join("schemas")),
                    reference_data_dir: Some(root.join("reference-data")),
                },
                parameters: std::collections::BTreeMap::new(),
                request: ValidationRequest {
                    schema_key: SchemaKey {
                        flow_id: FlowId("SYNTHETIC".into()),
                        version: SchemaVersion("v1".into()),
                    },
                    scope: ValidationScope::Trace(TraceValidationInput {
                        trace_id: TraceId("T1".into()),
                        source: InputSource::Path(root.join("input.txt")),
                    }),
                    mode: ValidationMode::LocalOnly,
                    options: ValidationOptions {
                        record_length_policy: RecordLengthPolicy::StrictSkipRecord,
                        newline_policy: NewlinePolicy::AutoLfOrCrlf,
                        max_errors: None,
                    },
                },
                encoding: RawResolvedEncoding::Utf8,
                errors: persistent.then(|| root.join("errors.jsonl")),
                xlsx: Some(root.join("report.xlsx")),
                csv: None,
                summary: root.join("summary.json"),
            };
            let cancellation = CancellationToken::default();
            cancellation.cancel();
            let mut stdout = Vec::new();
            let status = validate_with_token(args, &cancellation, &mut stdout).unwrap();
            // T-UR-175: nothing ran, and the operator is told so all the same.
            let stdout = String::from_utf8(stdout).unwrap();
            assert!(stdout.starts_with("Result: CANCELLED\n"), "{stdout}");
            assert!(stdout.contains("risultati sono incompleti"), "{stdout}");
            assert_eq!(super::super::exit_code::from_status(status), 130);
            assert_eq!(fs::read(root.join("errors.jsonl")).unwrap(), b"old errors");
            assert_eq!(fs::read(root.join("summary.json")).unwrap(), b"old summary");
            assert!(!root.join("errors.jsonl.part").exists());
            assert!(!root.join("summary.json.part").exists());
            assert_eq!(fs::read(root.join("report.xlsx")).unwrap(), b"old workbook");
            assert!(!root.join("report.xlsx.part").exists());
            fs::remove_dir_all(root).unwrap();
        }
    }
}
