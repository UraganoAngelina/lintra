#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod account;
mod budget;
mod configuration;
mod disclosure;
mod exports;
mod history;
mod ipc;
mod jobs;
mod native_picker;
mod progress;
mod results;
mod security;
mod state;
// Applied on Windows only; the pure fitting logic is tested on every OS.
#[cfg(any(target_os = "windows", test))]
mod window_fit;
#[cfg(target_os = "windows")]
mod windows_request_guard;

use security::local_asset_origin;
#[cfg(target_os = "windows")]
use security::local_resource_origin;
use state::AppState;
#[cfg(target_os = "windows")]
use state::GuardCounters;
use tauri::{Manager, WebviewWindow, WebviewWindowBuilder, webview::NewWindowResponse};

/// Native dialogs owned by the calling window. Each answer obtained while
/// the application is closing is stale: a late dialog cannot resurrect a
/// selection or a confirmation of a closed instance.
struct WindowNative<'a> {
    window: &'a WebviewWindow,
    state: &'a AppState,
}
impl WindowNative<'_> {
    fn live<T>(&self, answer: T) -> Result<T, ipc::ErrorCode> {
        if self.state.closed() {
            return Err(ipc::ErrorCode::StaleContext);
        }
        Ok(answer)
    }
}
impl state::Native for WindowNative<'_> {
    fn choose_workbook(&self) -> Result<Option<std::path::PathBuf>, ipc::ErrorCode> {
        self.live(native_picker::pick(
            self.window,
            "Scegli la specifica del tracciato (.xlsx)",
            false,
            None,
        )?)
    }
    fn choose_input(&self) -> Result<Option<std::path::PathBuf>, ipc::ErrorCode> {
        self.live(native_picker::choose(self.window)?)
    }
}
impl history::preflight::Pickers for WindowNative<'_> {
    fn key_file(&self) -> Result<Option<std::path::PathBuf>, ipc::ErrorCode> {
        self.live(native_picker::pick(
            self.window,
            "Seleziona il file della chiave",
            false,
            None,
        )?)
    }
    fn archive_folder(&self) -> Result<Option<std::path::PathBuf>, ipc::ErrorCode> {
        self.live(native_picker::pick(
            self.window,
            "Seleziona la cartella dell'archivio storico",
            true,
            None,
        )?)
    }
    fn archive_folder_in(
        &self,
        start: &std::path::Path,
    ) -> Result<Option<std::path::PathBuf>, ipc::ErrorCode> {
        self.live(native_picker::pick(
            self.window,
            "Seleziona la cartella dell'archivio storico",
            true,
            Some(start),
        )?)
    }
    fn confirm_import(&self, title: &str, message: &str) -> Result<bool, ipc::ErrorCode> {
        self.live(native_picker::confirm(self.window, title, message)?)
    }
}
impl history::origins::EvidenceDialogs for WindowNative<'_> {
    fn evidence_document(&self) -> Result<Option<std::path::PathBuf>, ipc::ErrorCode> {
        self.live(native_picker::pick(
            self.window,
            "Seleziona il documento che attesta l'origine",
            false,
            None,
        )?)
    }
    fn confirm_origin(&self, title: &str, message: &str) -> Result<bool, ipc::ErrorCode> {
        self.live(native_picker::confirm(self.window, title, message)?)
    }
}
impl history::read::KeyDialog for WindowNative<'_> {
    fn record_key(
        &self,
        title: &str,
        fields: &[(String, usize)],
    ) -> Result<Option<Vec<String>>, ipc::ErrorCode> {
        self.live(native_picker::record_key(self.window, title, fields)?)
    }
}
impl exports::ExportDialogs for WindowNative<'_> {
    fn save(&self, extension: &str) -> Result<Option<std::path::PathBuf>, ipc::ErrorCode> {
        self.live(native_picker::save(self.window, extension)?)
    }
    fn confirm(&self, title: &str, message: &str) -> Result<bool, ipc::ErrorCode> {
        self.live(native_picker::confirm(self.window, title, message)?)
    }
}

/// The one command of the window. It runs on the window's thread, where the
/// native dialogs live, and answers there; only a rescan of the schema sources
/// is read by a worker, so the window keeps handling events (T-UR-108).
fn lintra_ipc(invoke: tauri::ipc::Invoke) -> bool {
    let tauri::ipc::Invoke {
        message, resolver, ..
    } = invoke;
    if message.command() != "lintra_ipc" {
        return false;
    }
    let webview = message.webview_ref();
    let Some(window) = webview.app_handle().get_webview_window(webview.label()) else {
        let error = ipc::error(None, ipc::ErrorCode::Unauthorized);
        resolver.resolve(tauri::ipc::Response::new(error));
        return true;
    };
    let state = window.state::<AppState>();
    let answer = match window.url() {
        Ok(origin) => {
            let raw = match message.payload() {
                tauri::ipc::InvokeBody::Raw(bytes) => Some(bytes.as_slice()),
                tauri::ipc::InvokeBody::Json(_) => None,
            };
            state.begin(
                window.label(),
                &origin,
                raw,
                &WindowNative {
                    window: &window,
                    state: &state,
                },
            )
        }
        Err(_) => Ok(ipc::error(None, ipc::ErrorCode::TechnicalFailure)),
    };
    if state.smoke && state.ready() {
        println!("LINTRA_DESKTOP_READY");
        window.app_handle().exit(0);
    }
    match answer {
        Ok(bytes) => resolver.resolve(tauri::ipc::Response::new(bytes)),
        Err(scan) => scan_aside(window.app_handle().clone(), scan, resolver),
    }
    true
}

/// Reads the schema sources on a worker and puts the result in use on the
/// window's thread, like every other change of the configuration. The worker
/// only reads and owns nothing: at exit it is not waited for.
fn scan_aside(
    app: tauri::AppHandle,
    scan: configuration::Scan,
    resolver: tauri::ipc::InvokeResolver<tauri::Wry>,
) {
    let (id, unanswered) = (scan.request_id.clone(), resolver.clone());
    let worker = std::thread::Builder::new()
        .name("lintra-desktop-catalog".into())
        .spawn(move || {
            let mut scanned = scan.run();
            loop {
                let (answer, answered) = std::sync::mpsc::channel();
                let target = app.clone();
                let sent = app.run_on_main_thread(move || {
                    let _ = answer.send(target.state::<AppState>().finish(scanned));
                });
                // Without a window loop there is nobody left to answer.
                let (Ok(()), Ok(finished)) = (sent, answered.recv()) else {
                    return;
                };
                match finished {
                    Ok(bytes) => return resolver.resolve(tauri::ipc::Response::new(bytes)),
                    Err(waiting) => scanned = waiting,
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        });
    if worker.is_err() {
        let error = ipc::error(Some(&id), ipc::ErrorCode::TechnicalFailure);
        unanswered.resolve(tauri::ipc::Response::new(error));
    }
}

/// ADR-MIG-002: on Windows every mutable per-account file lives under
/// `%LOCALAPPDATA%\Lintra`, never in the Roaming profile, which a domain may
/// copy to a server: `config` holds resource-budget.json, `webview` the
/// WebView2 profile. Returns (configuration, WebView profile). T-MIG-P8-04.
#[cfg(any(target_os = "windows", test))]
fn windows_account_directories(
    local_app_data: &std::path::Path,
) -> (std::path::PathBuf, std::path::PathBuf) {
    let root = local_app_data.join("Lintra");
    (root.join("config"), root.join("webview"))
}

fn main() {
    let shell_smoke = std::env::args()
        .skip(1)
        .any(|arg| arg == "--shell-smoke-test");
    tauri::Builder::default()
        .manage(AppState::new(
            std::env::args().skip(1).any(|arg| arg == "--smoke-test"),
        ))
        .setup(move |app| {
            // The version the build's configuration declares (M-FLUSSI-07).
            let _ = state::APP_VERSION.set(app.package_info().version.to_string());
            // D09: per-user configuration directory for resource-budget.json.
            // Linux: not resolvable means no budget can be configured
            // (documented). Windows: without %LOCALAPPDATA% the WebView2
            // profile would have no private place either, so startup fails.
            #[cfg(not(target_os = "windows"))]
            if let Ok(directory) = app.path().app_config_dir() {
                let _ = app.state::<AppState>().budget_directory.set(directory);
            }
            #[cfg(target_os = "windows")]
            let (budget, webview_profile) =
                windows_account_directories(&app.path().local_data_dir()?);
            #[cfg(target_os = "windows")]
            let _ = app.state::<AppState>().budget_directory.set(budget);
            // U-OPS-03: `%LOCALAPPDATA%\Lintra` on Windows (as `config` and
            // `webview` above), `$XDG_DATA_HOME/Lintra` on Linux. A failure
            // does not stop the window: `app_info` reports it and no run starts.
            let account = app
                .path()
                .local_data_dir()
                .map_err(|_| "unavailable")
                .and_then(|local| account::AccountData::provision(&local));
            let _ = app.state::<AppState>().account.set(account);
            let config = app
                .config()
                .app
                .windows
                .iter()
                .find(|window| window.label == "main")
                .ok_or("manca la configurazione della finestra principale")?;
            let window = WebviewWindowBuilder::from_config(app, config)?
                .on_navigation(local_asset_origin)
                .on_new_window(|_, _| NewWindowResponse::Deny)
                .on_page_load(move |window, payload| {
                    if !local_asset_origin(payload.url()) {
                        window.app_handle().exit(1);
                    } else if shell_smoke
                        && payload.event() == tauri::webview::PageLoadEvent::Finished
                    {
                        println!("LINTRA_DESKTOP_SHELL_READY");
                        window.app_handle().exit(0);
                    }
                });
            #[cfg(target_os = "windows")]
            // Built hidden and shown only after the fit below: when the fit
            // ran on a visible window, the first show could restore the
            // pre-fit placement and leave it past the work area (T-MIG-P5-08,
            // seen on the Windows 11 VM in 2 to 5 launches out of 32).
            let window = window
                .on_web_resource_request(|_, response| {
                    security::restrict_document_connections(response.headers_mut());
                })
                .data_directory(webview_profile)
                .visible(false);
            let built = window.build()?;
            // Windows lets the app place its window, so it must keep it inside
            // the work area (Tauri brief). Wayland compositors own placement and
            // apply size requests asynchronously, so no fit is attempted there.
            // Best effort: an unmeasurable monitor keeps the configured size.
            #[cfg(target_os = "windows")]
            window_fit::fit_window(
                &built,
                (
                    config.min_width.unwrap_or(0.0),
                    config.min_height.unwrap_or(0.0),
                ),
            )
            .ok();
            #[cfg(target_os = "windows")]
            built.show()?;
            #[cfg(target_os = "windows")]
            windows_request_guard::install(&built, app.state::<AppState>().guards.clone())?;
            #[cfg(not(target_os = "windows"))]
            let _ = built;
            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(
                event,
                tauri::WindowEvent::CloseRequested { .. } | tauri::WindowEvent::Destroyed
            ) {
                window.state::<AppState>().close();
            }
        })
        .invoke_handler(lintra_ipc)
        .build(tauri::generate_context!())
        .expect("impossibile avviare l’app desktop")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                app.state::<AppState>().shutdown();
            }
        });
}

#[cfg(test)]
mod account_directory_tests {
    use super::windows_account_directories;
    use std::path::Path;
    #[test]
    fn windows_account_data_stays_under_local_app_data_lintra() {
        let local = Path::new("C:/Users/test/AppData/Local");
        let (config, webview) = windows_account_directories(local);
        assert_eq!(config, local.join("Lintra").join("config"));
        assert_eq!(webview, local.join("Lintra").join("webview"));
        for path in [&config, &webview] {
            assert!(path.starts_with(local));
            assert!(!path.to_string_lossy().contains("Roaming"));
        }
    }
}
