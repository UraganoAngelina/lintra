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
use tauri::{Manager, State, WebviewWindow, WebviewWindowBuilder, webview::NewWindowResponse};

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

#[tauri::command]
fn lintra_ipc(
    window: WebviewWindow,
    request: tauri::ipc::Request<'_>,
    state: State<'_, AppState>,
) -> tauri::ipc::Response {
    let bytes = match window.url() {
        Ok(origin) => {
            let raw = match request.body() {
                tauri::ipc::InvokeBody::Raw(bytes) => Some(bytes.as_slice()),
                tauri::ipc::InvokeBody::Json(_) => None,
            };
            state.handle(
                window.label(),
                &origin,
                raw,
                &WindowNative {
                    window: &window,
                    state: &state,
                },
            )
        }
        Err(_) => ipc::error(None, ipc::ErrorCode::TechnicalFailure),
    };
    if state.smoke && state.ready() {
        println!("LINTRA_DESKTOP_READY");
        window.app_handle().exit(0);
    }
    tauri::ipc::Response::new(bytes)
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
        .invoke_handler(tauri::generate_handler![lintra_ipc])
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
