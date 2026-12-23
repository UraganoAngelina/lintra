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
//!   differ are information, not a refusal (author, 16/12).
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
fn archive_id(key: &SchemaKey) -> String {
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
            let periods: Vec<&str> = line
                .revisions
                .iter()
                .map(|source| source.period().unwrap_or("-"))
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

/// Removes a staging folder the restore created; nothing else is touched.
fn discard(staging: &Path) {
    for name in ["lintra.db", "lintra.db-journal"] {
        let _ = fs::remove_file(staging.join(name));
    }
    let _ = fs::remove_dir(staging);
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
    /// when they could not be written: the choice holds for this session.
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
        fs::write(&staging, bytes).is_ok() && fs::rename(&staging, storico.join(SETTINGS)).is_ok()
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

    /// Opens `root` with the loaded key, as `history_archive_choose` does.
    fn open_with_key(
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
        let (path, default) = self.active_path(&archive_id(key))?;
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

    /// State of the archive dialogs plus the active archive of the flow.
    fn flow_state(&mut self, rejection: Option<&str>) -> Value {
        json!({"schemaVersion":1,"state":self.snapshot(rejection),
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
        if !historical {
            return Ok(self.flow_state(Some("not_historical")));
        }
        if self.key.is_none() {
            return Ok(self.flow_state(Some("key_missing")));
        }
        let id = &archive_id(key);
        Ok(match request {
            FlowArchive::Resolve => match self.resolve_active(key) {
                Ok(()) => self.flow_state(None),
                Err(reason) => self.flow_state(Some(reason)),
            },
            FlowArchive::Create => {
                let reason = self.create_default(key).err();
                self.flow_state(reason)
            }
            FlowArchive::Select => {
                let Some(storico) = self.storico.clone() else {
                    return Ok(self.flow_state(Some("account_unavailable")));
                };
                let Some(root) = pickers.archive_folder_in(&storico)? else {
                    return Ok(self.flow_state(None));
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
                        self.flow_state((!saved).then_some("settings_unsaved"))
                    }
                    Err(reason) => self.flow_state(Some(reason)),
                }
            }
            FlowArchive::Import => return self.import(key, pickers),
        })
    }

    fn active_default(&self, id: &str) -> Option<PathBuf> {
        Some(self.storico.as_ref()?.join(flow_folder(id)?))
    }

    /// «Crea l'archivio del flusso»: the default folder, created by the
    /// core with the loaded key; never over an existing archive.
    fn create_default(&mut self, schema: &SchemaKey) -> Result<(), &'static str> {
        let id = archive_id(schema);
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
        // The new default archive is the flow's active one again.
        self.chosen.insert(id.clone(), None);
        self.save_settings(|s| {
            s.archives.remove(&id);
        });
        Ok(())
    }

    /// D-10, «Importa archivio storico».
    fn import(&mut self, schema: &SchemaKey, pickers: &dyn Pickers) -> Result<Value, ErrorCode> {
        let id = archive_id(schema);
        let flow = &schema.flow_id.0;
        let Some(storico) = self.storico.clone() else {
            return Ok(self.flow_state(Some("account_unavailable")));
        };
        let Some(target) = self.active_default(&id) else {
            return Ok(self.flow_state(Some("archive_unavailable")));
        };
        let Some(backup) = pickers.archive_folder_in(&storico)? else {
            return Ok(json!({"schemaVersion":1,"state":self.snapshot(None),
                "active":self.active.as_ref().map(Active::dto),"imported":null}));
        };
        let key = self.key.as_ref().ok_or(ErrorCode::InvalidState)?;
        let now = std::time::SystemTime::now();
        let staging = storico.join(format!(".{}", dated_name(&target, "-import", now)));
        let refused = |this: &mut Self, reason: &str| {
            json!({"schemaVersion":1,"state":this.snapshot(Some(reason)),
                "active":this.active.as_ref().map(Active::dto),"imported":null})
        };
        let restored = (|| {
            let canonical = fs::canonicalize(&backup).map_err(|_| "archive_unavailable")?;
            if key.path.starts_with(&canonical) {
                return Err("key_inside_archive");
            }
            // shortcut: synchronous on the IPC thread like `history_archive_restore`;
            // a very large archive freezes the window until its history is
            // verified twice (restore, then the lines). Move to a backend job
            // if archives grow.
            let (repository, _) = SQLitePersistenceAdapter::restore(
                &canonical,
                &staging,
                Some(&key.key_id),
                &key.provider,
            )
            .map_err(|error| match error {
                PersistenceError::BackupUnverified => "restore_unverified",
                PersistenceError::StorageAlreadyExists => "restore_exists",
                other => storage_reason(&other).unwrap_or("archive_unavailable"),
            })?;
            let lines = repository
                .verify_history_lines()
                .map_err(|e| storage_reason(&e).unwrap_or("archive_unavailable"))?
                .1;
            Ok(lines)
        })();
        let lines = match restored {
            Ok(lines) => lines,
            Err(reason) => return Ok(refused(self, reason)),
        };
        // Every revision must belong to this flow and layout.
        if lines
            .iter()
            .flat_map(|line| &line.revisions)
            .any(|source| archive_id(source.schema_key()) != id)
        {
            discard(&staging);
            return Ok(refused(self, "archive_other_flow"));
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
            lines
                .iter()
                .map(|l| {
                    format!(
                        "- {}: {} revisioni, {} record, periodi {}",
                        l["organization"].as_str().unwrap_or_default(),
                        l["revisions"].as_str().unwrap_or_default(),
                        l["records"].as_str().unwrap_or_default(),
                        l["periods"]
                            .as_array()
                            .map(|p| p
                                .iter()
                                .filter_map(Value::as_str)
                                .collect::<Vec<_>>()
                                .join(", "))
                            .unwrap_or_default()
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        let replaced_name = dated_name(&target, "-sostituito", now);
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
                        old.into_iter().collect::<Vec<_>>().join("; "),
                        new.into_iter().collect::<Vec<_>>().join("; ")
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
        if !pickers.confirm_import(
            &format!("Importare l'archivio storico di {flow}?"),
            &message,
        )? {
            discard(&staging);
            return Ok(
                json!({"schemaVersion":1,"state":self.snapshot(Some("import_declined")),
                "active":self.active.as_ref().map(Active::dto),"imported":null}),
            );
        }
        // Nothing may hold the archives while they are renamed.
        self.archive = None;
        self.active = None;
        self.origins = Default::default();
        let replaced = storico.join(&replaced_name);
        let moved_old = target.is_dir();
        if moved_old && fs::rename(&target, &replaced).is_err() {
            discard(&staging);
            return Ok(refused(self, "archive_busy"));
        }
        if fs::rename(&staging, &target).is_err() {
            // Put the previous archive back: the flow never stays without one.
            if moved_old {
                let _ = fs::rename(&replaced, &target);
            }
            discard(&staging);
            return Ok(refused(self, "archive_busy"));
        }
        self.chosen.insert(id.clone(), None);
        self.save_settings(|s| {
            s.archives.remove(&id);
        });
        let reason = self.resolve_active(schema).err();
        Ok(json!({"schemaVersion":1,"state":self.snapshot(reason),
            "active":self.active.as_ref().map(Active::dto),
            "imported":{"schemaVersion":1,"lines":incoming,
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
