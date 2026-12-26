use crate::{
    configuration::{Configuration, ConfigurationRequest, Scan, Scanned},
    ipc::{self, ErrorCode},
    security::local_asset_origin,
};
use serde_json::json;
use std::sync::{
    Mutex, TryLockError,
    atomic::{AtomicBool, Ordering},
};
use tauri::Url;

#[cfg(target_os = "windows")]
#[derive(Default)]
pub(crate) struct GuardCounters {
    pub resource_guard_ready: AtomicBool,
    pub resource_guard_failed: AtomicBool,
    pub web_resource_denied: std::sync::atomic::AtomicU32,
}

/// Native capabilities of the owning window, called only on its GUI thread:
/// the input picker of configuration, the export dialogs (T-MIG-P4-10) and
/// the key and archive pickers of the historical preflight (U-CAD-03) and
/// the evidence dialogs of a C1 origin (U-CAD-04).
pub(crate) trait Native:
    crate::exports::ExportDialogs
    + crate::history::preflight::Pickers
    + crate::history::origins::EvidenceDialogs
    + crate::history::read::ReadDialogs
{
    fn choose_input(&self) -> Result<Option<std::path::PathBuf>, ErrorCode>;
    fn choose_workbook(&self) -> Result<Option<std::path::PathBuf>, ErrorCode> {
        self.choose_input()
    }
}
/// A bare picker closure (tests, or no export capability): export dialogs
/// are unavailable and answer with a technical failure.
impl<F: Fn() -> Result<Option<std::path::PathBuf>, ErrorCode>> crate::exports::ExportDialogs for F {
    fn save(&self, _: &str) -> Result<Option<std::path::PathBuf>, ErrorCode> {
        Err(ErrorCode::TechnicalFailure)
    }
    fn confirm(&self, _: &str, _: &str) -> Result<bool, ErrorCode> {
        Err(ErrorCode::TechnicalFailure)
    }
}
impl<F: Fn() -> Result<Option<std::path::PathBuf>, ErrorCode>> crate::history::preflight::Pickers
    for F
{
    fn key_file(&self) -> Result<Option<std::path::PathBuf>, ErrorCode> {
        self()
    }
    fn archive_folder(&self) -> Result<Option<std::path::PathBuf>, ErrorCode> {
        self()
    }
}
impl<F: Fn() -> Result<Option<std::path::PathBuf>, ErrorCode>>
    crate::history::origins::EvidenceDialogs for F
{
    fn evidence_document(&self) -> Result<Option<std::path::PathBuf>, ErrorCode> {
        self()
    }
    fn confirm_origin(&self, _: &str, _: &str) -> Result<bool, ErrorCode> {
        Err(ErrorCode::TechnicalFailure)
    }
}
impl<F: Fn() -> Result<Option<std::path::PathBuf>, ErrorCode>> crate::history::read::KeyDialog
    for F
{
    fn record_key(&self, _: &str, _: &[(String, usize)]) -> Result<Option<Vec<String>>, ErrorCode> {
        Err(ErrorCode::TechnicalFailure)
    }
}
impl<F: Fn() -> Result<Option<std::path::PathBuf>, ErrorCode>> Native for F {
    fn choose_input(&self) -> Result<Option<std::path::PathBuf>, ErrorCode> {
        self()
    }
}

/// The application version Tauri's context carries, set once at setup:
/// tauri.conf.json `version`, or a build's `--config` override, as in the
/// 0.2.1-rc.1 update-test installer, whose Cargo version stays 0.2.0
/// (M-FLUSSI-07). Unit tests run without setup and read Cargo's version.
pub(crate) static APP_VERSION: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// The version shown in Informazioni and written in a report's provenance.
pub(crate) fn app_version() -> &'static str {
    APP_VERSION
        .get()
        .map_or(env!("CARGO_PKG_VERSION"), String::as_str)
}

pub(crate) struct AppState {
    gate: Mutex<Option<Configuration>>,
    // Per-user configuration directory resolved by Tauri at setup (D09).
    pub budget_directory: std::sync::OnceLock<std::path::PathBuf>,
    // Per-account data root provisioned at setup (U-OPS-03), or the reason it
    // could not be; unset (tests without setup) reads as unavailable.
    pub account: std::sync::OnceLock<Result<crate::account::AccountData, &'static str>>,
    closed: AtomicBool,
    info_sent: AtomicBool,
    ready: AtomicBool,
    pub smoke: bool,
    #[cfg(target_os = "windows")]
    pub guards: std::sync::Arc<GuardCounters>,
}

impl AppState {
    /// The instance's configuration, created on its first use: catalog,
    /// account folders and budget directory (DET A.1, S-01, U-OPS-03).
    fn provision(&self, permit: &mut Option<Configuration>) -> Result<(), ErrorCode> {
        if permit.is_none() {
            let account = self.account.get().and_then(|a| a.as_ref().ok());
            *permit = Some(
                Configuration::resolve(account)?
                    .with_budget_directory(self.budget_directory.get().cloned())
                    .with_account(account),
            );
        }
        Ok(())
    }
    pub(crate) fn new(smoke: bool) -> Self {
        Self {
            gate: Mutex::new(None),
            budget_directory: std::sync::OnceLock::new(),
            account: std::sync::OnceLock::new(),
            closed: AtomicBool::new(false),
            info_sent: AtomicBool::new(false),
            ready: AtomicBool::new(false),
            smoke,
            #[cfg(target_os = "windows")]
            guards: std::sync::Arc::default(),
        }
    }

    pub(crate) fn close(&self) {
        self.closed.store(true, Ordering::Release);
        if let Ok(permit) = self.gate.try_lock()
            && let Some(configuration) = permit.as_ref()
        {
            configuration.cancel_on_close();
        }
    }
    /// Called after the window loop exits: cancel, join, then drop owned spools.
    pub(crate) fn shutdown(&self) {
        self.closed.store(true, Ordering::Release);
        let mut permit = self
            .gate
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let configuration = permit.take();
        drop(permit);
        if let Some(configuration) = configuration {
            configuration.cancel_on_close();
            drop(configuration);
        }
    }
    /// `ready`, or why the per-account data root is unusable (U-OPS-03):
    /// `unsafe` (permissions, owner or links), `filesystem`, `unavailable`.
    fn account_data(&self) -> &'static str {
        match self.account.get() {
            Some(Ok(_)) => "ready",
            Some(Err(reason)) => reason,
            None => "unavailable",
        }
    }
    pub(crate) fn closed(&self) -> bool {
        self.closed.load(Ordering::Acquire)
    }
    pub(crate) fn ready(&self) -> bool {
        self.ready.load(Ordering::Acquire)
    }

    /// Answer a request of the window, or hand over the rescan it asks for:
    /// the caller runs it away from the window's thread, then `finish`es.
    pub(crate) fn begin(
        &self,
        label: &str,
        origin: &Url,
        raw: Option<&[u8]>,
        native: &dyn Native,
    ) -> Result<Vec<u8>, Scan> {
        let mut scan = None;
        let answer = self.answer(label, origin, raw, native, Some(&mut scan));
        scan.map_or(Ok(answer), Err)
    }

    /// Put a rescan in use and answer its request. The scan is returned while
    /// a native dialog holds the configuration: try again after it.
    pub(crate) fn finish(&self, scanned: Scanned) -> Result<Vec<u8>, Scanned> {
        let id = scanned.request_id.clone();
        if self.closed() {
            return Ok(ipc::error(Some(&id), ErrorCode::StaleContext));
        }
        let mut permit = match self.gate.try_lock() {
            Ok(permit) => permit,
            Err(TryLockError::WouldBlock) => return Err(scanned),
            Err(TryLockError::Poisoned(_)) => {
                return Ok(ipc::error(Some(&id), ErrorCode::TechnicalFailure));
            }
        };
        Ok(permit
            .as_mut()
            .ok_or(ErrorCode::InvalidState)
            .and_then(|configuration| configuration.publish_scan(scanned))
            .unwrap_or_else(|code| ipc::error(Some(&id), code)))
    }

    /// The whole request on this thread, a rescan included.
    #[cfg(test)]
    pub(crate) fn handle(
        &self,
        label: &str,
        origin: &Url,
        raw: Option<&[u8]>,
        native: &dyn Native,
    ) -> Vec<u8> {
        self.answer(label, origin, raw, native, None)
    }

    fn answer(
        &self,
        label: &str,
        origin: &Url,
        raw: Option<&[u8]>,
        native: &dyn Native,
        aside: Option<&mut Option<Scan>>,
    ) -> Vec<u8> {
        let choose = &|| native.choose_input();
        if label != "main" || !local_asset_origin(origin) {
            return ipc::error(None, ErrorCode::Unauthorized);
        }
        if self.closed.load(Ordering::Acquire) {
            return ipc::error(None, ErrorCode::StaleContext);
        }
        #[cfg(target_os = "windows")]
        if !self.guards.resource_guard_ready.load(Ordering::Acquire)
            || self.guards.resource_guard_failed.load(Ordering::Acquire)
        {
            return ipc::error(None, ErrorCode::TechnicalFailure);
        }
        // One parser/response at a time; framework buffer allocation precedes this boundary.
        let mut permit = match self.gate.try_lock() {
            Ok(permit) => permit,
            Err(TryLockError::WouldBlock) => return ipc::error(None, ErrorCode::Busy),
            Err(TryLockError::Poisoned(_)) => return ipc::error(None, ErrorCode::TechnicalFailure),
        };
        let request = match raw.ok_or(ErrorCode::InvalidMessage).and_then(ipc::decode) {
            Ok(request) => request,
            Err(code) => return ipc::error(None, code),
        };
        let id = &request.request_id;
        if matches!(
            request.operation.as_str(),
            "xlsx_choose" | "xlsx_state" | "xlsx_prepare" | "xlsx_save" | "xlsx_cancel"
        ) {
            let command = match crate::configuration::ImportRequest::decode(
                &request.operation,
                &request.payload,
            ) {
                Ok(command) => command,
                Err(code) => return ipc::error(Some(id), code),
            };
            if !self.info_sent.load(Ordering::Acquire) {
                return ipc::error(Some(id), ErrorCode::InvalidState);
            }
            if let Err(code) = self.provision(&mut permit) {
                return ipc::error(Some(id), code);
            }
            return permit
                .as_mut()
                .ok_or(ErrorCode::InvalidState)
                .and_then(|c| c.import.handle(command, id, native))
                .unwrap_or_else(|code| ipc::error(Some(id), code));
        }
        if matches!(
            request.operation.as_str(),
            "validation_start"
                | "validation_state"
                | "validation_acknowledge"
                | "validation_cancel"
                | "validation_progress"
                | "resource_budget_state"
                | "validation_budget"
                | "validation_budget_decide"
        ) {
            let command =
                match crate::jobs::JobRequest::decode(&request.operation, &request.payload) {
                    Ok(command) => command,
                    Err(code) => return ipc::error(Some(id), code),
                };
            if !self.info_sent.load(Ordering::Acquire) {
                return ipc::error(Some(id), ErrorCode::InvalidState);
            }
            // The budget is read at start, whatever the renderer asks first
            // (M-FLUSSI-02: Analisi now rescans the catalog after it).
            if matches!(command, crate::jobs::JobRequest::BudgetState)
                && let Err(code) = self.provision(&mut permit)
            {
                return ipc::error(Some(id), code);
            }
            return match permit.as_mut() {
                Some(configuration) => configuration
                    .job(command, id)
                    .unwrap_or_else(|code| ipc::error(Some(id), code)),
                None => ipc::error(Some(id), ErrorCode::InvalidState),
            };
        }
        if matches!(
            request.operation.as_str(),
            "results_query" | "results_query_state" | "results_page" | "results_overview"
        ) {
            let command = match crate::results::ResultsRequest::decode(
                &request.operation,
                &request.payload,
            ) {
                Ok(command) => command,
                Err(code) => return ipc::error(Some(id), code),
            };
            if !self.info_sent.load(Ordering::Acquire) {
                return ipc::error(Some(id), ErrorCode::InvalidState);
            }
            return match permit.as_mut() {
                Some(configuration) => configuration
                    .results(command, id)
                    .unwrap_or_else(|code| ipc::error(Some(id), code)),
                None => ipc::error(Some(id), ErrorCode::InvalidState),
            };
        }
        if matches!(
            request.operation.as_str(),
            "results_select"
                | "results_text"
                | "results_context"
                | "results_sources"
                | "results_domain"
                | "results_domain_state"
        ) {
            let command =
                match crate::results::DetailRequest::decode(&request.operation, &request.payload) {
                    Ok(command) => command,
                    Err(code) => return ipc::error(Some(id), code),
                };
            if !self.info_sent.load(Ordering::Acquire) {
                return ipc::error(Some(id), ErrorCode::InvalidState);
            }
            return match permit.as_mut() {
                Some(configuration) => configuration
                    .detail(command, id)
                    .unwrap_or_else(|code| ipc::error(Some(id), code)),
                None => ipc::error(Some(id), ErrorCode::InvalidState),
            };
        }
        if matches!(
            request.operation.as_str(),
            "report_about"
                | "report_controls"
                | "export_prepare"
                | "export_execute"
                | "export_state"
                | "export_cancel"
        ) {
            let command =
                match crate::exports::ExportRequest::decode(&request.operation, &request.payload) {
                    Ok(command) => command,
                    Err(code) => return ipc::error(Some(id), code),
                };
            if !self.info_sent.load(Ordering::Acquire) {
                return ipc::error(Some(id), ErrorCode::InvalidState);
            }
            return match permit.as_mut() {
                Some(configuration) => configuration
                    .export(command, id, native)
                    .unwrap_or_else(|code| ipc::error(Some(id), code)),
                None => ipc::error(Some(id), ErrorCode::InvalidState),
            };
        }
        if matches!(
            request.operation.as_str(),
            "history_candidate_state" | "history_candidate_decide" | "history_candidate_approve"
        ) {
            let command = match crate::history::HistoryRequest::decode(
                &request.operation,
                &request.payload,
            ) {
                Ok(command) => command,
                Err(code) => return ipc::error(Some(id), code),
            };
            if !self.info_sent.load(Ordering::Acquire) {
                return ipc::error(Some(id), ErrorCode::InvalidState);
            }
            return match permit.as_mut() {
                Some(configuration) => configuration
                    .history(command, id, native)
                    .unwrap_or_else(|code| ipc::error(Some(id), code)),
                None => ipc::error(Some(id), ErrorCode::InvalidState),
            };
        }
        if matches!(
            request.operation.as_str(),
            "history_origins_page"
                | "history_origin_attest"
                | "history_origin_withdraw"
                | "history_omissions_state"
                | "history_omissions_consent"
        ) {
            let command = match crate::history::origins::OriginsRequest::decode(
                &request.operation,
                &request.payload,
            ) {
                Ok(command) => command,
                Err(code) => return ipc::error(Some(id), code),
            };
            if !self.info_sent.load(Ordering::Acquire) {
                return ipc::error(Some(id), ErrorCode::InvalidState);
            }
            return match permit.as_mut() {
                Some(configuration) => configuration
                    .history_origins(command, id, native)
                    .unwrap_or_else(|code| ipc::error(Some(id), code)),
                None => ipc::error(Some(id), ErrorCode::InvalidState),
            };
        }
        if matches!(
            request.operation.as_str(),
            "history_run_traces"
                | "history_input_choose"
                | "history_run_start"
                | "history_run_state"
                | "analysis_history_start"
        ) {
            let command =
                match crate::history::run::RunRequest::decode(&request.operation, &request.payload)
                {
                    Ok(command) => command,
                    Err(code) => return ipc::error(Some(id), code),
                };
            if !self.info_sent.load(Ordering::Acquire) {
                return ipc::error(Some(id), ErrorCode::InvalidState);
            }
            return match permit.as_mut() {
                Some(configuration) => configuration
                    .history_run(command, id, choose)
                    .unwrap_or_else(|code| ipc::error(Some(id), code)),
                None => ipc::error(Some(id), ErrorCode::InvalidState),
            };
        }
        if matches!(
            request.operation.as_str(),
            "history_read_snapshots"
                | "history_read_diff"
                | "history_read_diff_state"
                | "history_read_diff_cancel"
                | "history_read_diff_export"
                | "history_read_record"
        ) {
            let command = match crate::history::read::ReadRequest::decode(
                &request.operation,
                &request.payload,
            ) {
                Ok(command) => command,
                Err(code) => return ipc::error(Some(id), code),
            };
            if !self.info_sent.load(Ordering::Acquire) {
                return ipc::error(Some(id), ErrorCode::InvalidState);
            }
            return match permit.as_mut() {
                Some(configuration) => configuration
                    .history_read(command, id, native)
                    .unwrap_or_else(|code| ipc::error(Some(id), code)),
                None => ipc::error(Some(id), ErrorCode::InvalidState),
            };
        }
        if matches!(
            request.operation.as_str(),
            "history_archive_state"
                | "history_key_choose"
                | "history_archive_choose"
                | "history_archive_create"
                | "history_archive_backup"
                | "history_archive_restore"
                | "history_archive_default"
                | "history_archive_create_default"
                | "history_archive_select"
                | "history_archive_import"
                | "history_namespace_parameters"
                | "history_namespace_check"
        ) {
            let command = match crate::history::preflight::PreflightRequest::decode(
                &request.operation,
                &request.payload,
            ) {
                Ok(command) => command,
                Err(code) => return ipc::error(Some(id), code),
            };
            if !self.info_sent.load(Ordering::Acquire) {
                return ipc::error(Some(id), ErrorCode::InvalidState);
            }
            return match permit.as_mut() {
                Some(configuration) => configuration
                    .history_preflight(command, id, native)
                    .unwrap_or_else(|code| ipc::error(Some(id), code)),
                None => ipc::error(Some(id), ErrorCode::InvalidState),
            };
        }
        if matches!(
            request.operation.as_str(),
            "catalog_page"
                | "catalog_refresh"
                | "configuration_select"
                | "configuration_page"
                | "plan_create"
                | "plan_input_choose"
                | "plan_parameter_set"
                | "plan_prepare"
        ) {
            let command = match ConfigurationRequest::decode(&request.operation, &request.payload) {
                Ok(command) => command,
                Err(code) => return ipc::error(Some(id), code),
            };
            if !self.info_sent.load(Ordering::Acquire) {
                return ipc::error(Some(id), ErrorCode::InvalidState);
            }
            if let Err(code) = self.provision(&mut permit) {
                return ipc::error(Some(id), code);
            }
            let configuration = permit.as_mut().expect("configuration acquired");
            if let (ConfigurationRequest::Refresh, Some(aside)) = (&command, aside) {
                *aside = Some(configuration.scan(id));
                return Vec::new();
            }
            return configuration
                .dispatch(command, id, choose)
                .unwrap_or_else(|code| ipc::error(Some(id), code));
        }
        if !matches!(request.operation.as_str(), "app_info" | "client_ready") {
            return ipc::error(Some(id), ErrorCode::UnknownOperation);
        }
        if request.payload.len() != 1 {
            return ipc::error(Some(id), ErrorCode::InvalidMessage);
        }
        let payload = match request.operation.as_str() {
            // `capabilities`: the fixed disclosure Informazioni shows (U-CAD-09).
            "app_info" => json!({
                "schemaVersion":1,
                "app_version":app_version(),
                "validation_available":false,
                "capabilities":crate::disclosure::payload(),
                "account_data":self.account_data(),
            }),
            "client_ready" if self.info_sent.load(Ordering::Acquire) => {
                json!({"schemaVersion":1,"ready":true})
            }
            _ => return ipc::error(Some(id), ErrorCode::InvalidState),
        };
        let bytes = match ipc::response(id, payload) {
            Ok(bytes) => bytes,
            Err(code) => return ipc::error(Some(id), code),
        };
        if request.operation == "app_info" {
            self.info_sent.store(true, Ordering::Release);
        } else {
            self.ready.store(true, Ordering::Release);
        }
        bytes
    }
}

#[cfg(test)]
mod cad_e2e;
#[cfg(test)]
mod fuzz;
#[cfg(test)]
mod lifecycle;
#[cfg(test)]
mod perf;
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn state() -> AppState {
        let state = AppState::new(false);
        #[cfg(target_os = "windows")]
        state
            .guards
            .resource_guard_ready
            .store(true, Ordering::Release);
        state
    }
    fn request(operation: &str, payload: Value) -> Vec<u8> {
        serde_json::to_vec(&json!({"schemaVersion":1,"request_id":"test_1","kind":"request","operation":operation,"payload":payload})).unwrap()
    }
    fn call(state: &AppState, raw: Option<&[u8]>) -> Value {
        serde_json::from_slice(&state.handle(
            "main",
            &Url::parse("tauri://localhost/").unwrap(),
            raw,
            &|| Err(ErrorCode::TechnicalFailure),
        ))
        .unwrap()
    }

    /// T-UR-108: while a slow source is read the window's requests are still
    /// answered, and a dialog holding the configuration only delays the scan.
    #[test]
    fn a_slow_rescan_leaves_the_window_answering() {
        let state = state();
        call(
            &state,
            Some(&request("app_info", json!({"schemaVersion":1}))),
        );
        let (release, slow) = std::sync::mpsc::channel::<()>();
        let slow = Mutex::new(slow);
        *state.gate.lock().unwrap() = Some(
            Configuration::new(lintra::AnalysisBundle::builtin().unwrap())
                .unwrap()
                .with_loader(std::sync::Arc::new(move || {
                    let _ = slow.lock().unwrap().recv();
                    lintra::AnalysisBundle::builtin()
                })),
        );
        let begin = |operation: &str, payload: Value| {
            state.begin(
                "main",
                &Url::parse("tauri://localhost/").unwrap(),
                Some(&request(operation, payload)),
                &|| Err(ErrorCode::TechnicalFailure),
            )
        };
        let refresh = json!({"schemaVersion":1});
        // A malformed request is refused at once, without reading anything.
        assert!(begin("catalog_refresh", json!({"schemaVersion":1,"path":"/x"})).is_ok());
        let Err(scan) = begin("catalog_refresh", refresh.clone()) else {
            panic!("the rescan ran on the window's thread")
        };
        let scanned = std::thread::scope(|scope| {
            let worker = scope.spawn(|| scan.run());
            let page = begin("catalog_page", json!({"schemaVersion":1,"offset":"0"}));
            let page: Value = serde_json::from_slice(&page.ok().unwrap()).unwrap();
            assert_eq!(page["kind"], "result", "{page}");
            assert!(!worker.is_finished());
            release.send(()).unwrap();
            worker.join().unwrap()
        });
        let dialog = state.gate.lock().unwrap();
        let Err(waiting) = state.finish(scanned) else {
            panic!("published under an open dialog")
        };
        drop(dialog);
        let reply: Value = serde_json::from_slice(&state.finish(waiting).ok().unwrap()).unwrap();
        assert_eq!(reply["request_id"], "test_1");
        assert_eq!(reply["payload"]["selection_kept"], false, "{reply}");
        // The window closed while the sources were read.
        let scan = begin("catalog_refresh", refresh).err().unwrap();
        state.close();
        release.send(()).unwrap();
        let reply: Value = serde_json::from_slice(&state.finish(scan.run()).ok().unwrap()).unwrap();
        assert_eq!(reply["error"]["code"], "IPC_STALE_CONTEXT", "{reply}");
    }

    /// M-FLUSSI-02 regression: the budget is the renderer's first request
    /// on WebKitGTK (Analisi rescans the catalog after it); it creates the
    /// configuration instead of answering IPC_INVALID_STATE.
    #[test]
    fn the_budget_read_first_creates_the_configuration() {
        let state = state();
        call(
            &state,
            Some(&request("app_info", json!({"schemaVersion":1}))),
        );
        assert!(state.gate.lock().unwrap().is_none());
        let budget = call(
            &state,
            Some(&request(
                "resource_budget_state",
                json!({"schemaVersion":1}),
            )),
        );
        assert_eq!(budget["kind"], "result", "{budget}");
        assert_eq!(budget["payload"]["state"], "unconfigured", "{budget}");
        assert!(state.gate.lock().unwrap().is_some());
    }

    #[test]
    fn catalog_boundary_checks_dtos_before_acquisition_and_preserves_native_selection() {
        let state = state();
        assert_eq!(
            call(
                &state,
                Some(&request(
                    "catalog_page",
                    json!({"schemaVersion":1,"offset":"0"})
                ))
            )["error"]["code"],
            "IPC_INVALID_STATE"
        );
        call(
            &state,
            Some(&request("app_info", json!({"schemaVersion":1}))),
        );
        for payload in [
            json!({"schemaVersion":1,"offset":0}),
            json!({"schemaVersion":1,"offset":"0","path":"SYNTHETIC"}),
        ] {
            assert_eq!(
                call(&state, Some(&request("catalog_page", payload)))["error"]["code"],
                "IPC_INVALID_MESSAGE"
            );
        }
        assert!(state.gate.lock().unwrap().is_none());
        *state.gate.lock().unwrap() =
            Some(Configuration::new(lintra::AnalysisBundle::builtin().unwrap()).unwrap());
        let catalog = call(
            &state,
            Some(&request(
                "catalog_page",
                json!({"schemaVersion":1,"offset":"0"}),
            )),
        );
        let selected = call(
            &state,
            Some(&request(
                "configuration_select",
                json!({"schemaVersion":1,
            "schema_ref":catalog["payload"]["entries"].as_array().unwrap().iter()
                .find(|e| e["flow_id"] == "SYNTHETIC").unwrap()["schema_ref"],"encoding":"utf8"}),
            )),
        );
        assert_eq!(selected["payload"]["flow_id"], "SYNTHETIC");
        let page = call(
            &state,
            Some(&request(
                "configuration_page",
                json!({"schemaVersion":1,
            "configuration_ref":selected["payload"]["configuration_ref"],"offset":"0"}),
            )),
        );
        assert_eq!(page["payload"]["descriptors"][0]["trace_id"], "T1");
        assert!(page["payload"].get("path").is_none());
        assert!(page["payload"].get("raw").is_none());
    }

    #[test]
    fn concurrent_prepare_and_schema_selection_cannot_publish_a_mixed_request() {
        let state = state();
        *state.gate.lock().unwrap() =
            Some(Configuration::new(lintra::AnalysisBundle::builtin().unwrap()).unwrap());
        call(
            &state,
            Some(&request("app_info", json!({"schemaVersion":1}))),
        );
        let catalog = call(
            &state,
            Some(&request(
                "catalog_page",
                json!({"schemaVersion":1,"offset":"0"}),
            )),
        );
        let schema_ref = catalog["payload"]["entries"][0]["schema_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        let selected = call(
            &state,
            Some(&request(
                "configuration_select",
                json!({"schemaVersion":1,"schema_ref":schema_ref,"encoding":"utf8"}),
            )),
        );
        let configuration_ref = selected["payload"]["configuration_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        let page = call(
            &state,
            Some(&request(
                "configuration_page",
                json!({"schemaVersion":1,"configuration_ref":configuration_ref,"offset":"0"}),
            )),
        );
        let trace_ref = page["payload"]["descriptors"][0]["trace_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        let draft = call(
            &state,
            Some(&request(
                "plan_create",
                json!({"schemaVersion":1,"configuration_ref":configuration_ref,"mode":"local_only","trace_ref":trace_ref}),
            )),
        );
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("synthetic.txt");
        std::fs::write(&path, b"001A  \n").unwrap();
        let picked:Value=serde_json::from_slice(&state.handle("main",&Url::parse("tauri://localhost/").unwrap(),
            Some(&request("plan_input_choose",json!({"schemaVersion":1,"plan_ref":draft["payload"]["plan_ref"],"trace_ref":trace_ref}))),&||Ok(Some(path.clone())))).unwrap();
        let plan_ref = picked["payload"]["plan_ref"].as_str().unwrap().to_owned();
        let barrier = std::sync::Barrier::new(2);
        let (prepared, changed) = std::thread::scope(|scope| {
            let prepare = scope.spawn(|| {
                barrier.wait();
                call(
                    &state,
                    Some(&request(
                        "plan_prepare",
                        json!({"schemaVersion":1,"plan_ref":plan_ref}),
                    )),
                )
            });
            let select = scope.spawn(|| {
                barrier.wait();
                call(
                    &state,
                    Some(&request(
                        "configuration_select",
                        json!({"schemaVersion":1,"schema_ref":schema_ref,"encoding":"utf8"}),
                    )),
                )
            });
            (prepare.join().unwrap(), select.join().unwrap())
        });
        if prepared["kind"] == "result" {
            assert_eq!(prepared["payload"]["plan_ref"], plan_ref);
            assert_eq!(
                prepared["payload"]["schema_hash"],
                selected["payload"]["schema_hash"]
            );
        } else {
            assert!(matches!(
                prepared["error"]["code"].as_str(),
                Some("IPC_BUSY" | "IPC_STALE_CONTEXT")
            ));
        }
        assert!(changed["kind"] == "result" || changed["error"]["code"] == "IPC_BUSY");
    }

    #[test]
    fn shared_wire_vectors_match_the_real_dispatcher() {
        let vectors: Value =
            serde_json::from_str(include_str!("../../tests/ipc-vectors.json")).unwrap();
        for vector in vectors.as_array().unwrap() {
            let result = call(
                &state(),
                Some(vector["request"].as_str().unwrap().as_bytes()),
            );
            assert_eq!(result, vector["response"], "{}", vector["name"]);
        }
    }

    #[test]
    fn startup_handshake_has_no_validator_and_commits_after_valid_frames() {
        let state = state();
        assert_eq!(
            call(
                &state,
                Some(&request("client_ready", json!({"schemaVersion":1})))
            )["error"]["code"],
            "IPC_INVALID_STATE"
        );
        assert!(!state.ready());
        let info = call(
            &state,
            Some(&request("app_info", json!({"schemaVersion":1}))),
        );
        assert_eq!(info["payload"]["validation_available"], false);
        assert_eq!(
            info["payload"]["capabilities"],
            crate::disclosure::payload()
        );
        assert_eq!(info["request_id"], "test_1");
        assert_eq!(
            call(
                &state,
                Some(&request("client_ready", json!({"schemaVersion":1})))
            )["payload"]["ready"],
            true
        );
        assert!(state.ready());
    }

    /// U-CAD-02 through the real entry point: same gating as the other
    /// backend operations, an empty slot in production (no producer before
    /// U-CAD-05) and no way to name, forge or approve a candidate.
    #[test]
    fn history_candidate_operations_are_gated_and_cannot_forge_a_candidate() {
        let state = state();
        let empty = json!({"schemaVersion":1,"candidate":null});
        let forged =
            json!({"schemaVersion":1,"instance_id":"a".repeat(32),"candidate_id":"b".repeat(32)});
        let decide = json!({"schemaVersion":1,"candidate":forged,"confirmation":"APPROVE 1 00","decision":"abandon"});
        let approve = json!({"schemaVersion":1,"candidate":forged,"confirmation":"APPROVE 1 00","format":"jsonl"});
        let code = |operation: &str, payload: &Value| {
            call(&state, Some(&request(operation, payload.clone())))["error"]["code"].clone()
        };
        assert_eq!(code("history_candidate_state", &empty), "IPC_INVALID_STATE");
        call(
            &state,
            Some(&request("app_info", json!({"schemaVersion":1}))),
        );
        // `app_info` sent (the gate of every backend operation, not
        // `client_ready`), configuration not yet acquired.
        assert_eq!(
            code("history_candidate_decide", &decide),
            "IPC_INVALID_STATE"
        );
        assert_eq!(
            code("history_candidate_approve", &approve),
            "IPC_INVALID_STATE"
        );
        *state.gate.lock().unwrap() =
            Some(Configuration::new(lintra::AnalysisBundle::builtin().unwrap()).unwrap());
        assert_eq!(
            call(&state, Some(&request("history_candidate_state", empty)))["payload"],
            json!({"schemaVersion":1,"candidate":null,"state":null,"review":null})
        );
        assert_eq!(
            code(
                "history_candidate_state",
                &json!({"schemaVersion":1,"candidate":forged})
            ),
            "IPC_STALE_CONTEXT"
        );
        assert_eq!(
            code("history_candidate_decide", &decide),
            "IPC_STALE_CONTEXT"
        );
        // A forged candidate is refused before any native dialog opens.
        assert_eq!(
            code("history_candidate_approve", &approve),
            "IPC_STALE_CONTEXT"
        );
        let mut approve_by_decide = decide.clone();
        approve_by_decide["decision"] = json!("approve");
        assert_eq!(
            code("history_candidate_decide", &approve_by_decide),
            "IPC_INVALID_MESSAGE"
        );
        let mut with_path = approve.clone();
        with_path["path"] = json!("/tmp/r.jsonl");
        assert_eq!(
            code("history_candidate_approve", &with_path),
            "IPC_INVALID_MESSAGE"
        );
        let mut with_review = decide.clone();
        with_review["review"] = json!({"candidate_revision":"1"});
        assert_eq!(
            code("history_candidate_decide", &with_review),
            "IPC_INVALID_MESSAGE"
        );
        for operation in [
            "history_approve",
            "history_commit",
            "history_candidate_publish",
        ] {
            assert_eq!(code(operation, &decide), "IPC_UNKNOWN_OPERATION");
        }
    }

    /// U-CAD-03 through the real entry point: same gating as the other
    /// backend operations, no archive without a key, and no operation that
    /// takes a path or names a key file. An archive is created only by name,
    /// with a key and the per-account folder (U-OPS-03).
    #[test]
    fn history_preflight_operations_are_gated_and_take_no_path() {
        let state = state();
        let code = |operation: &str, payload: Value| {
            call(&state, Some(&request(operation, payload)))["error"]["code"].clone()
        };
        let empty = json!({"schemaVersion":1});
        assert_eq!(
            code("history_archive_state", empty.clone()),
            "IPC_INVALID_STATE"
        );
        call(
            &state,
            Some(&request("app_info", json!({"schemaVersion":1}))),
        );
        assert_eq!(
            code("history_archive_choose", empty.clone()),
            "IPC_INVALID_STATE"
        );
        *state.gate.lock().unwrap() =
            Some(Configuration::new(lintra::AnalysisBundle::builtin().unwrap()).unwrap());
        assert_eq!(
            call(
                &state,
                Some(&request("history_archive_state", empty.clone()))
            )["payload"],
            json!({"schemaVersion":1,"key":null,"archive":null,"rejection":null})
        );
        assert_eq!(
            code("history_archive_choose", empty.clone()),
            "IPC_INVALID_STATE"
        );
        assert_eq!(
            code(
                "history_key_choose",
                json!({"schemaVersion":1,"key_id":"k","path":"/k"})
            ),
            "IPC_INVALID_MESSAGE"
        );
        assert_eq!(
            code("history_archive_create", empty.clone()),
            "IPC_INVALID_MESSAGE"
        );
        assert_eq!(
            code(
                "history_archive_create",
                json!({"schemaVersion":1,"name":"../cad"})
            ),
            "IPC_INVALID_MESSAGE"
        );
        assert_eq!(
            code(
                "history_archive_create",
                json!({"schemaVersion":1,"name":"cad"})
            ),
            "IPC_INVALID_STATE"
        );
        // U-OPS-06: a backup needs a verified archive.
        assert_eq!(
            code(
                "history_archive_backup",
                json!({"schemaVersion":1,"name":"x"})
            ),
            "IPC_INVALID_MESSAGE"
        );
        assert_eq!(
            code(
                "history_archive_backup",
                json!({"schemaVersion":1,"archive_ref":"0".repeat(32)})
            ),
            "IPC_INVALID_STATE"
        );
        // U-OPS-08: a restore needs the key.
        assert_eq!(
            code(
                "history_archive_restore",
                json!({"schemaVersion":1,"name":"x"})
            ),
            "IPC_INVALID_MESSAGE"
        );
        assert_eq!(
            code("history_archive_restore", empty.clone()),
            "IPC_INVALID_STATE"
        );
        for operation in ["history_archive_open", "history_key_load"] {
            assert_eq!(code(operation, empty.clone()), "IPC_UNKNOWN_OPERATION");
        }
    }

    /// U-OPS-03: `app_info` says whether the per-account data root is usable,
    /// and why not, without any path.
    #[test]
    fn app_info_reports_the_per_account_root() {
        let info = |state: &AppState| {
            call(
                state,
                Some(&request("app_info", json!({"schemaVersion":1}))),
            )["payload"]["account_data"]
                .clone()
        };
        assert_eq!(info(&state()), "unavailable");
        let refused = state();
        let _ = refused.account.set(Err("unsafe"));
        assert_eq!(info(&refused), "unsafe");
        let files = crate::history::preflight::fixture::files();
        let ready = state();
        let _ = ready.account.set(crate::account::AccountData::provision(
            &files.private_dir("local"),
        ));
        assert_eq!(info(&ready), "ready");
    }

    /// U-OPS-03: a configuration creates archives in the account's
    /// `archives`, and none without the account root.
    #[test]
    fn archives_are_created_in_the_account_folder_only() {
        use crate::history::preflight::{
            PreflightRequest,
            fixture::{KEY_ID, Picks, files},
        };
        let files = files();
        let picks = Picks {
            key: Some(files.key.clone()),
            archive: None,
        };
        let account = crate::account::AccountData::provision(&files.private_dir("local")).unwrap();
        let create = |configuration: &mut Configuration| {
            configuration
                .history_preflight(
                    PreflightRequest::ChooseKey {
                        key_id: KEY_ID.into(),
                    },
                    "t",
                    &picks,
                )
                .unwrap();
            configuration.history_preflight(
                PreflightRequest::CreateArchive { name: "cad".into() },
                "t",
                &picks,
            )
        };
        let builtin = || Configuration::new(lintra::AnalysisBundle::builtin().unwrap()).unwrap();
        assert_eq!(
            create(&mut builtin().with_account(None)).err(),
            Some(ErrorCode::InvalidState)
        );
        let answer: Value =
            serde_json::from_slice(&create(&mut builtin().with_account(Some(&account))).unwrap())
                .unwrap();
        assert_eq!(answer["payload"]["rejection"], Value::Null, "{answer}");
        assert!(account.archives().join("cad/lintra.db").is_file());
    }

    #[test]
    fn invalid_calls_and_forged_intentions_never_advance_state() {
        let state = state();
        assert_eq!(call(&state, None)["error"]["code"], "IPC_INVALID_MESSAGE");
        assert_eq!(
            call(&state, Some(b"\xff"))["error"]["code"],
            "IPC_INVALID_MESSAGE"
        );
        for operation in ["approve", "persist", "read_file", "execute_sql"] {
            assert_eq!(
                call(
                    &state,
                    Some(&request(operation, json!({"schemaVersion":1})))
                )["error"]["code"],
                "IPC_UNKNOWN_OPERATION"
            );
        }
        assert_eq!(
            call(
                &state,
                Some(&request("validation_start", json!({"schemaVersion":1})))
            )["error"]["code"],
            "IPC_INVALID_MESSAGE"
        );
        assert_eq!(
            call(
                &state,
                Some(&request(
                    "app_info",
                    json!({"schemaVersion":1,"path":"SYNTHETIC"})
                ))
            )["error"]["code"],
            "IPC_INVALID_MESSAGE"
        );
        assert!(!state.info_sent.load(Ordering::Acquire));
        assert!(!state.ready());
    }

    #[test]
    fn owner_close_and_bounded_ingress_are_backend_checks() {
        let state = state();
        let raw = request("app_info", json!({"schemaVersion":1}));
        for (label, origin) in [
            ("other", "tauri://localhost/"),
            ("main", "https://tauri.localhost/"),
            ("main", "http://ipc.localhost/"),
        ] {
            let value: Value = serde_json::from_slice(&state.handle(
                label,
                &Url::parse(origin).unwrap(),
                Some(&raw),
                &|| Err(ErrorCode::TechnicalFailure),
            ))
            .unwrap();
            assert_eq!(value["error"]["code"], "IPC_UNAUTHORIZED");
        }
        {
            let _held = state.gate.lock().unwrap();
            assert_eq!(call(&state, Some(&raw))["error"]["code"], "IPC_BUSY");
        }
        assert!(!state.info_sent.load(Ordering::Acquire));
        state.close();
        assert_eq!(
            call(&state, Some(&raw))["error"]["code"],
            "IPC_STALE_CONTEXT"
        );
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn webview_guard_readiness_cannot_be_forged_by_the_payload() {
        let state = AppState::new(false);
        let raw = request("app_info", json!({"schemaVersion":1}));
        assert_eq!(
            call(&state, Some(&raw))["error"]["code"],
            "IPC_TECHNICAL_FAILURE"
        );
        state
            .guards
            .resource_guard_ready
            .store(true, Ordering::Release);
        state
            .guards
            .resource_guard_failed
            .store(true, Ordering::Release);
        assert_eq!(
            call(&state, Some(&raw))["error"]["code"],
            "IPC_TECHNICAL_FAILURE"
        );
    }
}
