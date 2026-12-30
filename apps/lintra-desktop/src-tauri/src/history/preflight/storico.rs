//! The account's historical archive of each flow (M-FLUSSI-02; decisions of
//! the author D-09, D-10 and of 16 December 2026; choice S-02).
//!
//! - Every historical flow has a default archive in the account's `storico`
//!   folder, `storico-<flusso>`. Analisi and Storico resolve it with the same
//!   function (`resolve_active`); «Seleziona archivio storico» may name
//!   another verified archive for the flow, remembered for the account.
//! - ADI November 2026 is a CAD version with its own default archive,
//!   `storico-cad-2026-11` (author, 23/12): an archive holds one layout only.
//!   SIOC November 2026 likewise has `storico-sioc-2026-11` (author, 23/12).
//! - A missing, invalid or inaccessible archive is an explicit rejection,
//!   never an empty history or a bootstrap: the archive is created only by
//!   «Crea l'archivio del flusso» or replaced by «Importa archivio storico».
//! - The Key ID and the location of the key file chosen once are remembered
//!   (`impostazioni.json`, owner-only folder) and the key is loaded again at
//!   start with the same checks as a choice (`FilePersistenceKeyProvider::load`);
//!   the key bytes are never stored, and no path crosses the IPC.
//! - An import restores the chosen backup into a staging folder with the
//!   isolated restore of U-OPS-08 (integrity, format, protection, whole
//!   history), refuses any revision of another flow or layout, shows the operator the
//!   organizations, periods and record counts it holds and how they differ
//!   from the current archive, and replaces the default archive only after a
//!   native confirmation. The replaced archive is kept, renamed
//!   `storico-<flusso>-sostituito-<data>`, never deleted; organizations that
//!   differ are information, not a refusal (author, 16/12). A replacement
//!   stopped between its two renames leaves both folders with the same date:
//!   `recover_import` puts the previous archive back (T-UR-120).
//! - The copy being imported, `storico-<flusso>-importato-<data>`, is an
//!   archive any program can write to. It is removed only while it still holds
//!   what the import verified, and never by a recovery (IR-09).
use super::*;
use serde::{Deserialize, Serialize};
use std::path::Path;

const SETTINGS: &str = "impostazioni.json";

/// What the account remembers (S-02): locations, never the key.
#[derive(Serialize, Deserialize, Default, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct Settings {
    #[serde(rename = "schemaVersion")]
    schema_version: u8,
    pub(super) key_id: Option<String>,
    pub(super) key_file: Option<PathBuf>,
    /// Archives chosen with «Seleziona archivio storico», by `archive_id`.
    archives: BTreeMap<String, PathBuf>,
}

/// Which archive a version uses: the flow's, except the November 2026 layouts of
/// CAD and SIOC, whose records the core cannot compare with the earlier ones.
pub(super) fn archive_id(key: &SchemaKey) -> String {
    let flow = &key.flow_id.0;
    match key.version.0.split_once('.') {
        Some((release @ "2026-11", _)) if flow == "CAD" || flow == "SIOC" => {
            format!("{flow}-{release}")
        }
        _ => flow.clone(),
    }
}

/// Default archive folder: `storico-` and the archive ID in lower case; an ID
/// that would not be one plain folder name has none.
pub(super) fn flow_folder(id: &str) -> Option<String> {
    let name = format!("storico-{}", id.to_ascii_lowercase());
    plain_name(&name).then_some(name)
}

/// Which archive of the flow is active, and whether it is the default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Active {
    pub(super) flow: String,
    pub(super) name: String,
    pub(super) default: bool,
}
impl Active {
    fn dto(&self) -> Value {
        json!({"schemaVersion":1,"flow_id":self.flow,"name":self.name,"default":self.default})
    }
}

/// Lines and periods listed of an imported archive, in the confirmation and
/// in the answer: the counts always say how many there are (T-UR-127).
const SHOWN_LINES: usize = 32;
const SHOWN_PERIODS: usize = 32;

/// `text`, cut at a character and closed by «…» past the 128 bytes the
/// renderer accepts for a stored label, which the core does not bound.
pub(in crate::history) fn shown_label(text: &str) -> String {
    if text.len() <= 128 {
        return text.to_owned();
    }
    format!("{}…", &text[..text.floor_char_boundary(125)])
}

/// The first `SHOWN_LINES` texts joined by `separator`, and how many more.
fn some_of(texts: impl ExactSizeIterator<Item = String>, separator: &str) -> String {
    let more = texts.len().saturating_sub(SHOWN_LINES);
    let mut shown = texts.take(SHOWN_LINES).collect::<Vec<_>>().join(separator);
    if more > 0 {
        shown.push_str(&format!("{separator}e altre {more}"));
    }
    shown
}

/// `fs::rename`; tests make chosen calls fail.
fn rename(from: &Path, to: &Path) -> std::io::Result<()> {
    #[cfg(test)]
    if FAILING_RENAMES.with_borrow_mut(|calls| calls.pop_front()) == Some(true) {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    fs::rename(from, to)
}
#[cfg(test)]
thread_local! {
    /// Whether each next rename of an archive folder fails.
    pub(crate) static FAILING_RENAMES: std::cell::RefCell<std::collections::VecDeque<bool>> =
        const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
}

/// The flow's lines in a verified archive, as the operator sees them before
/// an import: one entry per namespace, with no record content.
fn lines_dto(lines: &[lintra::HistoryLine]) -> Vec<Value> {
    lines
        .iter()
        .map(|line| {
            let organization = line
                .namespace
                .parameters()
                .map(|(id, value)| match value {
                    NamespaceValue::String(text) => format!("{id}={text}"),
                    NamespaceValue::Integer(number) => format!("{id}={number}"),
                })
                .collect::<Vec<_>>()
                .join(", ");
            let periods: Vec<String> = line
                .revisions
                .iter()
                .take(SHOWN_PERIODS)
                .map(|source| {
                    source
                        .period_label()
                        .unwrap_or_else(|| shown_label(source.period().unwrap_or("-")))
                })
                .collect();
            json!({"schemaVersion":1,"organization":organization,
                "revisions":line.revisions.len().to_string(),
                "records":line.records.to_string(),"periods":periods})
        })
        .collect()
}

/// Organizations of a summary, for the comparison shown at an import.
fn organizations(lines: &[Value]) -> std::collections::BTreeSet<String> {
    lines
        .iter()
        .filter_map(|line| line["organization"].as_str().map(str::to_owned))
        .collect()
}

const REPLACED: &str = "-sostituito";
const IMPORTED: &str = "-importato";

/// Whether `root` is one of the two folders of an interrupted import, before
/// the previous archive is back: `recover_import` is about to move them.
fn awaits_recovery(root: &Path) -> bool {
    let name = root.file_name().and_then(|n| n.to_str()).unwrap_or("");
    [(IMPORTED, REPLACED), (REPLACED, IMPORTED)]
        .iter()
        .any(|(own, other)| {
            name.split_once(own).is_some_and(|(archive, date)| {
                root.with_file_name(format!("{archive}{other}{date}"))
                    .is_dir()
                    && root.with_file_name(archive).symlink_metadata().is_err()
            })
        })
}

/// Submission ID of a Full run started from Analisi (M-FLUSSI-02): the flow,
/// the UTC date and time and 32 random bits, unique per run, so a run never
/// collides with an approved submission of another source.
pub(crate) fn analysis_submission(
    flow: &str,
    now: std::time::SystemTime,
) -> Result<String, ErrorCode> {
    let mut nonce = [0u8; 4];
    getrandom::fill(&mut nonce).map_err(|_| ErrorCode::TechnicalFailure)?;
    let base = format!("analisi-{}", flow.to_ascii_lowercase());
    let dated = dated_name(Path::new(&base), "", now);
    Ok(format!(
        "{dated}-{}",
        nonce.iter().map(|b| format!("{b:02x}")).collect::<String>()
    ))
}

impl Preflight {
    /// The account's `storico` folder, if provisioned.
    pub(crate) fn storico(&self) -> Option<&Path> {
        self.storico.as_deref()
    }

    /// The account's `storico` folder; the remembered key is loaded again
    /// with the checks of a choice (S-02). A failure is shown once, at the
    /// next state, and the operator chooses the key again.
    pub(crate) fn set_storico(&mut self, storico: PathBuf) {
        self.storico = Some(storico);
        let settings = self.settings();
        if let (Some(key_id), Some(path)) = (settings.key_id, settings.key_file) {
            let file = ProtectedInput::capture(&path);
            let loaded = fs::canonicalize(&path)
                .map_err(|_| FileKeyError::Unavailable)
                .and_then(|canonical| {
                    Ok((canonical, FilePersistenceKeyProvider::load(&key_id, &path)?))
                });
            match loaded {
                Ok((path, provider)) => {
                    self.secrets.push(file);
                    self.key = Some(Key {
                        key_id,
                        path,
                        provider,
                    });
                }
                Err(_) => self.notice = Some("key_reload_failed"),
            }
        }
    }

    /// Settings as stored; none, unreadable or malformed means nothing is
    /// remembered (a malformed file is never repaired, only replaced by the
    /// next successful choice).
    pub(super) fn settings(&self) -> Settings {
        self.storico
            .as_ref()
            .and_then(|storico| fs::read(storico.join(SETTINGS)).ok())
            .and_then(|bytes| serde_json::from_slice::<Settings>(&bytes).ok())
            .filter(|settings| settings.schema_version == 1)
            .unwrap_or_default()
    }

    /// Writes the settings atomically (temporary file, then rename). `false`
    /// when they could not be written: the choice holds for this session. A
    /// key kept under one of the two names is never written over (T-UR-085).
    pub(super) fn save_settings(&self, edit: impl FnOnce(&mut Settings)) -> bool {
        let Some(storico) = &self.storico else {
            return false;
        };
        let mut settings = self.settings();
        settings.schema_version = 1;
        edit(&mut settings);
        let Ok(bytes) = serde_json::to_vec(&settings) else {
            return false;
        };
        let staging = storico.join(format!("{SETTINGS}.tmp"));
        let target = storico.join(SETTINGS);
        if (self.secrets.iter()).any(|key| key.names(&staging) || key.names(&target)) {
            return false;
        }
        fs::write(&staging, bytes).is_ok() && fs::rename(&staging, target).is_ok()
    }

    /// Path of the flow's active archive: the one chosen for it, otherwise
    /// its default folder.
    fn active_path(&self, id: &str) -> Result<(PathBuf, bool), &'static str> {
        let storico = self.storico.as_ref().ok_or("account_unavailable")?;
        let folder = flow_folder(id).ok_or("archive_unavailable")?;
        let default = storico.join(folder);
        let remembered = match self.chosen.get(id) {
            Some(session) => session.clone(),
            None => self.settings().archives.remove(id),
        };
        Ok(match remembered {
            Some(chosen) if chosen != default => (chosen, false),
            _ => (default, true),
        })
    }

    /// Opens `root` with the loaded key. As the CLI, the key file must not
    /// live inside the archive. A folder of an interrupted import is not
    /// offered as an archive until the previous one is back (IR-09).
    pub(super) fn open_with_key(
        &self,
        root: &Path,
    ) -> Result<(SQLitePersistenceAdapter, u32, PathBuf), &'static str> {
        let key = self.key.as_ref().ok_or("key_missing")?;
        if !root.is_dir() {
            return Err("archive_missing");
        }
        let canonical = fs::canonicalize(root).map_err(|_| "archive_unavailable")?;
        if key.path.starts_with(&canonical) {
            return Err("key_inside_archive");
        }
        if awaits_recovery(&canonical) {
            return Err("archive_busy");
        }
        let repository = SQLitePersistenceAdapter::open(root, Some(&key.key_id), &key.provider)
            .map_err(|e| storage_reason(&e).unwrap_or("archive_unavailable"))?;
        let format = repository
            .settings()
            .map_err(|e| storage_reason(&e).unwrap_or("archive_unavailable"))?
            .format_version;
        Ok((repository, format, canonical))
    }

    /// D-09: the flow's active archive, opened and held, the same in Analisi
    /// and Storico. Kept as it is when it is already the one held.
    pub(crate) fn resolve_active(&mut self, key: &SchemaKey) -> Result<(), &'static str> {
        let id = archive_id(key);
        self.recovered(key)?;
        let (path, default) = self.active_path(&id)?;
        let folder = |path: &Path| {
            path.file_name()
                .and_then(|n| n.to_str())
                .filter(|n| plain_name(n))
                .unwrap_or("archivio scelto")
                .to_owned()
        };
        let active = Active {
            flow: key.flow_id.0.clone(),
            name: folder(&path),
            default,
        };
        if self.active.as_ref() == Some(&active)
            && self
                .archive
                .as_ref()
                .is_some_and(|a| fs::canonicalize(&path).is_ok_and(|canonical| canonical == a.root))
        {
            return Ok(());
        }
        self.archive = None;
        self.active = None;
        self.origins = Default::default();
        let (repository, format, root) = self.open_with_key(&path)?;
        self.adopt(repository, format, root)
            .map_err(|_| "archive_unavailable")?;
        self.active = Some(active);
        Ok(())
    }

    /// `recover_import` for the archive `key` uses, whichever one is remembered
    /// or held: until the interrupted one is back no other archive takes its
    /// place, so on failure nothing stays held (T-UR-120).
    pub(crate) fn recovered(&mut self, key: &SchemaKey) -> Result<(), &'static str> {
        self.recover_import(&archive_id(key)).inspect_err(|_| {
            self.archive = None;
            self.active = None;
            self.origins = Default::default();
        })
    }

    /// Puts the previous archive back when an import stopped between its two
    /// renames, also in an earlier session: no default archive, and the
    /// staging and replaced folders of the same import both there. Without
    /// it the flow would look as one that never had an archive (T-UR-120).
    /// The copy stays: another program may have approved a revision in it since
    /// the import verified it, and nothing here can tell (IR-09).
    pub(super) fn recover_import(&mut self, id: &str) -> Result<(), &'static str> {
        let (Some(storico), Some(target)) = (&self.storico, self.active_default(id)) else {
            return Ok(());
        };
        if target.symlink_metadata().is_ok() {
            return Ok(());
        }
        let name = flow_folder(id).ok_or("archive_unavailable")?;
        let import = format!("{name}{IMPORTED}");
        let entries = match fs::read_dir(storico) {
            // No folder yet: nothing was interrupted in it.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            entries => entries.map_err(|_| "archive_unavailable")?,
        };
        let interrupted = entries
            .filter_map(|entry| {
                let staging = entry.ok()?.file_name();
                let date = staging.to_str()?.strip_prefix(&import)?;
                let replaced = storico.join(format!("{name}{REPLACED}{date}"));
                replaced.is_dir().then_some(replaced)
            })
            .max();
        if let Some(replaced) = interrupted {
            rename(&replaced, &target).map_err(|_| "import_interrupted")?;
            self.import_undone.insert(id.to_owned());
        }
        Ok(())
    }

    /// State of the archive dialogs plus the active archive of the flow. An
    /// interrupted import of the archive `id` that was undone is said once,
    /// and only here: another flow or layout has nothing to repeat.
    fn flow_state(&mut self, id: &str, rejection: Option<&str>) -> Value {
        let rejection =
            rejection.or_else(|| self.import_undone.remove(id).then_some("import_undone"));
        json!({"schemaVersion":2,"state":self.snapshot(rejection),
            "active":self.active.as_ref().map(Active::dto)})
    }

    /// `history_archive_default`, `_create_default`, `_select`, `_import`.
    pub(super) fn dispatch_flow(
        &mut self,
        request: FlowArchive,
        key: &SchemaKey,
        historical: bool,
        pickers: &dyn Pickers,
    ) -> Result<Value, ErrorCode> {
        let id = &archive_id(key);
        if !historical {
            return Ok(self.flow_state(id, Some("not_historical")));
        }
        if self.key.is_none() {
            return Ok(self.flow_state(id, Some("key_missing")));
        }
        Ok(match request {
            FlowArchive::Resolve => match self.resolve_active(key) {
                Ok(()) => self.flow_state(id, None),
                Err(reason) => self.flow_state(id, Some(reason)),
            },
            FlowArchive::Create => {
                let reason = match self.create_default(key) {
                    Ok(remembered) => (!remembered).then_some("settings_unsaved"),
                    Err(reason) => Some(reason),
                };
                self.flow_state(id, reason)
            }
            FlowArchive::Select => {
                let Some(storico) = self.storico.clone() else {
                    return Ok(self.flow_state(id, Some("account_unavailable")));
                };
                if let Err(reason) = self.recovered(key) {
                    return Ok(self.flow_state(id, Some(reason)));
                }
                let Some(root) = pickers.archive_folder_in(&storico)? else {
                    return Ok(self.flow_state(id, None));
                };
                self.archive = None;
                self.active = None;
                self.origins = Default::default();
                match self.open_with_key(&root) {
                    Ok((repository, format, canonical)) => {
                        self.adopt(repository, format, canonical.clone())?;
                        let default = self
                            .active_default(id)
                            .is_some_and(|d| fs::canonicalize(d).is_ok_and(|d| d == canonical));
                        let name = canonical
                            .file_name()
                            .and_then(|n| n.to_str())
                            .filter(|n| plain_name(n))
                            .unwrap_or("archivio scelto")
                            .to_owned();
                        self.active = Some(Active {
                            flow: key.flow_id.0.clone(),
                            name,
                            default,
                        });
                        self.chosen
                            .insert(id.clone(), (!default).then(|| canonical.clone()));
                        let saved = self.save_settings(|s| {
                            if default {
                                s.archives.remove(id);
                            } else {
                                s.archives.insert(id.clone(), canonical);
                            }
                        });
                        self.flow_state(id, (!saved).then_some("settings_unsaved"))
                    }
                    Err(reason) => self.flow_state(id, Some(reason)),
                }
            }
            FlowArchive::Import => return self.import(key, pickers),
        })
    }

    fn active_default(&self, id: &str) -> Option<PathBuf> {
        Some(self.storico.as_ref()?.join(flow_folder(id)?))
    }

    /// «Crea l'archivio del flusso»: the default folder, created by the
    /// core with the loaded key; never over an existing archive. `false`
    /// when the account still remembers another one (`use_default`).
    fn create_default(&mut self, schema: &SchemaKey) -> Result<bool, &'static str> {
        let id = archive_id(schema);
        self.recover_import(&id)?;
        let key = self.key.as_ref().ok_or("key_missing")?;
        let root = self.active_default(&id).ok_or("account_unavailable")?;
        self.archive = None;
        self.active = None;
        self.origins = Default::default();
        let repository = SQLitePersistenceAdapter::create(&root, Some(&key.key_id), &key.provider)
            .map_err(|e| storage_reason(&e).unwrap_or("archive_unavailable"))?;
        let format = repository
            .settings()
            .map_err(|e| storage_reason(&e).unwrap_or("archive_unavailable"))?
            .format_version;
        let canonical = fs::canonicalize(&root).map_err(|_| "archive_unavailable")?;
        self.adopt(repository, format, canonical)
            .map_err(|_| "archive_unavailable")?;
        self.active = Some(Active {
            flow: schema.flow_id.0.clone(),
            name: root
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_owned(),
            default: true,
        });
        Ok(self.use_default(&id))
    }

    /// The default archive is the flow's one again, now and at the next
    /// start. `false` when the archive remembered before could not be
    /// forgotten: it would come back at the next start, and the operator is
    /// told now (T-UR-122).
    fn use_default(&mut self, id: &str) -> bool {
        self.chosen.insert(id.to_owned(), None);
        !self.settings().archives.contains_key(id)
            || self.save_settings(|s| {
                s.archives.remove(id);
            })
    }

    /// Whether the import's own copy still holds the history it verified.
    /// Revisions are only ever added, so the counts tell; a journal is a
    /// write in progress.
    fn untouched(&self, staging: &Path, verified: &lintra::HistoryInventory) -> bool {
        !staging.join("lintra.db-journal").exists()
            && self
                .open_with_key(staging)
                .is_ok_and(|(copy, _, _)| copy.verify_history().as_ref() == Ok(verified))
    }

    /// Removes the import's own copy and returns `reason`; a copy changed or
    /// held by another program stays, and is said (IR-09).
    fn discard(
        &self,
        staging: &Path,
        verified: &lintra::HistoryInventory,
        reason: &'static str,
    ) -> &'static str {
        if self.untouched(staging, verified)
            && fs::remove_file(staging.join("lintra.db")).is_ok()
            && fs::remove_dir(staging).is_ok()
        {
            reason
        } else {
            "import_left"
        }
    }

    /// D-10, «Importa archivio storico».
    fn import(&mut self, schema: &SchemaKey, pickers: &dyn Pickers) -> Result<Value, ErrorCode> {
        let id = archive_id(schema);
        let flow = &schema.flow_id.0;
        let refused = |this: &mut Self, reason: &str| {
            json!({"schemaVersion":2,"state":this.snapshot(Some(reason)),
                "active":this.active.as_ref().map(Active::dto),"imported":null})
        };
        let Some(storico) = self.storico.clone() else {
            return Ok(self.flow_state(&id, Some("account_unavailable")));
        };
        let Some(target) = self.active_default(&id) else {
            return Ok(self.flow_state(&id, Some("archive_unavailable")));
        };
        let Some(backup) = pickers.archive_folder_in(&storico)? else {
            return Ok(self.flow_state(&id, None));
        };
        if let Err(reason) = self.recover_import(&id) {
            return Ok(refused(self, reason));
        }
        let key = self.key.as_ref().ok_or(ErrorCode::InvalidState)?;
        let now = std::time::SystemTime::now();
        let staging = storico.join(dated_name(&target, IMPORTED, now));
        let restored = (|| {
            let canonical = fs::canonicalize(&backup).map_err(|_| "archive_unavailable")?;
            if key.path.starts_with(&canonical) {
                return Err("key_inside_archive");
            }
            // shortcut: synchronous on the IPC thread like `history_archive_restore`;
            // a very large archive freezes the window until its history is
            // verified three times (restore, the lines, `untouched`). Move to a backend job
            // if archives grow.
            // The core refuses links on the path as chosen, so it must see it.
            let (repository, _) = SQLitePersistenceAdapter::restore(
                &backup,
                &staging,
                Some(&key.key_id),
                &key.provider,
            )
            .map_err(|error| match error {
                PersistenceError::BackupUnverified => "restore_unverified",
                PersistenceError::CopyNotRemoved { .. } => "restore_left",
                PersistenceError::StorageAlreadyExists => "restore_exists",
                other => storage_reason(&other).unwrap_or("archive_unavailable"),
            })?;
            repository
                .verify_history_lines()
                .map_err(|e| storage_reason(&e).unwrap_or("archive_unavailable"))
        })();
        let (verified, lines) = match restored {
            Ok(restored) => restored,
            Err(reason) => return Ok(refused(self, reason)),
        };
        // Every revision must belong to this flow and layout.
        if lines
            .iter()
            .flat_map(|line| &line.revisions)
            .any(|source| archive_id(source.schema_key()) != id)
        {
            let reason = self.discard(&staging, &verified, "archive_other_flow");
            return Ok(refused(self, reason));
        }
        let incoming = lines_dto(&lines);
        // The current default archive, read only to show what differs.
        let current = target.is_dir().then(|| {
            self.open_with_key(&target)
                .ok()
                .and_then(|(repository, _, _)| repository.verify_history_lines().ok())
                .map(|(_, lines)| lines_dto(&lines))
        });
        let summary = |lines: &[Value]| {
            some_of(
                lines.iter().map(|l| {
                    let periods = l["periods"].as_array().map_or(0, Vec::len);
                    let more = l["revisions"].as_str() != Some(&periods.to_string());
                    format!(
                        "- {}: {} revisioni, {} record, periodi {}{}",
                        shown_label(l["organization"].as_str().unwrap_or_default()),
                        l["revisions"].as_str().unwrap_or_default(),
                        l["records"].as_str().unwrap_or_default(),
                        l["periods"]
                            .as_array()
                            .map(|p| p
                                .iter()
                                .filter_map(Value::as_str)
                                .collect::<Vec<_>>()
                                .join(", "))
                            .unwrap_or_default(),
                        if more { ", …" } else { "" }
                    )
                }),
                "\n",
            )
        };
        let replaced_name = dated_name(&target, REPLACED, now);
        let mut message = format!(
            "L'archivio da importare per il flusso {flow} contiene:\n{}",
            if incoming.is_empty() {
                "- nessuna revisione".to_owned()
            } else {
                summary(&incoming)
            }
        );
        let differs = match &current {
            None => None,
            Some(None) => {
                message.push_str(
                    "\n\nL'archivio attuale del flusso non si può leggere con la chiave caricata.",
                );
                Some(true)
            }
            Some(Some(existing)) => {
                let (old, new) = (organizations(existing), organizations(&incoming));
                let differs = old != new;
                if differs {
                    message.push_str(&format!(
                        "\n\nATTENZIONE: le organizzazioni sono diverse da quelle dell'archivio attuale.\nAttuale: {}\nDa importare: {}",
                        some_of(old.iter().map(|o| shown_label(o)), "; "),
                        some_of(new.iter().map(|o| shown_label(o)), "; ")
                    ));
                }
                Some(differs)
            }
        };
        if current.is_some() {
            message.push_str(&format!(
                "\n\nL'archivio attuale non viene cancellato: resta nella cartella dati con il nome {replaced_name}."
            ));
        }
        // Said here, since a successful import has nothing to repeat (IR-07).
        if self.import_undone.contains(&id) {
            message.push_str(
                "\n\nUn import precedente si era interrotto: la sua copia resta nella cartella dati, con «importato» nel nome.",
            );
        }
        if !pickers.confirm_import(
            &format!("Importare l'archivio storico di {flow}?"),
            &message,
        )? {
            let reason = self.discard(&staging, &verified, "import_declined");
            return Ok(refused(self, reason));
        }
        // What is installed is what was shown.
        if !self.untouched(&staging, &verified) {
            return Ok(refused(self, "import_left"));
        }
        // Nothing may hold the archives while they are renamed.
        self.archive = None;
        self.active = None;
        self.origins = Default::default();
        let replaced = storico.join(&replaced_name);
        let moved_old = target.is_dir();
        let installed = !(moved_old && rename(&target, &replaced).is_err())
            && (rename(&staging, &target).is_ok() || {
                // Put the previous archive back. If that fails too, both
                // folders stay: `recover_import` finds them and tries again.
                if moved_old && rename(&replaced, &target).is_err() {
                    return Ok(refused(self, "import_interrupted"));
                }
                false
            });
        if !installed {
            let reason = self.discard(&staging, &verified, "archive_busy");
            // The archive used before the attempt is the flow's one still.
            let _ = self.resolve_active(schema);
            return Ok(refused(self, reason));
        }
        // The archive put back before is now the replaced one, named below.
        self.import_undone.remove(&id);
        let remembered = self.use_default(&id);
        let reason = self
            .resolve_active(schema)
            .err()
            .or((!remembered).then_some("settings_unsaved"));
        let line_count = incoming.len().to_string();
        let shown: Vec<Value> = incoming
            .into_iter()
            .take(SHOWN_LINES)
            .map(|mut line| {
                line["organization"] =
                    shown_label(line["organization"].as_str().unwrap_or_default()).into();
                line
            })
            .collect();
        Ok(json!({"schemaVersion":2,"state":self.snapshot(reason),
            "active":self.active.as_ref().map(Active::dto),
            "imported":{"schemaVersion":2,"lines":shown,"line_count":line_count,
                "organizations_differ":differs.unwrap_or(false),
                "replaced":moved_old.then_some(replaced_name)}}))
    }
}

/// The four flow-archive operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FlowArchive {
    Resolve,
    Create,
    Select,
    Import,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T-UR-126, T-UR-127: what the core does not bound is cut for the
    /// renderer at a character, and the rest is counted.
    #[test]
    fn long_labels_and_lists_are_cut_and_counted() {
        for kept in ["T1".to_owned(), "a".repeat(128), "è".repeat(64)] {
            assert_eq!(shown_label(&kept), kept);
        }
        for long in ["a".repeat(129), "è".repeat(65), "😀".repeat(9000)] {
            let shown = shown_label(&long);
            assert!(shown.len() <= 128 && shown.ends_with('…'), "{shown}");
            assert!(long.starts_with(shown.trim_end_matches('…')));
        }
        let texts = |n: usize| (0..n).map(|i| i.to_string()).collect::<Vec<_>>();
        assert_eq!(some_of(texts(2).into_iter(), "; "), "0; 1");
        assert!(some_of(texts(SHOWN_LINES).into_iter(), "; ").ends_with("; 31"));
        assert!(some_of(texts(5000).into_iter(), "; ").ends_with("; 31; e altre 4968"));
    }
}
