//! Optional CLI soft-budget adapter. No prompts are inferred from noninteractive
//! stdin; --proceed-over-budget is the explicit decision for this invocation.
use super::{args::ValidateArgs, bundle::SelectedBundle};
use lintra::*;
use std::{
    error::Error,
    fs::File,
    io::{self, Read, Write},
    path::Path,
};

/// A named pipe or a device could keep the read waiting before the token is
/// ever polled (T-UR-171): only a regular file is opened, as for the inputs.
fn read_regular(path: &Path) -> Result<Vec<u8>, ResourcePreflightError> {
    if !std::fs::metadata(path)?.is_file() {
        return Err(ResourcePreflightError::NotRegularFile);
    }
    let mut file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(ResourcePreflightError::NotRegularFile);
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(bytes)
}

pub(super) fn prepare(
    args: &ValidateArgs,
    selected: &SelectedBundle,
    cancellation: &CancellationToken,
) -> Result<Option<AcceptedResourcePreflight>, Box<dyn Error>> {
    let Some(path) = &args.resource_budget else {
        return Ok(None);
    };
    if cancellation.is_cancelled() {
        return Err(ResourcePreflightError::Cancelled.into());
    }
    // The desktop app's parser, so one file serves both (docs/RESOURCE_BUDGETS.md).
    let budget = ResourceBudget::parse(&read_regular(path)?)?;
    // The measure reads every input: a Full request the run would refuse for its
    // traces or parameters is refused before that (T-UR-174).
    if args.request.mode == ValidationMode::Full {
        selected
            .service
            .check_full_request(&args.request, &args.parameters)?;
    }
    // The same source the run's preparer reads: the snapshot that answered the
    // key, otherwise the external reference root.
    let references = match &selected.embedded {
        #[cfg(feature = "embedded-bundle")]
        Some(bundle) => ResourceReferenceSource::Embedded(bundle),
        #[cfg(not(feature = "embedded-bundle"))]
        Some(never) => match *never {},
        None => match selected.roots.get(1) {
            Some(root) => ResourceReferenceSource::Filesystem(root),
            None => return Err(io::Error::other("selected reference source is unavailable").into()),
        },
    };
    let prepared = selected.service.resource_preflight(
        args.request.clone(),
        references,
        &budget,
        cancellation,
    )?;
    if prepared.audit().requires_confirmation() {
        writeln!(
            io::stderr().lock(),
            "Avviso: budget operativo soft superato. Annulla o scegli Procedi comunque con --proceed-over-budget per questa richiesta."
        )?;
    }
    let accepted = prepared.accept(args.proceed_over_budget)?;
    // Only aggregate counters and the decision escape: no file names, hashes,
    // measurement-source text, raw records or patient identifiers in this log.
    serde_json::to_writer(io::stderr().lock(), &accepted.audit())?;
    writeln!(io::stderr().lock())?;
    Ok(Some(accepted))
}
