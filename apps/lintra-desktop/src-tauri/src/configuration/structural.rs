//! Single native import slot. Workbook bytes and paths stay here. Workers
//! own their snapshot and are joined on polling or configuration shutdown.
use super::{ErrorCode, fields, ipc};
use crate::results::{canonical_u64, preview};
use lintra::{StructuralPlan, StructuralWorkbook, structural_import_error};
use serde_json::{Map, Value, json};
use std::{collections::BTreeMap, path::PathBuf, sync::Arc, thread::JoinHandle};
/// Traces and fields without a type listed in one reply (T-UR-033): with
/// bounded texts it stays far below the message limit.
const PAGE: usize = 64;
type Failure = Box<dyn std::error::Error + Send + Sync>;
type Pair = (PathBuf, PathBuf);
pub(super) type Roots = Arc<dyn Fn() -> Result<Option<Pair>, Failure> + Send + Sync>;
#[derive(Default)]
pub(crate) struct Import {
    pub(super) roots: Option<Roots>,
    token: String,
    worker: Option<JoinHandle<Result<Stage, Failure>>>,
    stage: Option<Stage>,
}
enum Stage {
    Preview(Arc<StructuralWorkbook>),
    Ready(Box<StructuralPlan>, Pair),
    Saved,
    Failed(String),
}
impl Drop for Import {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// One decoded structural request. Decoding reads nothing of the import and
/// changes nothing: a malformed payload leaves worker and preview as they were
/// (CONTRACT.md, T-UR-097).
pub(crate) enum ImportRequest {
    Choose,
    State {
        token: String,
        offset: usize,
    },
    Cancel {
        token: String,
    },
    Prepare {
        token: String,
        flow: String,
        date: String,
        types: BTreeMap<u32, String>,
    },
    Save {
        token: String,
        confirmed: bool,
    },
}
impl ImportRequest {
    pub(crate) fn decode(op: &str, p: &Map<String, Value>) -> Result<Self, ErrorCode> {
        use ErrorCode::InvalidMessage;
        let text = |key: &str| p[key].as_str().map(str::to_owned).ok_or(InvalidMessage);
        Ok(match op {
            "xlsx_choose" => {
                fields(p, &[])?;
                Self::Choose
            }
            "xlsx_state" => {
                fields(p, &["import_ref", "missing_offset"])?;
                Self::State {
                    token: text("import_ref")?,
                    offset: usize::try_from(canonical_u64(&p["missing_offset"])?)
                        .map_err(|_| InvalidMessage)?,
                }
            }
            "xlsx_cancel" => {
                fields(p, &["import_ref"])?;
                Self::Cancel {
                    token: text("import_ref")?,
                }
            }
            "xlsx_prepare" => {
                fields(p, &["import_ref", "flow", "date", "types"])?;
                let mut types = BTreeMap::new();
                for choice in p["types"].as_array().ok_or(InvalidMessage)? {
                    let item = choice.as_object().ok_or(InvalidMessage)?;
                    fields(item, &["row", "kind"])?;
                    ipc::version(item)?;
                    let row = item["row"]
                        .as_str()
                        .ok_or(InvalidMessage)?
                        .parse::<u32>()
                        .map_err(|_| InvalidMessage)?;
                    let kind = item["kind"]
                        .as_str()
                        .filter(|s| matches!(*s, "AN" | "N" | "D"))
                        .ok_or(InvalidMessage)?;
                    if types.insert(row, kind.to_owned()).is_some() {
                        return Err(InvalidMessage);
                    }
                }
                Self::Prepare {
                    token: text("import_ref")?,
                    flow: Some(text("flow")?)
                        .filter(|s| !s.is_empty() && s.len() <= 255)
                        .ok_or(InvalidMessage)?,
                    date: Some(text("date")?)
                        .filter(|s| s.len() <= 10)
                        .ok_or(InvalidMessage)?,
                    types,
                }
            }
            "xlsx_save" => {
                fields(p, &["import_ref", "confirm_existing"])?;
                Self::Save {
                    token: text("import_ref")?,
                    confirmed: p["confirm_existing"].as_bool().ok_or(InvalidMessage)?,
                }
            }
            _ => return Err(ErrorCode::UnknownOperation),
        })
    }
    /// The import the request is about; a choice starts a new one.
    fn token(&self) -> Option<&str> {
        match self {
            Self::Choose => None,
            Self::State { token, .. }
            | Self::Cancel { token }
            | Self::Prepare { token, .. }
            | Self::Save { token, .. } => Some(token),
        }
    }
}

impl Import {
    fn start(
        &mut self,
        work: impl FnOnce() -> Result<Stage, Failure> + Send + 'static,
    ) -> Result<(), ErrorCode> {
        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce).map_err(|_| ErrorCode::TechnicalFailure)?;
        let handle = std::thread::Builder::new()
            .name("xlsx-import".into())
            .spawn(work)
            .map_err(|_| ErrorCode::TechnicalFailure)?;
        self.token = nonce.iter().map(|b| format!("{b:02x}")).collect();
        self.worker = Some(handle);
        self.stage = None;
        Ok(())
    }
    pub(crate) fn handle(
        &mut self,
        request: ImportRequest,
        id: &str,
        native: &dyn crate::state::Native,
    ) -> Result<Vec<u8>, ErrorCode> {
        use ErrorCode::{InvalidMessage, InvalidState, StaleContext};
        let choosing = matches!(request, ImportRequest::Choose);
        if request
            .token()
            .is_some_and(|token| self.token.is_empty() || token != self.token)
        {
            return Err(StaleContext);
        }
        // A reload can lose the last polling reply. Reap an already
        // finished worker before allowing a fresh, explicit file choice.
        if choosing
            && self.worker.as_ref().is_some_and(JoinHandle::is_finished)
            && let Some(worker) = self.worker.take()
        {
            worker.join().map_err(|_| ErrorCode::TechnicalFailure)?.ok();
            self.token.clear();
        }
        if !matches!(request, ImportRequest::State { .. }) && self.worker.is_some() {
            return Err(ErrorCode::Busy);
        }
        let (mut offset, mut version) = (0, 1);
        match request {
            ImportRequest::Choose => {
                let Some(path) = native.choose_workbook()? else {
                    return ipc::response(id, json!({"schemaVersion":1,"phase":"cancelled"}));
                };
                self.start(move || Ok(Stage::Preview(Arc::new(StructuralWorkbook::read(&path)?))))?;
            }
            ImportRequest::State { offset: asked, .. } => {
                (offset, version) = (asked, 2);
                if self.worker.as_ref().is_some_and(JoinHandle::is_finished) {
                    let handle = self.worker.take().ok_or(InvalidState)?;
                    self.stage = Some(
                        handle
                            .join()
                            .map_err(|_| ErrorCode::TechnicalFailure)?
                            .unwrap_or_else(|e| Stage::Failed(structural_import_error(e.as_ref()))),
                    );
                }
            }
            ImportRequest::Cancel { .. } => {
                self.stage = None;
                self.token.clear();
                return ipc::response(id, json!({"schemaVersion":1,"phase":"cancelled"}));
            }
            ImportRequest::Prepare {
                flow, date, types, ..
            } => {
                let Some(Stage::Preview(book)) = &self.stage else {
                    return Err(InvalidState);
                };
                let book = book.clone();
                let roots = self.roots.clone().ok_or(InvalidState)?;
                self.start(move || {
                    let pair = roots()?.ok_or("manca il catalogo esterno")?;
                    let plan = book.prepare(&pair.0, &pair.1, &flow, &date, &types)?;
                    Ok(Stage::Ready(Box::new(plan), pair))
                })?;
            }
            ImportRequest::Save { confirmed, .. } => {
                let roots = self.roots.clone().ok_or(InvalidState)?;
                let Some(Stage::Ready(plan, _)) = &self.stage else {
                    return Err(InvalidState);
                };
                if !plan.existing().is_empty() && !confirmed {
                    return Err(InvalidState);
                }
                let Some(Stage::Ready(plan, pair)) = self.stage.take() else {
                    return Err(InvalidState);
                };
                self.start(move || {
                    if roots()?.as_ref() != Some(&pair) {
                        return Err("il catalogo è cambiato".into());
                    }
                    plan.publish(confirmed)?;
                    Ok(Stage::Saved)
                })?;
            }
        }
        let token = &self.token;
        let payload = match &self.stage {
            None => json!({"schemaVersion":version,"phase":"working","import_ref":token}),
            Some(Stage::Failed(error)) => {
                json!({"schemaVersion":version,"phase":"failed","import_ref":token,"message":error})
            }
            Some(Stage::Saved) => {
                json!({"schemaVersion":version,"phase":"saved","import_ref":token})
            }
            Some(Stage::Preview(book)) => {
                let mut rows = Vec::new();
                for t in book.traces().iter().take(PAGE) {
                    let last = t.fields.last().ok_or(InvalidState)?;
                    let keys = t.fields.iter().filter(|f| f.key).map(|f| f.id.as_str());
                    rows.push(json!({"schemaVersion":2,"id":preview(&t.id),
                        "fields":t.fields.len().to_string(),"bytes":last.last_byte().to_string(),
                        "keys":preview(&keys.collect::<Vec<_>>().join(", "))}));
                }
                let missing: Vec<_> = (book.traces().iter().flat_map(|t| &t.fields))
                    .filter(|f| f.kind.is_none())
                    .collect();
                let page: Vec<_> = (missing.get(offset..).ok_or(InvalidMessage)?.iter())
                    .take(PAGE)
                    .map(|f| json!({"schemaVersion":2,"row":f.row.to_string(),"name":preview(&f.name)}))
                    .collect();
                json!({"schemaVersion":version,"phase":"preview","import_ref":token,
                    "sheet":preview(book.sheet()),"cached":book.cached_coordinates().len().to_string(),
                    "traces":rows,"trace_count":book.traces().len().to_string(),
                    "missing":page,"missing_offset":offset.to_string(),
                    "missing_count":missing.len().to_string()})
            }
            Some(Stage::Ready(plan, _)) => {
                json!({"schemaVersion":version,"phase":"ready","import_ref":token,"flow":plan.schema().flow_id,
            "version":plan.schema().schema_version,"existing":plan.existing()})
            }
        };
        ipc::response(id, payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    /// A workbook of one trace whose fields, one byte each, have no type.
    fn workbook(path: &std::path::Path, fields: usize, name: usize) {
        const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
        const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
        const PKG: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
        let mut rows = vec![
            vec!["1. TRACCIATO Esempio".to_owned()],
            [
                "N",
                "Chiave",
                "Descrizione Campo",
                "LUNGH.",
                "POS. INIZ.",
                "TIPO",
                "OBB",
            ]
            .map(str::to_owned)
            .to_vec(),
        ];
        for i in 1..=fields {
            let key = if i == 1 { "X" } else { "" };
            rows.push(vec![
                i.to_string(),
                key.into(),
                format!("{i:0>5}{}", "n".repeat(name)),
                "#1".into(),
                format!("#{i}"),
                String::new(),
                "OBB".into(),
            ]);
        }
        let mut sheet = String::new();
        for (r, row) in rows.iter().enumerate() {
            sheet += &format!("<row r=\"{}\">", r + 1);
            for (column, value) in "ABCDEFG".chars().zip(row) {
                sheet += &match value.strip_prefix('#') {
                    Some(number) => format!("<c r=\"{column}{}\"><v>{number}</v></c>", r + 1),
                    None if value.is_empty() => String::new(),
                    None => format!(
                        "<c r=\"{column}{}\" t=\"inlineStr\"><is><t>{value}</t></is></c>",
                        r + 1
                    ),
                };
            }
            sheet += "</row>";
        }
        let link = |kind: &str, target: &str| {
            format!(
                "<Relationships xmlns=\"{PKG}\"><Relationship Id=\"rId1\" Type=\"{REL}/{kind}\" Target=\"{target}\"/></Relationships>"
            )
        };
        let mut archive = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        for (part, xml) in [
            ("_rels/.rels", link("officeDocument", "xl/workbook.xml")),
            (
                "xl/workbook.xml",
                format!(
                    "<workbook xmlns=\"{MAIN}\" xmlns:r=\"{REL}\"><sheets><sheet name=\"Tracciati\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>"
                ),
            ),
            (
                "xl/_rels/workbook.xml.rels",
                link("worksheet", "worksheets/sheet1.xml"),
            ),
            (
                "xl/worksheets/sheet1.xml",
                format!("<worksheet xmlns=\"{MAIN}\"><sheetData>{sheet}</sheetData></worksheet>"),
            ),
        ] {
            archive
                .start_file(part, zip::write::SimpleFileOptions::default())
                .unwrap();
            archive.write_all(xml.as_bytes()).unwrap();
        }
        archive.finish().unwrap();
    }
    struct Session {
        import: Import,
        workbook: PathBuf,
    }
    impl Session {
        fn call(&mut self, op: &str, payload: Value) -> Result<Value, ErrorCode> {
            let path = self.workbook.clone();
            let native = move || Ok(Some(path.clone()));
            let bytes = self.import.handle(
                ImportRequest::decode(op, payload.as_object().unwrap())?,
                "test_1",
                &native,
            )?;
            assert!(bytes.len() <= ipc::MAX_BYTES);
            Ok(serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone())
        }
        /// Start the work and read its state once it has ended.
        fn done(&mut self, op: &str, payload: Value) -> Value {
            let started = self.call(op, payload).unwrap();
            loop {
                let state = self.state(&started["import_ref"], "0").unwrap();
                if state["phase"] != "working" {
                    return state;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
        fn state(&mut self, token: &Value, offset: &str) -> Result<Value, ErrorCode> {
            self.call(
                "xlsx_state",
                json!({"schemaVersion":2,"import_ref":token,"missing_offset":offset}),
            )
        }
    }

    /// T-UR-033: names of any length and any number of fields without a type
    /// leave the import usable, and the schema keeps the names whole.
    #[test]
    fn a_large_preview_is_read_in_pages_and_the_schema_keeps_every_name() {
        for (fields, name) in [(36, 30_000), (5000, 400)] {
            let dir = tempfile::tempdir().unwrap();
            let pair = (
                dir.path().join("schemas"),
                dir.path().join("reference-data"),
            );
            std::fs::create_dir(&pair.0).unwrap();
            std::fs::create_dir(&pair.1).unwrap();
            let path = dir.path().join("spec.xlsx");
            workbook(&path, fields, name);
            let roots = pair.clone();
            let mut session = Session {
                import: Import::default(),
                workbook: path.clone(),
            };
            session.import.roots = Some(Arc::new(move || Ok(Some(roots.clone()))));
            let first = session.done("xlsx_choose", json!({"schemaVersion":1}));
            assert_eq!(first["phase"], "preview", "{first}");
            assert_eq!(first["missing_count"], fields.to_string());
            assert_eq!(first["traces"][0]["bytes"], fields.to_string());
            let token = first["import_ref"].clone();
            let mut rows = Vec::new();
            while rows.len() < fields {
                let page = session.state(&token, &rows.len().to_string()).unwrap();
                let page = page["missing"].as_array().unwrap().clone();
                assert!((1..=PAGE).contains(&page.len()));
                rows.extend(page);
            }
            assert_eq!(rows[0]["row"], "3");
            assert_eq!(rows[0]["name"]["complete"], false);
            assert_eq!(
                session.state(&token, &(fields + 1).to_string()),
                Err(ErrorCode::InvalidMessage)
            );
            let choices: Vec<_> = rows
                .iter()
                .map(|r| json!({"schemaVersion":1,"row":r["row"],"kind":"AN"}))
                .collect();
            let prepare = |types: &[Value]| {
                json!({"schemaVersion":1,"import_ref":token,"flow":"ESEMPIO","date":"2026-03",
                    "types":types})
            };
            let ready = session.done("xlsx_prepare", prepare(&choices));
            assert_eq!(ready["phase"], "ready", "{ready}");
            let saved = session.done(
                "xlsx_save",
                json!({"schemaVersion":1,"import_ref":ready["import_ref"],"confirm_existing":false}),
            );
            assert_eq!(saved["phase"], "saved");
            // The same schema the CLI compiles, names included.
            let book = StructuralWorkbook::read(&path).unwrap();
            let types = (3..fields as u32 + 3)
                .map(|row| (row, "AN".into()))
                .collect();
            let expected = book.compile("ESEMPIO", "2026-03", &[], &types).unwrap();
            assert_eq!(
                std::fs::read(pair.0.join("ESEMPIO/2026-03.struttura.1/flow.json")).unwrap(),
                lintra::canonical_schema_bytes(&expected).unwrap()
            );
            assert_eq!(expected.traces[0].fields[0].name.len(), name + 5);
        }
    }

    /// T-UR-097: a malformed request is refused for what it is, whatever
    /// reference it names, and leaves the worker and the preview alone.
    #[test]
    fn a_malformed_request_is_a_protocol_error_that_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tracciati.xlsx");
        workbook(&path, 2, 1);
        let mut session = Session {
            import: Import::default(),
            workbook: path,
        };
        let started = session
            .call("xlsx_choose", json!({"schemaVersion":1}))
            .unwrap();
        let token = started["import_ref"].clone();
        while !session.import.worker.as_ref().unwrap().is_finished() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let malformed = |token: &Value| {
            [
                ("xlsx_choose", json!({"schemaVersion":1,"extra":1})),
                ("xlsx_state", json!({"schemaVersion":2,"import_ref":token})),
                (
                    "xlsx_state",
                    json!({"schemaVersion":2,"import_ref":token,"missing_offset":"01"}),
                ),
                (
                    "xlsx_state",
                    json!({"schemaVersion":2,"import_ref":7,"missing_offset":"0"}),
                ),
                (
                    "xlsx_cancel",
                    json!({"schemaVersion":1,"import_ref":token,"extra":1}),
                ),
                (
                    "xlsx_prepare",
                    json!({"schemaVersion":1,"import_ref":token,"flow":"","date":"","types":[]}),
                ),
                (
                    "xlsx_prepare",
                    json!({"schemaVersion":1,"import_ref":token,"flow":"F","date":"","types":[{"schemaVersion":1,"row":"3","kind":"X"}]}),
                ),
                (
                    "xlsx_save",
                    json!({"schemaVersion":1,"import_ref":token,"confirm_existing":"yes"}),
                ),
            ]
        };
        for named in [token.clone(), json!("unknown")] {
            for (op, payload) in malformed(&named) {
                assert_eq!(
                    session.call(op, payload.clone()),
                    Err(ErrorCode::InvalidMessage),
                    "{op} {payload}"
                );
                assert!(session.import.worker.is_some(), "{op} reaped the worker");
                assert_eq!(json!(session.import.token), token, "{op}");
            }
        }
        assert_eq!(session.state(&token, "0").unwrap()["phase"], "preview");
        for (op, payload) in malformed(&token) {
            assert_eq!(session.call(op, payload), Err(ErrorCode::InvalidMessage));
        }
        assert_eq!(session.state(&token, "0").unwrap()["phase"], "preview");
        // Well formed, for an import that is not this one: still stale.
        assert_eq!(
            session.state(&json!("unknown"), "0"),
            Err(ErrorCode::StaleContext)
        );
        // A valid new choice still takes over a finished worker nobody read.
        let again = session
            .call("xlsx_choose", json!({"schemaVersion":1}))
            .unwrap();
        while !session.import.worker.as_ref().unwrap().is_finished() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let last = session
            .call("xlsx_choose", json!({"schemaVersion":1}))
            .unwrap();
        assert_ne!(again["import_ref"], last["import_ref"]);
    }
}
