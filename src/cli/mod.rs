//! Binary-only adapter. No CLI symbols are exported from the library.
mod args;
mod exit_code;
mod paths;
mod signal;

mod bundle;
mod command;
mod error_spool;
mod historical;
mod resource_budget;
mod review_input;
mod tooling;

/// Parsing stays separate from execution; every technical failure maps to 1.
pub fn run() -> u8 {
    let args = match args::parse(std::env::args_os()) {
        Ok(args) => args,
        Err(error) => {
            let code = exit_code::from_parse_error(&error);
            if error.print().is_err() {
                return exit_code::TECHNICAL;
            }
            return code;
        }
    };
    quiet_workbook_panics();
    let result = match args {
        args::CliCommand::Validate(args) => command::validate(*args).map(exit_code::from_status),
        args::CliCommand::HistoryInit(args) => historical::initialize(args).map(|()| 0),
        args::CliCommand::HistoryCheck(args) => historical::check(args).map(|()| 0),
        args::CliCommand::Historical(args) => {
            historical::validate(*args).map(exit_code::from_status)
        }
        args::CliCommand::SchemaLint(args) => command::schema_lint(args),
        args::CliCommand::SchemaList(root) => {
            tooling::schema_list(root, &mut std::io::stdout().lock()).map(|()| 0)
        }
        args::CliCommand::ReferenceList(args) => {
            tooling::reference_list(args, &mut std::io::stdout().lock()).map(|()| 0)
        }
        args::CliCommand::StructuralImport(args) => tooling::structural_import(args).map(|()| 0),
        args::CliCommand::SchemaImport(args) => {
            tooling::schema_import(args, &mut std::io::stderr().lock()).map(|()| 0)
        }
    };
    match result {
        Ok(code) => code,
        Err(error) => {
            eprintln!("command failed: {error}{}", bom_advice(error.as_ref()));
            exit_code::TECHNICAL
        }
    }
}

/// The workbook library reports a full disk as a panic, which the writer turns
/// into an error (T-UR-093): only that error belongs on the terminal.
fn quiet_workbook_panics() {
    let report = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if !info
            .location()
            .is_some_and(|place| place.file().contains("rust_xlsxwriter"))
        {
            report(info);
        }
    }));
}

/// What to do about a rejected BOM (DEC-12): the outer messages name only the
/// phase that failed, and the cause is further down the chain.
fn bom_advice(error: &(dyn std::error::Error + 'static)) -> String {
    std::iter::successors(Some(error), |error| error.source())
        .find_map(|error| match error.downcast_ref() {
            Some(lintra::InputError::BomRejected(kind)) => Some(format!(
                ": il file inizia con un BOM {kind}, che Lintra non accetta. \
                 Salvarlo senza BOM, nella codifica indicata con --encoding, e ripetere il comando"
            )),
            _ => None,
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
