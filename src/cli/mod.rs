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
            eprintln!("comando non riuscito: {}", italian::failure(error.as_ref()));
            exit_code::TECHNICAL
        }
    }
}

#[cfg(test)]
mod tests;
