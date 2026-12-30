//! Binary-only adapter. No CLI symbols are exported from the library.
mod args;
mod exit_code;
mod italian;
mod paths;
mod signal;

mod bundle;
mod command;
mod error_spool;
mod historical;
mod resource_budget;
mod review_input;
mod tooling;

use std::io::Write;

/// Parsing stays separate from execution; every technical failure maps to 1.
pub fn run() -> u8 {
    italian::install_panic_message();
    let args = match args::parse(std::env::args_os()) {
        Ok(args) => args,
        Err(error) => {
            let code = exit_code::from_parse_error(&error);
            let text = italian::parse_error(&error);
            let written = if error.use_stderr() {
                std::io::stderr().write_all(text.as_bytes())
            } else {
                std::io::stdout().write_all(text.as_bytes())
            };
            return if written.is_ok() {
                code
            } else {
                exit_code::TECHNICAL
            };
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
            tooling::schema_list(root, &mut italian::screen(std::io::stdout().lock())).map(|()| 0)
        }
        args::CliCommand::ReferenceList(args) => {
            tooling::reference_list(args, &mut italian::screen(std::io::stdout().lock()))
                .map(|()| 0)
        }
        args::CliCommand::StructuralImport(args) => tooling::structural_import(args).map(|()| 0),
        args::CliCommand::SchemaImport(args) => {
            tooling::schema_import(args, &mut italian::screen(std::io::stderr().lock())).map(|()| 0)
        }
    };
    match result {
        Ok(code) => code,
        Err(error) => {
            // eprintln! panics when stderr itself is what failed (T-UR-172):
            // the exit code still has to say it.
            let _ = writeln!(
                std::io::stderr(),
                "comando non riuscito: {}{}{}",
                italian::failure(error.as_ref()),
                bom_advice(error.as_ref()),
                tree_advice(error.as_ref())
            );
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

/// Why a reference tree is not trusted (D10, T-UR-088): the outer messages say
/// only that its preparation, or the budget preflight, failed. The deployment
/// problem is named without paths.
fn tree_advice(error: &(dyn std::error::Error + 'static)) -> String {
    use lintra::{FilesystemReferenceError, ReferenceTreeViolation};
    std::iter::successors(Some(error), |error| error.source())
        .find_map(|error| {
            // An I/O error answers `source` with the cause of what it wraps.
            let wrapped = error
                .downcast_ref::<std::io::Error>()
                .and_then(|error| error.get_ref()?.downcast_ref());
            let Some(FilesystemReferenceError::UntrustedTree { violation, .. }) =
                wrapped.or_else(|| error.downcast_ref())
            else {
                return None;
            };
            let reason = match violation {
                ReferenceTreeViolation::UntrustedOwner => "appartiene a un altro account del sistema",
                ReferenceTreeViolation::SharedMutation => {
                    "altri account del sistema possono modificarla"
                }
                ReferenceTreeViolation::SecurityInspection => {
                    "proprietario e permessi non si possono verificare"
                }
                ReferenceTreeViolation::UnsupportedAcl => {
                    "i suoi permessi non sono interpretabili"
                }
            };
            Some(format!(
                ": la cartella dei dati di riferimento non è attendibile, {reason}. \
                 Usare una copia locale controllata o far correggere i permessi, e ripetere il comando"
            ))
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
