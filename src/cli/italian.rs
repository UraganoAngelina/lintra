//! Everything the terminal shows in Italian that does not come from a string of
//! ours: help and argument errors of clap, operating-system and JSON errors,
//! panics, and the two words an operator types.
use clap::error::{ContextKind, ContextValue, ErrorKind};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    error::Error,
    io::{self, IsTerminal, Write},
    sync::LazyLock,
};

/// Fixed phrases of clap 4.6, longest first: a phrase may contain a later one.
const PHRASES: [(&str, &str); 14] = [
    (
        "Print this message or the help of the given subcommand(s)",
        "Mostra questo aiuto o quello del comando indicato",
    ),
    ("Print version", "Mostra la versione"),
    ("Print help", "Mostra l’aiuto"),
    ("Usage:", "Uso:"),
    ("Commands:", "Comandi:"),
    ("Arguments:", "Argomenti:"),
    ("Options:", "Opzioni:"),
    ("[OPTIONS]", "[OPZIONI]"),
    ("<COMMAND>", "<COMANDO>"),
    ("[COMMAND]", "[COMANDO]"),
    ("[possible values: ", "[valori ammessi: "),
    ("[default: ", "[predefinito: "),
    ("[aliases: ", "[anche: "),
    ("[alias: ", "[anche: "),
];
fn phrases(text: &str) -> String {
    PHRASES
        .iter()
        .fold(text.to_owned(), |text, (from, to)| text.replace(from, to))
}

/// Help and version as clap lays them out; an argument error in our own words,
/// built from its typed context and never from clap's English sentence.
pub fn parse_error(error: &clap::Error) -> String {
    if !error.use_stderr() || error.kind() == ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand {
        return phrases(&error.render().to_string());
    }
    let context = |kind| match error.get(kind) {
        Some(ContextValue::String(text)) => text.clone(),
        Some(ContextValue::Strings(list)) => list.join(", "),
        _ => String::new(),
    };
    let argument = context(ContextKind::InvalidArg);
    let value = context(ContextKind::InvalidValue);
    let message = match error.kind() {
        // Raised by `args` itself: already one Italian sentence, without context.
        _ if error.context().next().is_none() => {
            let text = error.render().to_string();
            text.trim_start_matches("error: ").trim().to_owned()
        }
        ErrorKind::InvalidValue | ErrorKind::ValueValidation if value.is_empty() => {
            format!("manca il valore di {argument}")
        }
        ErrorKind::InvalidValue | ErrorKind::ValueValidation => {
            format!("valore «{value}» non valido per {argument}")
        }
        ErrorKind::UnknownArgument => format!("argomento non riconosciuto: {argument}"),
        ErrorKind::InvalidSubcommand => format!(
            "comando non riconosciuto: {}",
            context(ContextKind::InvalidSubcommand)
        ),
        ErrorKind::MissingRequiredArgument => format!("argomenti obbligatori mancanti: {argument}"),
        ErrorKind::MissingSubcommand => "manca il comando".into(),
        ErrorKind::ArgumentConflict => match context(ContextKind::PriorArg) {
            prior if prior.is_empty() || prior == argument => {
                format!("{argument} è indicato più di una volta")
            }
            prior => format!("{argument} non si può usare insieme a {prior}"),
        },
        ErrorKind::TooManyValues | ErrorKind::TooFewValues | ErrorKind::WrongNumberOfValues => {
            format!("numero di valori non valido per {argument}")
        }
        ErrorKind::NoEquals => format!("{argument} richiede il segno ="),
        ErrorKind::InvalidUtf8 => "un argomento non è in UTF-8".into(),
        _ => "argomenti non validi".into(),
    };
    let mut text = format!("errore: {message}\n");
    let allowed = context(ContextKind::ValidValue);
    if !allowed.is_empty() {
        text += &format!("  valori ammessi: {allowed}\n");
    }
    if let Some(ContextValue::StyledStr(usage)) = error.get(ContextKind::Usage) {
        text += &format!("\n{}\n", phrases(&usage.to_string()));
    }
    text + "\nPer l’aiuto usa --help.\n"
}

/// The text of a failure. The operating system, serde_json and ctrlc speak
/// English: they are named by kind, with the system code or the position.
pub fn failure(error: &(dyn Error + 'static)) -> String {
    if let Some(error) = error.downcast_ref::<serde_json::Error>() {
        let what = match error.classify() {
            serde_json::error::Category::Data => "JSON con un contenuto non previsto",
            _ => "JSON non valido",
        };
        return format!(
            "{what} alla riga {}, colonna {}",
            error.line(),
            error.column()
        );
    }
    if error.is::<ctrlc::Error>() {
        return "impossibile attivare l’interruzione con Ctrl+C".into();
    }
    let Some(system) = error.downcast_ref::<io::Error>() else {
        return error.to_string();
    };
    if let Some(inner) = system.get_ref() {
        return failure(inner);
    }
    let text = match system.kind() {
        io::ErrorKind::NotFound => "file o cartella non trovati",
        io::ErrorKind::PermissionDenied => "permesso negato",
        io::ErrorKind::AlreadyExists => "il file esiste già",
        io::ErrorKind::IsADirectory => "è richiesto un file, non una cartella",
        io::ErrorKind::NotADirectory => "è richiesta una cartella",
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => "spazio su disco esaurito",
        io::ErrorKind::ReadOnlyFilesystem => "il disco è in sola lettura",
        io::ErrorKind::BrokenPipe => "il programma che riceve l’output si è chiuso",
        io::ErrorKind::InvalidFilename => "nome di file non valido",
        io::ErrorKind::ResourceBusy => "file in uso",
        io::ErrorKind::OutOfMemory => "memoria insufficiente",
        io::ErrorKind::UnexpectedEof => "file terminato prima del previsto",
        io::ErrorKind::InvalidData => "contenuto del file non valido",
        _ => "errore del sistema operativo",
    };
    match system.raw_os_error() {
        Some(code) => format!("{text} (codice di sistema {code})"),
        None => text.into(),
    }
}

/// A defect of the program, not of the data: where it happened, no English.
pub fn install_panic_message() {
    std::panic::set_hook(Box::new(|info| {
        let place = info.location().map(ToString::to_string).unwrap_or_default();
        eprintln!("errore interno di Lintra ({place}): segnalalo a chi mantiene il programma");
    }));
}

/// The engine's token starts with APPROVE (IPC v1); the operator reads and types
/// APPROVA, or ANNULLA.
pub fn shown_confirmation(token: &str) -> String {
    token.replacen("APPROVE ", "APPROVA ", 1)
}
pub fn typed_confirmation(text: String) -> String {
    match text.strip_prefix("APPROVA ") {
        Some(rest) => format!("APPROVE {rest}"),
        None if text == "ANNULLA" => "ABORT".into(),
        None => text,
    }
}

#[derive(Deserialize)]
struct Terms {
    keys: BTreeMap<String, String>,
    enumerated: Vec<String>,
    values: BTreeMap<String, String>,
}
/// Words of the documents printed here, then those of the summary sheet.
static TERMS: LazyLock<[Terms; 2]> = LazyLock::new(|| {
    [
        include_str!("screen_terms.json"),
        include_str!("../report/summary_terms.json"),
    ]
    .map(|text| serde_json::from_str(text).expect("vocabolario valido, compilato nel programma"))
});
fn label(key: &str) -> Option<String> {
    let mut terms = TERMS.iter();
    terms.find_map(|terms| terms.keys.get(key).map(|text| text.replace('_', " ")))
}
/// None: a word that should have a translation and has not.
fn scalar(key: &str, value: &Value) -> Option<String> {
    Some(match value {
        Value::String(text) if key == "confirmation" => shown_confirmation(text),
        Value::String(text) if TERMS.iter().any(|t| t.enumerated.iter().any(|k| k == key)) => TERMS
            .iter()
            .find_map(|terms| terms.values.get(text))?
            .clone(),
        Value::String(text) => text.clone(),
        Value::Bool(true) => "sì".into(),
        Value::Bool(false) => "no".into(),
        Value::Null => "assente".into(),
        Value::Array(items) => {
            let items: Option<Vec<_>> = items.iter().map(|item| scalar(key, item)).collect();
            let items = items?;
            if items.is_empty() {
                "nessuno".into()
            } else {
                items.join(", ")
            }
        }
        other => other.to_string(),
    })
}
fn describe(
    value: &Value,
    parent: &str,
    indent: &str,
    out: &mut String,
    missing: &mut Vec<String>,
) {
    let nested = |value: &Value| match value {
        Value::Object(map) => !map.is_empty(),
        Value::Array(items) => items.iter().any(|item| item.is_object() || item.is_array()),
        _ => false,
    };
    let parent_is_list = value.is_array();
    // The keys of these three are data.
    let data = ["parameters", "errors_by_code", "reference_data_versions"].contains(&parent);
    let children: Vec<(&str, &Value)> = match value {
        Value::Object(map) => map
            .iter()
            .map(|(key, value)| (key.as_str(), value))
            .collect(),
        Value::Array(items) => items.iter().map(|item| (parent, item)).collect(),
        _ => vec![],
    };
    for (index, (key, value)) in children.into_iter().enumerate() {
        let name = match parent_is_list {
            true => Some(format!("{}", index + 1)),
            false if data => Some(key.into()),
            false => label(key),
        };
        let name = name.unwrap_or_else(|| {
            missing.push(key.into());
            key.into()
        });
        if nested(value) {
            *out += &format!("{indent}{name}:\n");
            describe(value, key, &format!("{indent}  "), out, missing);
        } else {
            let text = scalar(key, value).unwrap_or_else(|| {
                missing.push(format!("{key}={value}"));
                value.to_string()
            });
            *out += &format!("{indent}{name}: {text}\n");
        }
    }
}
/// A JSON line of ours as a person reads it; any other line stays as it is.
fn readable(line: &str) -> (String, Vec<String>) {
    let (mut out, mut missing) = (String::new(), vec![]);
    let Ok(Value::Object(mut document)) = serde_json::from_str(line) else {
        return (format!("{line}\n"), missing);
    };
    let mut indent = "";
    if let Some(event) = document.remove("event") {
        let text = scalar("event", &event).unwrap_or_else(|| {
            missing.push(event.to_string());
            event.to_string()
        });
        out = format!("{text}\n");
        indent = "  ";
    }
    describe(&Value::Object(document), "", indent, &mut out, &mut missing);
    (out, missing)
}

/// Standard output or error. Redirected, it carries our JSON lines unchanged:
/// scripts read them. On a terminal a person reads them, in Italian.
pub struct Screen<W: Write> {
    stream: W,
    person: bool,
    line: Vec<u8>,
}
pub fn screen<W: Write + IsTerminal>(stream: W) -> Screen<W> {
    let person = stream.is_terminal();
    Screen {
        stream,
        person,
        line: vec![],
    }
}
impl<W: Write> Write for Screen<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if !self.person {
            return self.stream.write(bytes);
        }
        for byte in bytes {
            if *byte == b'\n' {
                let line = std::mem::take(&mut self.line);
                let text = readable(&String::from_utf8_lossy(&line)).0;
                self.stream.write_all(text.as_bytes())?;
            } else {
                self.line.push(*byte);
            }
        }
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

/// Words of a real document that would reach the terminal untranslated.
#[cfg(test)]
pub fn untranslated(document: &str) -> Vec<String> {
    document.lines().flat_map(|line| readable(line).1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `help` is left out: it is also the name of a command, which stays as typed.
    fn words(text: &str) -> Vec<&str> {
        const ENGLISH: &[&str] = &[
            "the",
            "print",
            "usage",
            "options",
            "commands",
            "command",
            "error",
            "invalid",
            "value",
            "values",
            "possible",
            "required",
            "arguments",
            "argument",
            "following",
            "found",
            "unexpected",
            "cannot",
            "with",
            "more",
            "default",
        ];
        text.split(|c: char| c.is_whitespace() || "[](){}<>:,.'\"".contains(c))
            .filter(|word| ENGLISH.contains(&word.to_lowercase().as_str()))
            .collect()
    }

    /// Every help page of every command, as the terminal shows it.
    #[test]
    fn every_help_page_is_in_italian() {
        fn visit(path: &[String], command: &clap::Command, seen: &mut usize) {
            for flag in ["--help", "-h"] {
                let args = path.iter().cloned().chain([flag.to_owned()]);
                let error = super::super::args::parse(args).err().unwrap();
                let text = parse_error(&error);
                let found = words(&text);
                assert!(found.is_empty(), "{path:?} {found:?}\n{text}");
                assert!(text.contains("Uso:"), "{text}");
                *seen += 1;
            }
            for child in command.get_subcommands().filter(|c| c.get_name() != "help") {
                let mut path = path.to_vec();
                path.push(child.get_name().into());
                visit(&path, child, seen);
            }
        }
        let mut seen = 0;
        visit(
            &["lintra".into()],
            &super::super::args::command(),
            &mut seen,
        );
        assert!(seen >= 24, "{seen}");
    }

    #[test]
    fn argument_errors_are_in_italian() {
        let validate = "lintra validate --flow F --schema-version V --errors e --summary s --trace T --input i --encoding";
        for (line, expected) in [
            ("lintra", "Comandi:"),
            ("lintra nope", "comando non riconosciuto: nope"),
            ("lintra validate", "argomenti obbligatori mancanti: "),
            (
                "lintra schema list --nope",
                "argomento non riconosciuto: --nope",
            ),
            (&format!("{validate} latin1"), "valori ammessi: utf8"),
            (&format!("{validate} utf8 --flow G"), "più di una volta"),
            (
                &format!("{validate} utf8 --proceed-over-budget"),
                "obbligatori mancanti: --resource-budget",
            ),
            (
                "lintra validate-flow --flow F --schema-version V --errors e --summary s --encoding utf8 --trace-input T",
                "il tracciato di input va scritto come ID=PERCORSO",
            ),
        ] {
            let error = super::super::args::parse(line.split(' ')).err().unwrap();
            let text = parse_error(&error);
            assert!(text.contains(expected), "{line}\n{text}");
            assert_eq!(words(&text), [""; 0], "{line}\n{text}");
        }
    }

    #[test]
    fn system_errors_and_typed_words_are_in_italian() {
        let missing = std::fs::read("/percorso/che/non/esiste").unwrap_err();
        assert!(failure(&missing).starts_with("file o cartella non trovati (codice di sistema "));
        let json = serde_json::from_str::<Vec<u8>>("[1").unwrap_err();
        assert!(failure(&json).starts_with("JSON non valido alla riga 1"));
        assert_eq!(
            failure(&io::Error::other(missing)),
            failure(&std::fs::read("/percorso/che/non/esiste").unwrap_err())
        );
        assert_eq!(shown_confirmation("APPROVE 3 ab"), "APPROVA 3 ab");
        assert_eq!(typed_confirmation("APPROVA 3 ab".into()), "APPROVE 3 ab");
        assert_eq!(typed_confirmation("ANNULLA".into()), "ABORT");
    }

    #[test]
    fn json_lines_are_unchanged_for_scripts_and_italian_on_a_terminal() {
        let line = "{\"event\":\"historical_commit\",\"revision\":3}\n";
        for (person, expected) in [
            (false, line),
            (true, "Invio approvato nello storico\n  revisione: 3\n"),
        ] {
            let mut screen = Screen {
                stream: vec![],
                person,
                line: vec![],
            };
            // In pieces, as writeln! and serde_json send it.
            for part in line.as_bytes().chunks(5) {
                screen.write_all(part).unwrap();
            }
            assert_eq!(String::from_utf8(screen.stream).unwrap(), expected);
        }
        let review = readable("{\"confirmation\":\"APPROVE 3 ab\"}").0;
        assert_eq!(review, "conferma: APPROVA 3 ab\n");
    }

    #[test]
    fn every_schema_problem_has_an_italian_name() {
        let source = include_str!("../schema/linter.rs");
        let codes = source.split("pub enum SchemaIssueCode {").nth(1).unwrap();
        let codes = codes.split('}').next().unwrap();
        let codes: Vec<_> = codes
            .split(',')
            .filter_map(|code| code.split_whitespace().last())
            .collect();
        assert!(codes.len() > 30);
        for code in codes {
            let line = serde_json::json!({"severity":"error","code":code}).to_string();
            assert_eq!(untranslated(&line), [""; 0], "{code}");
        }
    }
}
