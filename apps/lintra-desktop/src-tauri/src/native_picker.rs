//! Called only from the owned-window synchronous Tauri command on the GUI thread.
use crate::ipc::ErrorCode;
use std::path::PathBuf;
use tauri::WebviewWindow;

/// Input file of a validation plan.
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) fn choose(window: &WebviewWindow) -> Result<Option<PathBuf>, ErrorCode> {
    pick(window, "Seleziona il file di input", false, None)
}

/// One existing file, or one existing folder when `folder` (the historical
/// archive, U-CAD-03), the dialog opened on `start` when given (D-09). The
/// selection never leaves Rust.
#[cfg(target_os = "linux")]
pub(crate) fn pick(
    window: &WebviewWindow,
    title: &str,
    folder: bool,
    start: Option<&std::path::Path>,
) -> Result<Option<PathBuf>, ErrorCode> {
    use gtk::prelude::*;
    if !gtk::is_initialized_main_thread() {
        return Err(ErrorCode::TechnicalFailure);
    }
    let parent = window
        .gtk_window()
        .map_err(|_| ErrorCode::TechnicalFailure)?;
    choose_gtk(parent.upcast_ref(), title, folder, start)
}

#[cfg(target_os = "linux")]
fn choose_gtk(
    parent: &gtk::Window,
    title: &str,
    folder: bool,
    start: Option<&std::path::Path>,
) -> Result<Option<PathBuf>, ErrorCode> {
    use gtk::prelude::*;
    let dialog = gtk::FileChooserDialog::with_buttons(
        Some(title),
        Some(parent),
        if folder {
            gtk::FileChooserAction::SelectFolder
        } else {
            gtk::FileChooserAction::Open
        },
        &[
            ("Annulla", gtk::ResponseType::Cancel),
            ("Seleziona", gtk::ResponseType::Accept),
        ],
    );
    dialog.set_modal(true);
    dialog.set_destroy_with_parent(true);
    dialog.set_select_multiple(false);
    dialog.set_local_only(true);
    dialog.set_preview_widget_active(false);
    // An archive folder is chosen, never made here: a new folder would not
    // be private, and archive creation is explicit elsewhere.
    dialog.set_create_folders(false);
    if let Some(start) = start {
        // A start folder that cannot be shown leaves the dialog's default.
        dialog.set_current_folder(start);
    }
    let response = dialog.run();
    let path = if response == gtk::ResponseType::Accept {
        dialog
            .filename()
            .map(Some)
            .ok_or(ErrorCode::TechnicalFailure)
    } else {
        Ok(None)
    };
    dialog.close();
    path
}

/// Native save dialog of an export (T-MIG-P4-10). The operator chooses the
/// report file; its summary sidecar `<name>.summary.json` is named in the
/// title. An omitted extension is added; overwrite is never confirmed here,
/// because Rust asks for it separately from any destination warning.
#[cfg(target_os = "linux")]
pub(crate) fn save(window: &WebviewWindow, extension: &str) -> Result<Option<PathBuf>, ErrorCode> {
    use gtk::prelude::*;
    if !gtk::is_initialized_main_thread() {
        return Err(ErrorCode::TechnicalFailure);
    }
    let parent = window
        .gtk_window()
        .map_err(|_| ErrorCode::TechnicalFailure)?;
    save_gtk(parent.upcast_ref(), extension)
}

#[cfg(target_os = "linux")]
fn save_gtk(parent: &gtk::Window, extension: &str) -> Result<Option<PathBuf>, ErrorCode> {
    use gtk::prelude::*;
    let dialog = gtk::FileChooserDialog::with_buttons(
        Some("Salva il report (insieme al riepilogo .summary.json)"),
        Some(parent),
        gtk::FileChooserAction::Save,
        &[
            ("Annulla", gtk::ResponseType::Cancel),
            ("Salva", gtk::ResponseType::Accept),
        ],
    );
    dialog.set_modal(true);
    dialog.set_destroy_with_parent(true);
    dialog.set_local_only(true);
    dialog.set_do_overwrite_confirmation(false);
    dialog.set_current_name(&format!("report.{extension}"));
    let filter = gtk::FileFilter::new();
    filter.add_pattern(&format!("*.{extension}"));
    filter.set_name(Some(&format!("Report .{extension}")));
    dialog.add_filter(filter);
    let response = dialog.run();
    let path = if response == gtk::ResponseType::Accept {
        dialog
            .filename()
            .map(|path| Some(with_extension(path, extension)))
            .ok_or(ErrorCode::TechnicalFailure)
    } else {
        Ok(None)
    };
    dialog.close();
    path
}

/// Native confirmation with a safe default (Annulla). `Ok(true)` only when
/// the operator explicitly confirms this message.
#[cfg(target_os = "linux")]
pub(crate) fn confirm(
    window: &WebviewWindow,
    title: &str,
    message: &str,
) -> Result<bool, ErrorCode> {
    use gtk::prelude::*;
    if !gtk::is_initialized_main_thread() {
        return Err(ErrorCode::TechnicalFailure);
    }
    let parent = window
        .gtk_window()
        .map_err(|_| ErrorCode::TechnicalFailure)?;
    let dialog = gtk::MessageDialog::new(
        Some(parent.upcast_ref::<gtk::Window>()),
        gtk::DialogFlags::MODAL | gtk::DialogFlags::DESTROY_WITH_PARENT,
        gtk::MessageType::Warning,
        gtk::ButtonsType::None,
        title,
    );
    dialog.set_secondary_text(Some(message));
    dialog.add_button("Annulla", gtk::ResponseType::Cancel);
    dialog.add_button("Conferma", gtk::ResponseType::Accept);
    dialog.set_default_response(gtk::ResponseType::Cancel);
    let response = dialog.run();
    dialog.close();
    Ok(response == gtk::ResponseType::Accept)
}

/// Native dialog of a record lookup (U-CAD-07): one labelled text field per
/// key component, limited to the field width. The values stay in Rust;
/// `None` when the operator cancels. The default button is «Cerca».
#[cfg(target_os = "linux")]
pub(crate) fn record_key(
    window: &WebviewWindow,
    title: &str,
    fields: &[(String, usize)],
) -> Result<Option<Vec<String>>, ErrorCode> {
    use gtk::prelude::*;
    if !gtk::is_initialized_main_thread() {
        return Err(ErrorCode::TechnicalFailure);
    }
    let parent = window
        .gtk_window()
        .map_err(|_| ErrorCode::TechnicalFailure)?;
    record_key_gtk(parent.upcast_ref(), title, fields)
}

#[cfg(target_os = "linux")]
fn record_key_gtk(
    parent: &gtk::Window,
    title: &str,
    fields: &[(String, usize)],
) -> Result<Option<Vec<String>>, ErrorCode> {
    use gtk::prelude::*;
    let dialog = gtk::Dialog::with_buttons(
        Some(title),
        Some(parent),
        gtk::DialogFlags::MODAL | gtk::DialogFlags::DESTROY_WITH_PARENT,
        &[
            ("Annulla", gtk::ResponseType::Cancel),
            ("Cerca", gtk::ResponseType::Accept),
        ],
    );
    let grid = gtk::Grid::new();
    grid.set_row_spacing(8);
    grid.set_column_spacing(12);
    grid.set_border_width(12);
    let mut entries = Vec::with_capacity(fields.len());
    for (row, (label, width)) in fields.iter().enumerate() {
        let row = i32::try_from(row).map_err(|_| ErrorCode::TechnicalFailure)?;
        let width = i32::try_from(*width).map_err(|_| ErrorCode::TechnicalFailure)?;
        let name = gtk::Label::new(Some(label));
        name.set_xalign(0.0);
        let entry = gtk::Entry::new();
        entry.set_max_length(width);
        entry.set_width_chars(width.min(40));
        entry.set_activates_default(true);
        name.set_mnemonic_widget(Some(&entry));
        grid.attach(&name, 0, row, 1, 1);
        grid.attach(&entry, 1, row, 1, 1);
        entries.push(entry);
    }
    dialog.content_area().add(&grid);
    dialog.set_default_response(gtk::ResponseType::Accept);
    dialog.show_all();
    let response = dialog.run();
    let values = (response == gtk::ResponseType::Accept)
        .then(|| entries.iter().map(|e| e.text().to_string()).collect());
    dialog.close();
    Ok(values)
}

/// Append `.extension` when the chosen name has none; a different explicit
/// extension is kept and later rejected by the export preflight.
fn with_extension(path: PathBuf, extension: &str) -> PathBuf {
    if path.extension().is_some() {
        path
    } else {
        path.with_extension(extension)
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use gtk::prelude::*;
    use std::{cell::Cell, rc::Rc, time::Duration};

    #[test]
    #[ignore = "Requires an owned native GTK display; run selectively in foreground"]
    fn real_gtk_picker_preserves_the_native_selected_path() {
        gtk::init().unwrap();
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("synthetic input = file.txt");
        std::fs::write(&path, b"001A  \n").unwrap();
        let parent = gtk::Window::new(gtk::WindowType::Toplevel);
        parent.set_title("Lintra · Prova scelta input sintetico");
        parent.show();
        let selected = Rc::new(Cell::new(false));
        let callback_selected = selected.clone();
        let callback_path = path.clone();
        let callback_parent = parent.clone();
        let accept = gtk::glib::timeout_add_local(Duration::from_millis(250), move || {
            for window in gtk::Window::list_toplevels() {
                if let Ok(dialog) = window.downcast::<gtk::FileChooserDialog>()
                    && dialog.transient_for().as_ref() == Some(&callback_parent)
                {
                    if !callback_selected.get() {
                        assert!(dialog.set_filename(&callback_path));
                        callback_selected.set(true);
                    }
                    // GTK resolves the selected folder/file asynchronously.
                    if dialog.filename().as_ref() == Some(&callback_path) {
                        dialog.response(gtk::ResponseType::Accept);
                    }
                }
            }
            gtk::glib::ControlFlow::Continue
        });
        let timeout_parent = parent.clone();
        let timeout = gtk::glib::timeout_add_local(Duration::from_secs(10), move || {
            for window in gtk::Window::list_toplevels() {
                if let Ok(dialog) = window.downcast::<gtk::FileChooserDialog>()
                    && dialog.transient_for().as_ref() == Some(&timeout_parent)
                {
                    dialog.response(gtk::ResponseType::Cancel);
                }
            }
            gtk::glib::ControlFlow::Continue
        });
        let result = choose_gtk(&parent, "Seleziona il file di input", false, None);
        accept.remove();
        timeout.remove();
        parent.close();
        assert!(selected.get());
        assert_eq!(result.unwrap(), Some(path.clone()));
        assert_eq!(std::fs::read(path).unwrap(), b"001A  \n");
        let parent = gtk::Window::new(gtk::WindowType::Toplevel);
        parent.set_title("Lintra · Prova chiusura picker");
        parent.show();
        let closing = parent.clone();
        let close = gtk::glib::timeout_add_local(Duration::from_millis(250), move || {
            // SAFETY: the test owns this window and uses no children after teardown.
            // A window-manager close request is inhibited by a modal child.
            unsafe { closing.destroy() };
            gtk::glib::ControlFlow::Continue
        });
        let cancelled = choose_gtk(&parent, "Seleziona il file di input", false, None);
        close.remove();
        parent.close();
        assert_eq!(cancelled.unwrap(), None);
    }
}

#[cfg(target_os = "windows")]
pub(crate) fn pick(
    window: &WebviewWindow,
    title: &str,
    folder: bool,
    start: Option<&std::path::Path>,
) -> Result<Option<PathBuf>, ErrorCode> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows::{
        Win32::{
            Foundation::ERROR_CANCELLED,
            System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree},
            UI::Shell::*,
        },
        core::{HRESULT, HSTRING},
    };
    let owner = window.hwnd().map_err(|_| ErrorCode::TechnicalFailure)?;
    // SAFETY: the owning Tauri/WebView GUI thread already has its COM apartment.
    // COM objects stay on this thread; the API-owned UTF-16 buffer is copied
    // to a native OsString and freed with CoTaskMemFree before returning.
    let result: windows::core::Result<Option<PathBuf>> = unsafe {
        (|| {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            let kind = if folder {
                FOS_PICKFOLDERS
            } else {
                FOS_FILEMUSTEXIST
            };
            dialog.SetOptions(
                kind | FOS_FORCEFILESYSTEM
                    | FOS_PATHMUSTEXIST
                    | FOS_NOCHANGEDIR
                    | FOS_DONTADDTORECENT,
            )?;
            dialog.SetTitle(&HSTRING::from(title))?;
            if let Some(start) = start {
                // A start folder that cannot be resolved leaves the default.
                if let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(
                    &HSTRING::from(start.as_os_str()),
                    None::<&windows::Win32::System::Com::IBindCtx>,
                ) {
                    dialog.SetFolder(&item)?;
                }
            }
            if let Err(error) = dialog.Show(Some(owner)) {
                if error.code() == HRESULT::from_win32(ERROR_CANCELLED.0) {
                    return Ok(None);
                }
                return Err(error);
            }
            let name = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let path = PathBuf::from(OsString::from_wide(name.as_wide()));
            CoTaskMemFree(Some(name.0.cast()));
            Ok(Some(path))
        })()
    };
    result.map_err(|_| ErrorCode::TechnicalFailure)
}

#[cfg(target_os = "windows")]
pub(crate) fn save(window: &WebviewWindow, extension: &str) -> Result<Option<PathBuf>, ErrorCode> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows::{
        Win32::{
            Foundation::ERROR_CANCELLED,
            System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree},
            UI::Shell::*,
        },
        core::{HRESULT, HSTRING, w},
    };
    let owner = window.hwnd().map_err(|_| ErrorCode::TechnicalFailure)?;
    let (name, default) = (
        HSTRING::from(format!("report.{extension}")),
        HSTRING::from(extension),
    );
    // SAFETY: as in `choose`: GUI thread with its COM apartment, objects kept
    // on this thread, API-owned UTF-16 buffer copied and then freed.
    let result: windows::core::Result<Option<PathBuf>> = unsafe {
        (|| {
            let dialog: IFileSaveDialog =
                CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)?;
            // No FOS_OVERWRITEPROMPT: Rust asks for overwrite separately.
            dialog.SetOptions(
                FOS_FORCEFILESYSTEM
                    | FOS_PATHMUSTEXIST
                    | FOS_NOREADONLYRETURN
                    | FOS_NOCHANGEDIR
                    | FOS_DONTADDTORECENT,
            )?;
            dialog.SetTitle(w!("Salva il report (insieme al riepilogo .summary.json)"))?;
            dialog.SetFileName(&name)?;
            dialog.SetDefaultExtension(&default)?;
            if let Err(error) = dialog.Show(Some(owner)) {
                if error.code() == HRESULT::from_win32(ERROR_CANCELLED.0) {
                    return Ok(None);
                }
                return Err(error);
            }
            let name = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let path = PathBuf::from(OsString::from_wide(name.as_wide()));
            CoTaskMemFree(Some(name.0.cast()));
            Ok(Some(with_extension(path, extension)))
        })()
    };
    result.map_err(|_| ErrorCode::TechnicalFailure)
}

#[cfg(target_os = "windows")]
pub(crate) fn confirm(
    window: &WebviewWindow,
    title: &str,
    message: &str,
) -> Result<bool, ErrorCode> {
    use windows::{
        Win32::UI::WindowsAndMessaging::{
            IDOK, MB_DEFBUTTON2, MB_ICONWARNING, MB_OKCANCEL, MessageBoxW,
        },
        core::HSTRING,
    };
    let owner = window.hwnd().map_err(|_| ErrorCode::TechnicalFailure)?;
    let (title, message) = (HSTRING::from(title), HSTRING::from(message));
    // SAFETY: modal message box owned by the GUI thread's window; the HSTRING
    // buffers outlive the call.
    let answer = unsafe {
        MessageBoxW(
            Some(owner),
            &message,
            &title,
            MB_OKCANCEL | MB_ICONWARNING | MB_DEFBUTTON2,
        )
    };
    Ok(answer == IDOK)
}

/// Native dialog of a record lookup (U-CAD-07), as on Linux: a modal dialog
/// built from an in-memory template, one static label and one edit control
/// per key component (limited to the field width), «Cerca» and «Annulla».
/// Windows has no stock text-input dialog; this is the documented
/// `DialogBoxIndirectParamW` pattern.
#[cfg(target_os = "windows")]
pub(crate) fn record_key(
    window: &WebviewWindow,
    title: &str,
    fields: &[(String, usize)],
) -> Result<Option<Vec<String>>, ErrorCode> {
    let owner = window.hwnd().map_err(|_| ErrorCode::TechnicalFailure)?;
    record_key_dialog(owner, title, fields)
}

#[cfg(target_os = "windows")]
fn record_key_dialog(
    owner: windows::Win32::Foundation::HWND,
    title: &str,
    fields: &[(String, usize)],
) -> Result<Option<Vec<String>>, ErrorCode> {
    use windows::Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        UI::WindowsAndMessaging::{
            DialogBoxIndirectParamW, EndDialog, GWLP_USERDATA, GetDlgItemTextW, GetWindowLongPtrW,
            SendDlgItemMessageW, SetWindowLongPtrW,
        },
    };
    // Raw values of the Win32 headers (winuser.h), kept literal so the
    // template is exactly what the comments say.
    const WM_INITDIALOG: u32 = 0x0110;
    const WM_COMMAND: u32 = 0x0111;
    const EM_LIMITTEXT: u32 = 0x00C5;
    const IDOK: usize = 1;
    const IDCANCEL: usize = 2;
    const FIRST_EDIT: usize = 100;
    /// What the dialog procedure reads and fills, owned by this frame.
    struct Session {
        widths: Vec<usize>,
        values: Option<Vec<String>>,
    }
    unsafe extern "system" fn procedure(
        dialog: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> isize {
        // SAFETY: GWLP_USERDATA holds the `Session` of the calling frame,
        // set at WM_INITDIALOG; DialogBoxIndirectParamW returns before that
        // frame ends, and the procedure runs on the same thread.
        unsafe {
            match message {
                WM_INITDIALOG => {
                    SetWindowLongPtrW(dialog, GWLP_USERDATA, lparam.0);
                    let session = &*(lparam.0 as *const Session);
                    for (index, width) in session.widths.iter().enumerate() {
                        SendDlgItemMessageW(
                            dialog,
                            (FIRST_EDIT + index) as i32,
                            EM_LIMITTEXT,
                            WPARAM(*width),
                            LPARAM(0),
                        );
                    }
                    1
                }
                WM_COMMAND => {
                    let session = GetWindowLongPtrW(dialog, GWLP_USERDATA) as *mut Session;
                    let Some(session) = session.as_mut() else {
                        return 0;
                    };
                    match wparam.0 & 0xFFFF {
                        IDOK => {
                            let mut values = Vec::with_capacity(session.widths.len());
                            for (index, width) in session.widths.iter().enumerate() {
                                let mut buffer = vec![0u16; width + 1];
                                let length = GetDlgItemTextW(
                                    dialog,
                                    (FIRST_EDIT + index) as i32,
                                    &mut buffer,
                                ) as usize;
                                values.push(String::from_utf16_lossy(&buffer[..length]));
                            }
                            session.values = Some(values);
                            let _ = EndDialog(dialog, 1);
                            1
                        }
                        IDCANCEL => {
                            let _ = EndDialog(dialog, 0);
                            1
                        }
                        _ => 0,
                    }
                }
                _ => 0,
            }
        }
    }
    let template = record_key_template(title, fields)?;
    let mut session = Session {
        widths: fields.iter().map(|(_, width)| *width).collect(),
        values: None,
    };
    // SAFETY: the template buffer is DWORD-aligned (Vec<u32>) and outlives
    // the modal call; `session` outlives it too and is only touched by the
    // procedure on this GUI thread while the dialog runs.
    let result = unsafe {
        DialogBoxIndirectParamW(
            None,
            template.as_ptr().cast(),
            Some(owner),
            Some(procedure),
            LPARAM(&mut session as *mut Session as isize),
        )
    };
    if result == -1 {
        return Err(ErrorCode::TechnicalFailure);
    }
    Ok(session.values)
}

/// The in-memory DLGTEMPLATE of `record_key`: header, title and font, then
/// per field a static label and an edit control, then the two buttons.
/// Every item starts on a DWORD boundary, as the format requires.
#[cfg(target_os = "windows")]
fn record_key_template(title: &str, fields: &[(String, usize)]) -> Result<Vec<u32>, ErrorCode> {
    const DS_SETFONT: u32 = 0x40;
    const DS_MODALFRAME: u32 = 0x80;
    const DS_CENTER: u32 = 0x0800;
    const WS_POPUP: u32 = 0x8000_0000;
    const WS_CAPTION: u32 = 0x00C0_0000;
    const WS_SYSMENU: u32 = 0x0008_0000;
    const WS_CHILD: u32 = 0x4000_0000;
    const WS_VISIBLE: u32 = 0x1000_0000;
    const WS_TABSTOP: u32 = 0x0001_0000;
    const WS_BORDER: u32 = 0x0080_0000;
    const ES_AUTOHSCROLL: u32 = 0x0080;
    const BS_DEFPUSHBUTTON: u32 = 0x0001;
    // Predefined window classes, by atom.
    const BUTTON: u16 = 0x0080;
    const EDIT: u16 = 0x0081;
    const STATIC: u16 = 0x0082;
    let count = u16::try_from(fields.len() * 2 + 2).map_err(|_| ErrorCode::TechnicalFailure)?;
    let mut words: Vec<u16> = Vec::new();
    let dword = |w: &mut Vec<u16>, v: u32| w.extend([(v & 0xFFFF) as u16, (v >> 16) as u16]);
    let text = |w: &mut Vec<u16>, s: &str| {
        w.extend(s.encode_utf16());
        w.push(0);
    };
    let align = |w: &mut Vec<u16>| {
        if w.len() % 2 == 1 {
            w.push(0);
        }
    };
    let rows = i16::try_from(fields.len()).map_err(|_| ErrorCode::TechnicalFailure)?;
    let height = 14 * rows + 34;
    dword(
        &mut words,
        WS_POPUP | WS_CAPTION | WS_SYSMENU | DS_MODALFRAME | DS_SETFONT | DS_CENTER,
    );
    dword(&mut words, 0);
    words.push(count);
    words.extend([0, 0, 300, height as u16]);
    words.extend([0, 0]); // no menu, default dialog class
    text(&mut words, title);
    words.push(9); // point size of the font
    text(&mut words, "Segoe UI");
    let item = |w: &mut Vec<u16>, style: u32, rect: [i16; 4], id: u16, class: u16, label: &str| {
        align(w);
        dword(w, WS_CHILD | WS_VISIBLE | style);
        dword(w, 0);
        w.extend(rect.map(|v| v as u16));
        w.push(id);
        w.extend([0xFFFF, class]);
        text(w, label);
        w.push(0); // no creation data
    };
    for (index, (label, _)) in fields.iter().enumerate() {
        let y = 8 + 14 * index as i16;
        let id = u16::try_from(100 + index).map_err(|_| ErrorCode::TechnicalFailure)?;
        item(&mut words, 0, [8, y + 2, 150, 10], 0xFFFF, STATIC, label);
        item(
            &mut words,
            WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL,
            [162, y, 130, 12],
            id,
            EDIT,
            "",
        );
    }
    let y = height - 20;
    item(
        &mut words,
        WS_TABSTOP | BS_DEFPUSHBUTTON,
        [176, y, 56, 14],
        1,
        BUTTON,
        "Cerca",
    );
    item(
        &mut words,
        WS_TABSTOP,
        [236, y, 56, 14],
        2,
        BUTTON,
        "Annulla",
    );
    align(&mut words);
    Ok(words
        .chunks(2)
        .map(|pair| u32::from(pair[0]) | (u32::from(pair[1]) << 16))
        .collect())
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub(crate) fn choose(_: &WebviewWindow) -> Result<Option<PathBuf>, ErrorCode> {
    Err(ErrorCode::TechnicalFailure)
}
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub(crate) fn pick(
    _: &WebviewWindow,
    _: &str,
    _: bool,
    _: Option<&std::path::Path>,
) -> Result<Option<PathBuf>, ErrorCode> {
    Err(ErrorCode::TechnicalFailure)
}
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub(crate) fn save(_: &WebviewWindow, _: &str) -> Result<Option<PathBuf>, ErrorCode> {
    Err(ErrorCode::TechnicalFailure)
}
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub(crate) fn confirm(_: &WebviewWindow, _: &str, _: &str) -> Result<bool, ErrorCode> {
    Err(ErrorCode::TechnicalFailure)
}
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub(crate) fn record_key(
    _: &WebviewWindow,
    _: &str,
    _: &[(String, usize)],
) -> Result<Option<Vec<String>>, ErrorCode> {
    Err(ErrorCode::TechnicalFailure)
}
