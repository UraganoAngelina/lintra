//! Single native import slot. Workbook bytes and paths stay here. Workers
//! own their snapshot and are joined on polling or configuration shutdown.
use super::{ErrorCode, fields, ipc};
use lintra::{StructuralPlan, StructuralWorkbook, structural_import_error};
use serde_json::{Map, Value, json};
use std::{collections::BTreeMap, path::PathBuf, sync::Arc, thread::JoinHandle};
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
        op: &str,
        p: &Map<String, Value>,
        id: &str,
        native: &dyn crate::state::Native,
    ) -> Result<Vec<u8>, ErrorCode> {
        use ErrorCode::{InvalidMessage, InvalidState, StaleContext};
        if op != "xlsx_choose"
            && (self.token.is_empty()
                || p.get("import_ref").and_then(Value::as_str) != Some(self.token.as_str()))
        {
            return Err(StaleContext);
        }
        // A reload can lose the last polling reply. Reap an already
        // finished worker before allowing a fresh, explicit file choice.
        if op == "xlsx_choose"
            && self.worker.as_ref().is_some_and(JoinHandle::is_finished)
            && let Some(worker) = self.worker.take()
        {
            worker.join().map_err(|_| ErrorCode::TechnicalFailure)?.ok();
            self.token.clear();
        }
        if op != "xlsx_state" && self.worker.is_some() {
            return Err(ErrorCode::Busy);
        }
        match op {
            "xlsx_choose" => {
                fields(p, &[])?;
                let Some(path) = native.choose_workbook()? else {
                    return ipc::response(id, json!({"schemaVersion":1,"phase":"cancelled"}));
                };
                self.start(move || Ok(Stage::Preview(Arc::new(StructuralWorkbook::read(&path)?))))?;
            }
            "xlsx_state" => {
                fields(p, &["import_ref"])?;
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
            "xlsx_cancel" => {
                fields(p, &["import_ref"])?;
                self.stage = None;
                self.token.clear();
                return ipc::response(id, json!({"schemaVersion":1,"phase":"cancelled"}));
            }
            "xlsx_prepare" => {
                fields(p, &["import_ref", "flow", "date", "types"])?;
                let Some(Stage::Preview(book)) = &self.stage else {
                    return Err(InvalidState);
                };
                let book = book.clone();
                let roots = self.roots.clone().ok_or(InvalidState)?;
                let flow = p["flow"]
                    .as_str()
                    .filter(|s| !s.is_empty() && s.len() <= 255)
                    .ok_or(InvalidMessage)?
                    .to_owned();
                let date = p["date"]
                    .as_str()
                    .filter(|s| s.len() <= 10)
                    .ok_or(InvalidMessage)?
                    .to_owned();
                let mut choices = BTreeMap::new();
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
                    if choices.insert(row, kind.to_owned()).is_some() {
                        return Err(InvalidMessage);
                    }
                }
                self.start(move || {
                    let pair = roots()?.ok_or("manca il catalogo esterno")?;
                    let plan = book.prepare(&pair.0, &pair.1, &flow, &date, &choices)?;
                    Ok(Stage::Ready(Box::new(plan), pair))
                })?;
            }
            "xlsx_save" => {
                fields(p, &["import_ref", "confirm_existing"])?;
                let confirmed = p["confirm_existing"].as_bool().ok_or(InvalidMessage)?;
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
            _ => return Err(ErrorCode::UnknownOperation),
        }
        let token = &self.token;
        let payload = match &self.stage {
            None => json!({"schemaVersion":1,"phase":"working","import_ref":token}),
            Some(Stage::Failed(error)) => {
                json!({"schemaVersion":1,"phase":"failed","import_ref":token,"message":error})
            }
            Some(Stage::Saved) => json!({"schemaVersion":1,"phase":"saved","import_ref":token}),
            Some(Stage::Preview(book)) => {
                let mut rows = Vec::new();
                for t in book.traces() {
                    let Some(last) = t.fields.last() else {
                        return Err(InvalidState);
                    };
                    let mut missing = Vec::new();
                    for f in t.fields.iter().filter(|f| f.kind.is_none()) {
                        missing
                            .push(json!({"schemaVersion":1,"row":f.row.to_string(),"name":f.name}));
                    }
                    rows.push(json!({"schemaVersion":1,"id":t.id,"fields":t.fields.len().to_string(),"bytes":(last.start+last.length-1).to_string(),
                    "keys":t.fields.iter().filter(|f|f.key).map(|f|&f.id).collect::<Vec<_>>(),"missing":missing}));
                }
                json!({"schemaVersion":1,"phase":"preview","import_ref":token,"sheet":book.sheet(),"cached":book.cached_coordinates().len().to_string(),"traces":rows})
            }
            Some(Stage::Ready(plan, _)) => {
                json!({"schemaVersion":1,"phase":"ready","import_ref":token,"flow":plan.schema().flow_id,
            "version":plan.schema().schema_version,"existing":plan.existing()})
            }
        };
        ipc::response(id, payload)
    }
}
