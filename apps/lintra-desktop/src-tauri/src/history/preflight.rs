//! Preflight of archive, key and namespace for the historical CAD run
//! (U-CAD-03, G-CADUI1; contract `docs/migration/ipc-v1/HISTORY.md`).
//!
//! Key file and archive folder are chosen in native dialogs opened by Rust;
//! the renderer sends only the non-secret Key ID (D06), opaque references and
//! the submission ID, and never receives a path. The checks are the core's:
//! - `FilePersistenceKeyProvider::load` (32-byte file, safe source);
//! - `SQLitePersistenceAdapter::open`, which verifies header, integrity and
//!   the archive's HMAC protection audit against the key (no create, no
//!   migration, no repair);
//! - `HistoricalValidationService::preflight_snapshot`, the same binding of
//!   namespace and period the run performs, on the catalog schema resolved
//!   as a historical snapshot (the ordinary compiler subset of a Full plan
//!   refuses persistence capabilities, so a CAD schema never reaches a plan).
//!
//! Invariants:
//! - an archive is held only together with the key that verified it: a new
//!   key choice drops it, and a rejected choice leaves no archive;
//! - the key file is never an ordinary input (Codex U-CAD-03 R1-01): a file
//!   that is an input of the plan, of the current run or of the last report
//!   is refused as key (`key_is_input`), and a file once loaded as key is
//!   refused as input by the plan and by the run start for the whole
//!   instance (`Configuration::choose_input`, `Configuration::job`), even
//!   after a later key choice, rejected or not (Codex U-CAD-03 R2-01).
//!   Aliases are matched by `ProtectedInput::names`, the export's identity
//!   rule;
//! - a file once loaded as key is never an export destination, report or
//!   summary sidecar, even when the export was prepared before the key was
//!   loaded (`Exports::dispatch`, Codex U-CAD-03 R3-01); while an export
//!   worker may still write, no key is chosen at all (`IPC_BUSY`, R4-01);
//! - a rejection names the core error it comes from; nothing is inferred;
//! - an archive is created only as `<per-account root>/archives/<name>`
//!   (U-OPS-03), with the key loaded now, by the core's `create` (private
//!   folder, never over an existing archive); the name is a plain folder
//!   name, never a path. Elsewhere `lintra history init` creates archives.
use super::hex32;
use crate::configuration::{fields, handle, parameter_value};
use crate::ipc::{self, ErrorCode};
use lintra::{
    FileKeyError, FilePersistenceKeyProvider, HistoricalNamespaceRead, HistoricalValidationError,
    HistoricalValidationService, InMemorySchemaRepository, JoinParameterValue, NamespaceValue,
    ParameterDefinition, PersistenceError, ProtectedInput, ProtectionError, RawFlowSchema,
    RawResolvedEncoding, ResolvedHistoricalSchema, SQLitePersistenceAdapter, SchemaCompiler,
    SchemaKey, SchemaRegistry, SnapshotRevision, ValidationService,
};
use serde_json::{Map, Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
    sync::Arc,
};

mod storico;
#[cfg(test)]
pub(crate) use storico::FAILING_RENAMES;
pub(in crate::history) use storico::shown_label;
pub(crate) use storico::{FlowArchive, analysis_submission};

/// Longest Key ID, submission ID or parameter ID accepted on the wire; the
/// core applies its own rules (no surrounding space, no control character).
const MAX_TEXT: usize = 128;
/// Most namespace values in one check; profiles declare a handful.
const MAX_VALUES: usize = 32;
/// Longest archive folder name.
const MAX_ARCHIVE_NAME: usize = 64;

/// A new archive's folder name: 1..64 ASCII letters, digits, `-` or `_`,
/// starting with a letter or digit, and not a Windows device name (`CON`,
/// `NUL`, `COM1`...), so it is one plain component on both OSes and never a
/// path. Anything else is a malformed request.
fn archive_name(payload: &Map<String, Value>) -> Result<String, ErrorCode> {
    let name = payload
        .get("name")
        .and_then(Value::as_str)
        .ok_or(ErrorCode::InvalidMessage)?;
    if !plain_name(name) {
        return Err(ErrorCode::InvalidMessage);
    }
    Ok(name.to_owned())
}
/// The rule of `archive_name` on any text.
fn plain_name(name: &str) -> bool {
    let plain = name.len() <= MAX_ARCHIVE_NAME
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    let upper = name.to_ascii_uppercase();
    let device = matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (upper.len() == 4
            && (upper.starts_with("COM") || upper.starts_with("LPT"))
            && upper.ends_with(|c: char| ('1'..='9').contains(&c)));
    plain && !device
}

/// Longest folder name shown to the renderer: a restored archive adds
/// `-ripristino-AAAAMMGG-hhmmss` to a name of up to `MAX_ARCHIVE_NAME`.
const MAX_SHOWN_NAME: usize = 128;

/// The archive folder's name, so Storico can say which archive it reads
/// (M-FLUSSI-07, after Codex R2-01 of M-FLUSSI-05): only ASCII letters,
/// digits, `-` and `_`, starting with a letter or digit, at most
/// `MAX_SHOWN_NAME` bytes. Any other name (spaces, accents, possibly personal
/// data, chosen in the dialog) is `None`: the renderer then names the choice,
/// not the folder.
fn shown_name(root: &std::path::Path) -> Option<&str> {
    root.file_name()?.to_str().filter(|name| {
        name.len() <= MAX_SHOWN_NAME
            && name.starts_with(|c: char| c.is_ascii_alphanumeric())
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    })
}

/// Folder name of a backup (U-OPS-06) or restore (U-OPS-08, `tag`
/// `-ripristino`) made at `now`: the source folder's name when it is a plain
/// one (`archivio` otherwise: a folder chosen in the dialog may carry spaces
/// or personal data), the tag, then the UTC date and time to the second,
/// `<nome><tag>-AAAAMMGG-hhmmss`. Plain on both OSes, never a path.
fn dated_name(archive: &std::path::Path, tag: &str, now: std::time::SystemTime) -> String {
    let base = archive
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| plain_name(n))
        .unwrap_or("archivio");
    let seconds = now
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    // Civil date from days since 1970-01-01 (H. Hinnant's algorithm).
    let days = (seconds / 86_400) as i64 + 719_468;
    let era = days.div_euclid(146_097);
    let doe = days - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    let time = seconds % 86_400;
    format!(
        "{base}{tag}-{year:04}{month:02}{day:02}-{:02}{:02}{:02}",
        time / 3_600,
        time / 60 % 60,
        time % 60
    )
}

pub(super) fn text(payload: &Map<String, Value>, name: &str) -> Result<String, ErrorCode> {
    payload
        .get(name)
        .and_then(Value::as_str)
        .filter(|t| !t.is_empty() && t.len() <= MAX_TEXT && !t.chars().any(char::is_control))
        .map(str::to_owned)
        .ok_or(ErrorCode::InvalidMessage)
}

/// `[{schemaVersion, parameter_id, value}]`, each ID once.
pub(super) fn values(payload: &Value) -> Result<BTreeMap<String, JoinParameterValue>, ErrorCode> {
    let list = payload
        .as_array()
        .filter(|l| l.len() <= MAX_VALUES)
        .ok_or(ErrorCode::InvalidMessage)?;
    let mut values = BTreeMap::new();
    for entry in list {
        let entry = entry.as_object().ok_or(ErrorCode::InvalidMessage)?;
        ipc::version(entry)?;
        fields(entry, &["parameter_id", "value"])?;
        let id = text(entry, "parameter_id")?;
        if values
            .insert(id, parameter_value(&entry["value"])?)
            .is_some()
        {
            return Err(ErrorCode::InvalidMessage);
        }
    }
    Ok(values)
}

pub(crate) enum PreflightRequest {
    State,
    ChooseKey {
        key_id: String,
    },
    ChooseArchive,
    CreateArchive {
        name: String,
    },
    /// BACKUP-B (U-OPS-06): back up the verified archive.
    BackupArchive {
        /// The archive the operator was shown.
        archive_ref: String,
    },
    /// U-OPS-08: restore a backup chosen in the folder dialog into a new
    /// archive of the account's `archives`.
    RestoreArchive,
    Parameters {
        schema_ref: String,
    },
    Namespace {
        schema_ref: String,
        archive_ref: String,
        submission_id: String,
        values: BTreeMap<String, JoinParameterValue>,
    },
    /// M-FLUSSI-02 (D-09, D-10): the flow's archive of the account.
    Flow {
        schema_ref: String,
        request: FlowArchive,
    },
}
impl PreflightRequest {
    pub(crate) fn decode(operation: &str, payload: &Map<String, Value>) -> Result<Self, ErrorCode> {
        ipc::request_version(operation, payload)?;
        match operation {
            "history_archive_state" => {
                fields(payload, &[])?;
                Ok(Self::State)
            }
            "history_key_choose" => {
                fields(payload, &["key_id"])?;
                Ok(Self::ChooseKey {
                    key_id: text(payload, "key_id")?,
                })
            }
            "history_archive_choose" => {
                fields(payload, &[])?;
                Ok(Self::ChooseArchive)
            }
            "history_archive_create" => {
                fields(payload, &["name"])?;
                Ok(Self::CreateArchive {
                    name: archive_name(payload)?,
                })
            }
            "history_archive_backup" => {
                fields(payload, &["archive_ref"])?;
                Ok(Self::BackupArchive {
                    archive_ref: hex32(&payload["archive_ref"])?,
                })
            }
            "history_archive_restore" => {
                fields(payload, &[])?;
                Ok(Self::RestoreArchive)
            }
            "history_namespace_parameters" => {
                fields(payload, &["schema_ref"])?;
                Ok(Self::Parameters {
                    schema_ref: handle(payload, "schema_ref")?,
                })
            }
            "history_namespace_check" => {
                fields(
                    payload,
                    &["schema_ref", "archive_ref", "submission_id", "values"],
                )?;
                Ok(Self::Namespace {
                    schema_ref: handle(payload, "schema_ref")?,
                    archive_ref: hex32(&payload["archive_ref"])?,
                    submission_id: text(payload, "submission_id")?,
                    values: values(&payload["values"])?,
                })
            }
            "history_archive_default"
            | "history_archive_create_default"
            | "history_archive_select"
            | "history_archive_import" => {
                fields(payload, &["schema_ref"])?;
                Ok(Self::Flow {
                    schema_ref: handle(payload, "schema_ref")?,
                    request: match operation {
                        "history_archive_default" => FlowArchive::Resolve,
                        "history_archive_create_default" => FlowArchive::Create,
                        "history_archive_select" => FlowArchive::Select,
                        _ => FlowArchive::Import,
                    },
                })
            }
            _ => Err(ErrorCode::UnknownOperation),
        }
    }
    /// The catalog schema a namespace request names, if any.
    pub(crate) fn schema_ref(&self) -> Option<&str> {
        match self {
            Self::Parameters { schema_ref }
            | Self::Namespace { schema_ref, .. }
            | Self::Flow { schema_ref, .. } => Some(schema_ref),
            _ => None,
        }
    }
}

/// Native pickers of the owning window (`state::Native`).
pub(crate) trait Pickers {
    fn key_file(&self) -> Result<Option<PathBuf>, ErrorCode>;
    fn archive_folder(&self) -> Result<Option<PathBuf>, ErrorCode>;
    /// The folder dialog opened on `start` (D-09: the account's `storico`).
    fn archive_folder_in(&self, start: &std::path::Path) -> Result<Option<PathBuf>, ErrorCode> {
        let _ = start;
        self.archive_folder()
    }
    /// Native confirmation of an archive import (D-10).
    fn confirm_import(&self, _title: &str, _message: &str) -> Result<bool, ErrorCode> {
        Err(ErrorCode::TechnicalFailure)
    }
}

struct Key {
    key_id: String,
    /// Canonical path, kept only for the key-inside-archive check.
    path: PathBuf,
    provider: FilePersistenceKeyProvider,
}
struct Archive {
    reference: String,
    storage_format: u32,
    /// Shared with the historical run worker, which borrows it for the life
    /// of its preview (U-CAD-01 D-3); no key or archive choice happens while
    /// that run is active (`Configuration::history_preflight`).
    repository: Arc<SQLitePersistenceAdapter>,
    /// Canonical archive folder: approval files never go inside (U-CAD-06).
    root: std::path::PathBuf,
}

/// How a catalog schema runs historically: a snapshot profile (CAD,
/// U-CAD-05) or a cross-run profile (SIOC, U-NORM-04). The core decides, by
/// the resolution that succeeds; any other schema is not historical.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Snapshot,
    CrossRun,
}
impl Kind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Snapshot => "snapshot",
            Self::CrossRun => "cross_run",
        }
    }
}

/// The historical resolution of one acquired catalog entry: snapshot first,
/// then a profile declaring cross-run validation. `None`: not historical.
pub(crate) fn resolve(
    raw: RawFlowSchema,
    key: &SchemaKey,
) -> Result<Option<(Kind, ResolvedHistoricalSchema)>, ErrorCode> {
    let registry = registry(raw)?;
    if let Ok(resolved) = registry.resolve_historical_snapshot(key) {
        return Ok(Some((Kind::Snapshot, resolved)));
    }
    Ok(registry
        .resolve_historical_validation(key)
        .ok()
        .filter(|r| {
            r.profile()
                .policy()
                .is_some_and(|p| p.cross_run_validation.is_some())
        })
        .map(|resolved| (Kind::CrossRun, resolved)))
}

/// The period the core bound: a CAD, SIAR, HOSPICE or COT quarter or a SIOC month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Period {
    Quarter { year: u16, quarter: u8 },
    Month { year: u16, month: u8 },
}
impl Period {
    /// `year` with exactly one of `quarter` and `month`, the other null.
    pub(crate) fn dto(self) -> (u16, Option<u8>, Option<u8>) {
        match self {
            Self::Quarter { year, quarter } => (year, Some(quarter), None),
            Self::Month { year, month } => (year, None, Some(month)),
        }
    }
}

/// A historical run bound by the core on the verified archive (U-CAD-05,
/// U-NORM-04).
pub(crate) struct Bound {
    pub(crate) repository: Arc<SQLitePersistenceAdapter>,
    pub(crate) archive: std::path::PathBuf,
    pub(crate) parameters: BTreeMap<String, NamespaceValue>,
    pub(crate) kind: Kind,
    pub(crate) base_generation: Option<SnapshotRevision>,
    pub(crate) period: Period,
}

/// One history line of the verified archive, bound by the core for a
/// read-only consultation (U-CAD-07).
pub(crate) struct Line {
    pub(crate) repository: Arc<SQLitePersistenceAdapter>,
    /// Canonical archive folder: no exported file goes inside.
    pub(crate) archive: std::path::PathBuf,
    pub(crate) read: HistoricalNamespaceRead,
}

/// The typed namespace values the core binds, `None` when an integer is out
/// of i64 (a binding the core refuses too).
fn namespace_values(
    values: &BTreeMap<String, JoinParameterValue>,
) -> Option<BTreeMap<String, NamespaceValue>> {
    values
        .iter()
        .map(|(id, value)| {
            Some((
                id.clone(),
                match value {
                    JoinParameterValue::Text(text) => NamespaceValue::String(text.clone()),
                    // Same conversion as the core text path.
                    JoinParameterValue::Integer(value) => {
                        NamespaceValue::Integer(value.to_string().parse().ok()?)
                    }
                },
            ))
        })
        .collect()
}

/// Key and archive of one application instance.
#[derive(Default)]
pub(crate) struct Preflight {
    key: Option<Key>,
    archive: Option<Archive>,
    /// Every file loaded as key in this instance, so no alias of any of them
    /// becomes an input. It grows only with distinct files the user picks.
    secrets: Vec<ProtectedInput>,
    /// Every document attested in this instance, withdrawn or not and
    /// whatever archive it was for: never an approval destination (U-CAD-06
    /// R1-01). It survives the reset of `origins` on a new key or archive.
    evidence: Vec<ProtectedInput>,
    /// Origins and consent of the next run, bound to the archive above.
    origins: super::origins::Origins,
    /// `archives` of the per-account root, where new archives go (U-OPS-03);
    /// `None` when the root is not provisioned.
    archives: Option<PathBuf>,
    /// `backups` of the per-account root, where backups go (U-OPS-06).
    backups: Option<PathBuf>,
    /// `storico` of the per-account root (D-09, S-02).
    storico: Option<PathBuf>,
    /// The flow archive held now, when it was resolved for a flow.
    active: Option<storico::Active>,
    /// A rejection to show at the next state (the remembered key failed).
    notice: Option<&'static str>,
    /// Archives (`storico::archive_id`) whose interrupted import was undone
    /// and not yet said (T-UR-120).
    import_undone: BTreeSet<String>,
    /// The archive each flow uses in this session, as last chosen, created
    /// or imported (`None`: the flow's default folder). It wins over the
    /// remembered settings, so a choice that could not be saved still holds
    /// for the session (Codex R1-01).
    chosen: BTreeMap<String, Option<PathBuf>>,
}

fn key_reason(error: FileKeyError) -> Result<&'static str, ErrorCode> {
    Ok(match error {
        FileKeyError::InvalidKeyId => "key_id_invalid",
        FileKeyError::InvalidSource => "key_source_invalid",
        FileKeyError::Unavailable => "key_unavailable",
        FileKeyError::UnsafeSource => "key_unsafe",
        FileKeyError::ChangedSource => "key_changed",
        FileKeyError::InvalidLength => "key_length",
        _ => return Err(ErrorCode::TechnicalFailure),
    })
}

fn protection_reason(error: &ProtectionError) -> &'static str {
    match error {
        ProtectionError::KeyMismatch => "key_mismatch",
        _ => "protection_incompatible",
    }
}

/// Storage failures the operator can act on; any other is technical.
pub(super) fn storage_reason(error: &PersistenceError) -> Result<&'static str, ErrorCode> {
    Ok(match error {
        PersistenceError::StorageUninitialized => "archive_missing",
        PersistenceError::StorageAlreadyExists => "archive_exists",
        PersistenceError::UnrecognizedStorage => "archive_unrecognized",
        PersistenceError::CorruptStorage => "archive_corrupt",
        PersistenceError::UnsafeStorageLocation => "archive_unsafe",
        PersistenceError::UnsupportedStorageFilesystem => "archive_filesystem",
        PersistenceError::UnsupportedStorageVersion { .. } => "archive_version",
        PersistenceError::StorageUpgradeRequired { .. } => "archive_upgrade_required",
        PersistenceError::StorageBusy => "archive_busy",
        PersistenceError::StorageUnavailable => "archive_unavailable",
        PersistenceError::Protection(error) => protection_reason(error),
        _ => return Err(ErrorCode::TechnicalFailure),
    })
}

pub(super) fn preflight_reason(
    error: &HistoricalValidationError,
) -> Result<&'static str, ErrorCode> {
    Ok(match error {
        HistoricalValidationError::InvalidRequest => "invalid_request",
        HistoricalValidationError::Resolution(_) => "not_historical",
        HistoricalValidationError::Approval(_) => "invalid_binding",
        HistoricalValidationError::Protection(error) => protection_reason(error),
        HistoricalValidationError::Persistence(error) => storage_reason(error)?,
        _ => return Err(ErrorCode::TechnicalFailure),
    })
}

impl Preflight {
    pub(crate) fn set_archives(&mut self, archives: PathBuf) {
        self.archives = Some(archives);
    }
    pub(crate) fn set_backups(&mut self, backups: PathBuf) {
        self.backups = Some(backups);
    }

    /// Hold `repository`, opened or created at `root` with the current key,
    /// as the verified archive under a fresh reference.
    fn adopt(
        &mut self,
        repository: SQLitePersistenceAdapter,
        storage_format: u32,
        root: PathBuf,
    ) -> Result<(), ErrorCode> {
        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce).map_err(|_| ErrorCode::TechnicalFailure)?;
        self.archive = Some(Archive {
            reference: nonce.iter().map(|b| format!("{b:02x}")).collect(),
            storage_format,
            repository: Arc::new(repository),
            root,
        });
        Ok(())
    }

    /// Whether `path` names a file loaded as key in this instance, the
    /// current key or any earlier one.
    pub(crate) fn is_key(&self, path: &std::path::Path) -> bool {
        self.secrets.iter().any(|secret| secret.names(path))
    }

    /// Identities of every file loaded as key in this instance, which the
    /// export protects as destinations (R3-01).
    pub(crate) fn secrets(&self) -> &[ProtectedInput] {
        &self.secrets
    }

    /// Identities of every document attested in this instance.
    pub(crate) fn evidence(&self) -> &[ProtectedInput] {
        &self.evidence
    }

    /// Origins and consent kept for the next run (U-CAD-05 reads and
    /// publishes them around a run).
    pub(crate) fn origins_slot(&mut self) -> &mut super::origins::Origins {
        &mut self.origins
    }

    /// The reference of the archive verified now, if any.
    pub(crate) fn current_archive(&self) -> Option<&str> {
        self.archive.as_ref().map(|a| a.reference.as_str())
    }

    /// Whether `archive_ref` names the archive verified now.
    pub(crate) fn is_current(&self, archive_ref: &str) -> bool {
        self.archive
            .as_ref()
            .is_some_and(|a| a.reference == archive_ref)
    }

    /// The core's preflight of a historical run on the archive `archive_ref`,
    /// the same binding `history_namespace_check` shows: `preflight_snapshot`
    /// for a snapshot profile, `preflight_cross_run` for a cross-run one.
    /// `Ok(Err(reason))` for a rejection the operator can act on,
    /// `StaleContext` for another archive, `not_historical` for a schema
    /// with no historical profile. No archive is bound to a schema whose own
    /// one waits to be put back (T-UR-120); the one held stays held, since
    /// another flow's run may be using it.
    pub(crate) fn bind(
        &mut self,
        archive_ref: &str,
        key: &SchemaKey,
        raw: RawFlowSchema,
        values: &BTreeMap<String, JoinParameterValue>,
        submission_id: &str,
    ) -> Result<Result<Bound, &'static str>, ErrorCode> {
        if self.is_current(archive_ref)
            && let Err(reason) = self.recover_import(&storico::archive_id(key))
        {
            return Ok(Err(reason));
        }
        let archive = self
            .archive
            .as_ref()
            .filter(|a| a.reference == archive_ref)
            .ok_or(ErrorCode::StaleContext)?;
        let Some(parameters) = namespace_values(values) else {
            return Ok(Err("invalid_binding"));
        };
        let Some((kind, _)) = resolve(raw.clone(), key)? else {
            return Ok(Err("not_historical"));
        };
        let validation = ValidationService::new(registry(raw)?);
        let service = HistoricalValidationService::new(
            &validation,
            &*archive.repository,
            archive.repository.protector(),
        );
        let bound = match kind {
            Kind::Snapshot => service
                .preflight_snapshot(key, &parameters, submission_id)
                .map(|p| {
                    (
                        p.base_generation,
                        Period::Quarter {
                            year: p.year,
                            quarter: p.quarter,
                        },
                    )
                }),
            Kind::CrossRun => service
                .preflight_cross_run(key, &parameters, submission_id)
                .and_then(|p| {
                    let year = p.year;
                    let period = match (p.month, p.quarter) {
                        (Some(month), None) => Period::Month { year, month },
                        (None, Some(quarter)) => Period::Quarter { year, quarter },
                        _ => return Err(HistoricalValidationError::InvalidRequest),
                    };
                    Ok((p.base_generation, period))
                }),
        };
        Ok(match bound {
            Ok((base_generation, period)) => Ok(Bound {
                repository: archive.repository.clone(),
                archive: archive.root.clone(),
                parameters,
                kind,
                base_generation,
                period,
            }),
            Err(error) => Err(preflight_reason(&error)?),
        })
    }

    /// The history line of `values` in the archive `archive_ref`, bound by
    /// the core from exactly the namespace parameters (U-CAD-07):
    /// `Ok(Err(reason))` for a rejection, `StaleContext` for another archive.
    /// Refused as `bind` while the schema's own archive waits to be put back.
    pub(crate) fn line(
        &mut self,
        archive_ref: &str,
        key: &SchemaKey,
        raw: RawFlowSchema,
        values: &BTreeMap<String, JoinParameterValue>,
    ) -> Result<Result<Line, &'static str>, ErrorCode> {
        if self.is_current(archive_ref)
            && let Err(reason) = self.recover_import(&storico::archive_id(key))
        {
            return Ok(Err(reason));
        }
        let archive = self
            .archive
            .as_ref()
            .filter(|a| a.reference == archive_ref)
            .ok_or(ErrorCode::StaleContext)?;
        let Some(parameters) = namespace_values(values) else {
            return Ok(Err("invalid_binding"));
        };
        let validation = ValidationService::new(registry(raw)?);
        let service = HistoricalValidationService::new(
            &validation,
            &*archive.repository,
            archive.repository.protector(),
        );
        Ok(match service.history_namespace(key, &parameters) {
            Ok(read) => Ok(Line {
                repository: archive.repository.clone(),
                archive: archive.root.clone(),
                read,
            }),
            // No submission here: an unusable policy is not historical.
            Err(HistoricalValidationError::InvalidRequest) => Err("not_historical"),
            Err(error) => Err(preflight_reason(&error)?),
        })
    }

    /// Origins and omissions of the next run on the verified archive
    /// (U-CAD-04); no file loaded as key is read as evidence.
    pub(crate) fn origins(
        &mut self,
        request: super::origins::OriginsRequest,
        request_id: &str,
        dialogs: &dyn super::origins::EvidenceDialogs,
        now: std::time::SystemTime,
    ) -> Result<Vec<u8>, ErrorCode> {
        let current = self.archive.as_ref().map(|a| a.reference.as_str());
        let secrets = &self.secrets;
        let is_key = |path: &std::path::Path| secrets.iter().any(|s| s.names(path));
        let answer = self
            .origins
            .dispatch(request, request_id, current, dialogs, &is_key, now);
        self.evidence.extend(self.origins.take_documents());
        answer
    }

    /// The key and the archive held, as the renderer sees them: the archive
    /// by reference, format and folder name (`shown_name`), never a path.
    fn snapshot(&self, rejection: Option<&str>) -> Value {
        json!({"schemaVersion":1,
            "key":self.key.as_ref().map(|k| json!({"schemaVersion":1,"key_id":k.key_id})),
            "archive":self.archive.as_ref().map(|a| json!({"schemaVersion":1,
                "archive_ref":a.reference,"storage_format":a.storage_format.to_string(),
                "name":shown_name(&a.root)})),
            "rejection":rejection})
    }

    pub(crate) fn dispatch(
        &mut self,
        request: PreflightRequest,
        request_id: &str,
        pickers: &dyn Pickers,
        schema: Option<(SchemaKey, RawFlowSchema)>,
        inputs: &[PathBuf],
    ) -> Result<Vec<u8>, ErrorCode> {
        let payload = match request {
            PreflightRequest::State => {
                let notice = self.notice.take();
                self.snapshot(notice)
            }
            PreflightRequest::Flow { request, .. } => {
                let (key, raw) = schema.ok_or(ErrorCode::StaleContext)?;
                let historical = resolve(raw, &key)?.is_some();
                let mut answer = self.dispatch_flow(request, &key, historical, pickers)?;
                // An import always says what it imported, `null` included.
                if request == FlowArchive::Import
                    && let Some(object) = answer.as_object_mut()
                {
                    object.entry("imported").or_insert(Value::Null);
                }
                answer
            }
            PreflightRequest::ChooseKey { key_id } => {
                let Some(path) = pickers.key_file()? else {
                    return ipc::response(request_id, self.snapshot(None));
                };
                // The archive was verified with the previous key only.
                self.archive = None;
                self.active = None;
                self.key = None;
                self.origins = Default::default();
                // Before any read: a file whose bytes may already be in
                // diagnostics or reports is no secret.
                let file = ProtectedInput::capture(&path);
                if inputs.iter().any(|input| file.names(input)) {
                    return ipc::response(request_id, self.snapshot(Some("key_is_input")));
                }
                let loaded = fs::canonicalize(&path)
                    .map_err(|_| FileKeyError::Unavailable)
                    .and_then(|canonical| {
                        Ok((canonical, FilePersistenceKeyProvider::load(&key_id, &path)?))
                    });
                match loaded {
                    Ok((path, provider)) => {
                        if !self.secrets.contains(&file) {
                            self.secrets.push(file);
                        }
                        // S-02: remembered for the account, reloaded at start.
                        let saved = self.storico.is_none()
                            || self.save_settings(|s| {
                                s.key_id = Some(key_id.clone());
                                s.key_file = Some(path.clone());
                            });
                        self.key = Some(Key {
                            key_id,
                            path,
                            provider,
                        });
                        self.snapshot((!saved).then_some("settings_unsaved"))
                    }
                    Err(error) => self.snapshot(Some(key_reason(error)?)),
                }
            }
            PreflightRequest::ChooseArchive => {
                let key = self.key.as_ref().ok_or(ErrorCode::InvalidState)?;
                let Some(root) = pickers.archive_folder()? else {
                    return ipc::response(request_id, self.snapshot(None));
                };
                self.archive = None;
                self.active = None;
                self.origins = Default::default();
                let opened = (|| {
                    // As the CLI: the key file must not live inside the archive.
                    let canonical = fs::canonicalize(&root).map_err(|_| "archive_unavailable")?;
                    if key.path.starts_with(&canonical) {
                        return Err("key_inside_archive");
                    }
                    let repository =
                        SQLitePersistenceAdapter::open(&root, Some(&key.key_id), &key.provider)
                            .map_err(|e| storage_reason(&e).unwrap_or("archive_unavailable"))?;
                    let storage_format = repository
                        .settings()
                        .map_err(|e| storage_reason(&e).unwrap_or("archive_unavailable"))?
                        .format_version;
                    Ok((repository, storage_format, canonical))
                })();
                match opened {
                    Ok((repository, storage_format, root)) => {
                        self.adopt(repository, storage_format, root)?;
                        self.snapshot(None)
                    }
                    Err(reason) => self.snapshot(Some(reason)),
                }
            }
            PreflightRequest::CreateArchive { name } => {
                let key = self.key.as_ref().ok_or(ErrorCode::InvalidState)?;
                let archives = self.archives.as_ref().ok_or(ErrorCode::InvalidState)?;
                self.archive = None;
                self.origins = Default::default();
                self.active = None;
                let root = archives.join(&name);
                // `create` refuses an existing archive (`archive_exists`) and a
                // folder that is not private (`archive_unsafe`); it never
                // overwrites or repairs.
                let created =
                    SQLitePersistenceAdapter::create(&root, Some(&key.key_id), &key.provider)
                        .and_then(|repository| {
                            let format = repository.settings()?.format_version;
                            Ok((repository, format))
                        })
                        .map_err(|e| storage_reason(&e).unwrap_or("archive_unavailable"))
                        .and_then(|(repository, format)| {
                            let canonical =
                                fs::canonicalize(&root).map_err(|_| "archive_unavailable")?;
                            Ok((repository, format, canonical))
                        });
                match created {
                    Ok((repository, storage_format, root)) => {
                        self.adopt(repository, storage_format, root)?;
                        self.snapshot(None)
                    }
                    Err(reason) => self.snapshot(Some(reason)),
                }
            }
            PreflightRequest::BackupArchive { archive_ref } => {
                // The key held is the one that verified this archive (an
                // archive is dropped on any new key choice).
                let (Some(key), Some(archive)) = (&self.key, &self.archive) else {
                    return Err(ErrorCode::InvalidState);
                };
                // The copy is of the archive the operator was shown: Analisi
                // may have resolved another flow's since (T-UR-119).
                if archive.reference != archive_ref {
                    return Err(ErrorCode::StaleContext);
                }
                let backups = self.backups.as_ref().ok_or(ErrorCode::InvalidState)?;
                let name = dated_name(&archive.root, "", std::time::SystemTime::now());
                // shortcut: synchronous on the IPC thread like `open` and
                // `create`; a very large archive freezes the window until the
                // copy is verified. Move to a backend job if archives grow.
                let answer = archive.repository.backup(
                    &backups.join(&name),
                    Some(&key.key_id),
                    &key.provider,
                );
                match answer {
                    Ok(backup) => json!({"schemaVersion":2,"backup":{"schemaVersion":1,
                        "name":name,"storage_format":backup.format_version().to_string()},
                        "rejection":null}),
                    Err(error) => {
                        let reason = match error {
                            PersistenceError::BackupUnverified => "backup_unverified",
                            PersistenceError::CopyNotRemoved { .. } => "backup_left",
                            PersistenceError::StorageAlreadyExists => "backup_exists",
                            other => storage_reason(&other)?,
                        };
                        json!({"schemaVersion":2,"backup":null,"rejection":reason})
                    }
                }
            }
            PreflightRequest::RestoreArchive => {
                let key = self.key.as_ref().ok_or(ErrorCode::InvalidState)?;
                let archives = self.archives.as_ref().ok_or(ErrorCode::InvalidState)?;
                let Some(backup) = pickers.archive_folder()? else {
                    return ipc::response(
                        request_id,
                        json!({"schemaVersion":2,"state":self.snapshot(None),"restored":null}),
                    );
                };
                // As a choice of archive: whatever happens, the current one
                // is dropped, and the restored one is held only once verified.
                self.archive = None;
                self.active = None;
                self.origins = Default::default();
                let name = dated_name(&backup, "-ripristino", std::time::SystemTime::now());
                let root = archives.join(&name);
                let restored = (|| {
                    let canonical = fs::canonicalize(&backup).map_err(|_| "archive_unavailable")?;
                    if key.path.starts_with(&canonical) {
                        return Err("key_inside_archive");
                    }
                    // shortcut: synchronous on the IPC thread, like `backup`;
                    // a very large archive freezes the window until its whole
                    // history is verified. Move to a backend job if archives grow.
                    let (repository, inventory) = SQLitePersistenceAdapter::restore(
                        &backup,
                        &root,
                        Some(&key.key_id),
                        &key.provider,
                    )
                    .map_err(|error| match error {
                        PersistenceError::BackupUnverified => "restore_unverified",
                        PersistenceError::CopyNotRemoved { .. } => "restore_left",
                        PersistenceError::StorageAlreadyExists => "restore_exists",
                        other => storage_reason(&other).unwrap_or("archive_unavailable"),
                    })?;
                    let format = repository
                        .settings()
                        .map_err(|e| storage_reason(&e).unwrap_or("archive_unavailable"))?
                        .format_version;
                    let canonical = fs::canonicalize(&root).map_err(|_| "archive_unavailable")?;
                    Ok((repository, inventory, format, canonical))
                })();
                match restored {
                    Ok((repository, inventory, storage_format, root)) => {
                        self.adopt(repository, storage_format, root)?;
                        json!({"schemaVersion":2,"state":self.snapshot(None),
                            "restored":{"schemaVersion":1,"name":name,
                                "namespaces":inventory.namespaces.to_string(),
                                "revisions":inventory.revisions.to_string(),
                                "records":inventory.records.to_string(),
                                "facts":inventory.facts.to_string()}})
                    }
                    Err(reason) => {
                        json!({"schemaVersion":2,"state":self.snapshot(Some(reason)),"restored":null})
                    }
                }
            }
            PreflightRequest::Parameters { schema_ref } => {
                // The caller resolved `schema_ref` to its catalog entry.
                let (key, raw) = schema.ok_or(ErrorCode::StaleContext)?;
                parameters(&schema_ref, &key, raw)?
            }
            PreflightRequest::Namespace {
                archive_ref,
                submission_id,
                values,
                ..
            } => {
                if !self.is_current(&archive_ref) {
                    return Err(ErrorCode::StaleContext);
                }
                let (key, raw) = schema.ok_or(ErrorCode::StaleContext)?;
                match self.bind(&archive_ref, &key, raw, &values, &submission_id)? {
                    Ok(bound) => {
                        let (year, quarter, month) = bound.period.dto();
                        json!({"schemaVersion":2,"preflight":{"schemaVersion":2,
                        "archive_ref":archive_ref,"kind":bound.kind.name(),
                        "base_generation":bound.base_generation.map(|r| r.value().to_string()),
                        "year":year,"quarter":quarter,"month":month},"rejection":null})
                    }
                    Err(reason) => json!({"schemaVersion":2,"preflight":null,"rejection":reason}),
                }
            }
        };
        ipc::response(request_id, payload)
    }
}

/// One acquired raw snapshot of the catalog entry, as the worker registry
/// (`jobs::registry`): resolution and binding see exactly this schema.
pub(crate) fn registry(raw: RawFlowSchema) -> Result<Arc<SchemaRegistry>, ErrorCode> {
    let mut repository = InMemorySchemaRepository::new();
    repository
        .insert(raw)
        .map_err(|_| ErrorCode::TechnicalFailure)?;
    Ok(Arc::new(SchemaRegistry::new(
        Arc::new(repository),
        SchemaCompiler,
        RawResolvedEncoding::Utf8,
    )))
}

/// Namespace parameters the historical profile declares, in the shape of the
/// plan descriptors (`parameter_id`, `value_kind`); domains stay in the core.
/// `namespace` marks those that name the history line, the only values a
/// read of the committed history sends (U-CAD-07); the others (the period)
/// belong to a run.
fn parameters(schema_ref: &str, key: &SchemaKey, raw: RawFlowSchema) -> Result<Value, ErrorCode> {
    Ok(match resolve(raw, key)? {
        Some((kind, resolved)) => {
            let profile = resolved.profile();
            let line = profile
                .policy()
                .map(|p| p.namespace_parameters.clone())
                .unwrap_or_default();
            let parameters: Vec<Value> = profile
                .parameters()
                .iter()
                .enumerate()
                .map(|(index, p)| {
                    let (id, kind) = match p {
                        ParameterDefinition::String { id, .. } => (id, "text"),
                        ParameterDefinition::Integer { id, .. } => (id, "integer"),
                    };
                    json!({"schemaVersion":1,"parameter_id":id,"value_kind":kind,
                        "namespace":line.contains(&index)})
                })
                .collect();
            json!({"schemaVersion":1,"schema_ref":schema_ref,"kind":kind.name(),
                "parameters":parameters,"rejection":null})
        }
        None => json!({"schemaVersion":1,"schema_ref":schema_ref,"kind":null,"parameters":null,
            "rejection":"not_historical"}),
    })
}

/// Synthetic key and archive on the qualified workspace volume (the core
/// refuses temporary filesystems). Public fixed bytes only.
#[cfg(test)]
pub(crate) mod fixture {
    use super::Pickers;
    use crate::ipc::ErrorCode;
    use lintra::{
        FilePersistenceKeyProvider, PersistenceKey, PersistenceKeyProvider, ProtectionError,
        SQLitePersistenceAdapter,
    };
    use std::{fs, io::Write, path::PathBuf, sync::Arc};

    pub(crate) const KEY_ID: &str = "synthetic-history-key";
    pub(crate) const KEY: &[u8; 32] = b"PUBLIC-SYNTHETIC-HISTORY-KEY-001";

    pub(crate) struct Files {
        pub dir: tempfile::TempDir,
        pub key: PathBuf,
        pub archive: PathBuf,
    }
    /// Only makes the private folder of a key file; never the tested key.
    struct Bootstrap;
    impl PersistenceKeyProvider for Bootstrap {
        fn resolve(&self, _: &str) -> Result<Arc<PersistenceKey>, ProtectionError> {
            Ok(Arc::new(PersistenceKey::new(vec![0xaa; 32])?))
        }
    }
    impl Files {
        /// The private folder `name`, made by the core on first use (see
        /// `key_file`) and reused after: a CI checkout can let other accounts
        /// write to it, which the reference-tree check rightly refuses
        /// (`SharedMutation` on the Windows runner, U-CAD-09).
        pub(crate) fn private_dir(&self, name: &str) -> PathBuf {
            let folder = self.dir.path().join(name);
            if !folder.exists() {
                drop(
                    SQLitePersistenceAdapter::create(&folder, Some("bootstrap"), &Bootstrap)
                        .unwrap(),
                );
            }
            folder
        }
        /// A private folder holding one file with these bytes. As in the core
        /// CLI tests, the folder is made by the core so it has the private
        /// ACL on Windows and 0700 on Unix; its bootstrap database is not a
        /// tested archive. The file inherits the ACL; Unix needs 0600.
        pub(crate) fn key_file(&self, name: &str, bytes: &[u8]) -> PathBuf {
            self.key_file_named(name, "hmac.key", bytes)
        }
        /// The same with the file name chosen; the provider ignores names,
        /// so a key may carry an export extension (Codex U-CAD-03 R3-01).
        pub(crate) fn key_file_named(&self, name: &str, file: &str, bytes: &[u8]) -> PathBuf {
            let path = self.private_dir(name).join(file);
            let mut options = fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            options.open(&path).unwrap().write_all(bytes).unwrap();
            path
        }
    }
    /// An empty archive created by the core with the synthetic key.
    pub(crate) fn files() -> Files {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/history-preflight-tests");
        fs::create_dir_all(&base).unwrap();
        let mut files = Files {
            dir: tempfile::tempdir_in(base).unwrap(),
            key: PathBuf::new(),
            archive: PathBuf::new(),
        };
        files.key = files.key_file("keys", KEY);
        files.archive = files.dir.path().join("archive");
        let provider = FilePersistenceKeyProvider::load(KEY_ID, &files.key).unwrap();
        SQLitePersistenceAdapter::create(&files.archive, Some(KEY_ID), &provider).unwrap();
        files
    }
    /// What the native dialogs would answer.
    pub(crate) struct Picks {
        pub key: Option<PathBuf>,
        pub archive: Option<PathBuf>,
    }
    impl Pickers for Picks {
        fn key_file(&self) -> Result<Option<PathBuf>, ErrorCode> {
            Ok(self.key.clone())
        }
        fn archive_folder(&self) -> Result<Option<PathBuf>, ErrorCode> {
            Ok(self.archive.clone())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixture::{KEY_ID, Picks, files};
    use super::*;

    fn decode(operation: &str, payload: Value) -> Result<PreflightRequest, ErrorCode> {
        PreflightRequest::decode(operation, payload.as_object().unwrap())
    }
    fn run(slot: &mut Preflight, request: PreflightRequest, picks: &Picks) -> Value {
        let bytes = slot.dispatch(request, "t", picks, None, &[]).unwrap();
        serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone()
    }
    fn key(slot: &mut Preflight, id: &str, path: Option<PathBuf>) -> Value {
        let picks = Picks {
            key: path,
            archive: None,
        };
        run(
            slot,
            PreflightRequest::ChooseKey { key_id: id.into() },
            &picks,
        )
    }
    fn archive(slot: &mut Preflight, path: Option<PathBuf>) -> Result<Value, ErrorCode> {
        let picks = Picks {
            key: None,
            archive: path,
        };
        let bytes = slot.dispatch(PreflightRequest::ChooseArchive, "t", &picks, None, &[])?;
        Ok(serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone())
    }

    #[test]
    fn decode_accepts_only_exact_versioned_dtos() {
        let ok = |op: &str, payload: Value| decode(op, payload).is_ok();
        let archive_ref = "0".repeat(32);
        let value = |kind: &str, text: &str| json!({"schemaVersion":1,"kind":kind,"text":text});
        let entry = |id: &str, kind: &str, text: &str| json!({"schemaVersion":1,"parameter_id":id,"value":value(kind, text)});
        let check = |values: Value| {
            json!({"schemaVersion":1,"schema_ref":"i_schema_0","archive_ref":archive_ref,
                "submission_id":"T1","values":values})
        };
        let with = |mut payload: Value, name: &str, field: Value| {
            payload[name] = field;
            payload
        };
        assert!(ok("history_archive_state", json!({"schemaVersion":1})));
        assert!(ok("history_archive_choose", json!({"schemaVersion":1})));
        assert!(ok(
            "history_key_choose",
            json!({"schemaVersion":1,"key_id":KEY_ID})
        ));
        assert!(ok(
            "history_namespace_parameters",
            json!({"schemaVersion":1,"schema_ref":"i_schema_0"})
        ));
        assert!(ok("history_namespace_check", check(json!([]))));
        let Ok(PreflightRequest::Namespace { values, .. }) = decode(
            "history_namespace_check",
            check(json!([
                entry("unit", "text", "501"),
                entry("year", "integer", "2026")
            ])),
        ) else {
            panic!("expected a namespace check")
        };
        assert_eq!(values["unit"], JoinParameterValue::Text("501".into()));
        assert_eq!(
            values["year"],
            JoinParameterValue::Integer("2026".parse().unwrap())
        );
        let many: Vec<Value> = (0..33)
            .map(|i| entry(&format!("p{i}"), "text", "x"))
            .collect();
        for (op, payload, code) in [
            (
                "history_archive_choose",
                json!({"schemaVersion":1,"path":"/x"}),
                ErrorCode::InvalidMessage,
            ),
            (
                "history_key_choose",
                json!({"schemaVersion":1,"key_id":KEY_ID,"path":"/k"}),
                ErrorCode::InvalidMessage,
            ),
            (
                "history_key_choose",
                json!({"schemaVersion":1,"key_id":""}),
                ErrorCode::InvalidMessage,
            ),
            (
                "history_key_choose",
                json!({"schemaVersion":1,"key_id":"a\nb"}),
                ErrorCode::InvalidMessage,
            ),
            (
                "history_key_choose",
                json!({"schemaVersion":1,"key_id":"k".repeat(129)}),
                ErrorCode::InvalidMessage,
            ),
            (
                "history_key_choose",
                json!({"schemaVersion":1,"key_id":7}),
                ErrorCode::InvalidMessage,
            ),
            (
                "history_key_choose",
                json!({"schemaVersion":2,"key_id":KEY_ID}),
                ErrorCode::UnsupportedVersion,
            ),
            (
                "history_namespace_parameters",
                json!({"schemaVersion":1,"schema_ref":"../x"}),
                ErrorCode::InvalidMessage,
            ),
            (
                "history_namespace_check",
                with(check(json!([])), "archive_ref", json!("A".repeat(32))),
                ErrorCode::InvalidMessage,
            ),
            (
                "history_namespace_check",
                with(check(json!([])), "path", json!("/x")),
                ErrorCode::InvalidMessage,
            ),
            (
                "history_namespace_check",
                with(check(json!([])), "submission_id", json!("")),
                ErrorCode::InvalidMessage,
            ),
            (
                "history_namespace_check",
                check(json!({})),
                ErrorCode::InvalidMessage,
            ),
            (
                "history_namespace_check",
                check(json!([
                    entry("year", "integer", "2026"),
                    entry("year", "integer", "2027")
                ])),
                ErrorCode::InvalidMessage,
            ),
            (
                "history_namespace_check",
                check(json!([entry("year", "integer", "2026.0")])),
                ErrorCode::InvalidMessage,
            ),
            (
                "history_namespace_check",
                check(json!([entry("year", "number", "2026")])),
                ErrorCode::InvalidMessage,
            ),
            (
                "history_namespace_check",
                check(json!([with(
                    entry("year", "integer", "1"),
                    "extra",
                    json!(1)
                )])),
                ErrorCode::InvalidMessage,
            ),
            (
                "history_namespace_check",
                check(json!(many)),
                ErrorCode::InvalidMessage,
            ),
            (
                "history_namespace_check",
                check(json!([with(
                    entry("year", "integer", "1"),
                    "schemaVersion",
                    json!(2)
                )])),
                ErrorCode::UnsupportedVersion,
            ),
        ] {
            assert_eq!(decode(op, payload).err(), Some(code), "{op}");
        }
    }

    #[test]
    fn an_archive_name_is_one_plain_folder_name_on_both_oses() {
        let create = |name: Value| {
            decode(
                "history_archive_create",
                json!({"schemaVersion":1,"name":name}),
            )
        };
        for name in ["cad-2026_q1", "A", "0", "COM10", "console", &"n".repeat(64)] {
            let Ok(PreflightRequest::CreateArchive { name: decoded }) = create(json!(name)) else {
                panic!("{name} should be accepted")
            };
            assert_eq!(decoded, name);
        }
        for name in [
            json!(""),
            json!("../x"),
            json!(".."),
            json!("a/b"),
            json!("a\\b"),
            json!("C:x"),
            json!("-x"),
            json!("_x"),
            json!("x.y"),
            json!("x "),
            json!("città"),
            json!("n".repeat(65)),
            json!("con"),
            json!("NUL"),
            json!("Com1"),
            json!("lpt9"),
            json!(7),
        ] {
            assert_eq!(
                create(name.clone()).err(),
                Some(ErrorCode::InvalidMessage),
                "{name}"
            );
        }
        for (payload, code) in [
            (json!({"schemaVersion":1}), ErrorCode::InvalidMessage),
            (
                json!({"schemaVersion":1,"name":"a","path":"/x"}),
                ErrorCode::InvalidMessage,
            ),
            (
                json!({"schemaVersion":2,"name":"a"}),
                ErrorCode::UnsupportedVersion,
            ),
        ] {
            assert_eq!(decode("history_archive_create", payload).err(), Some(code));
        }
    }

    #[test]
    fn an_archive_is_created_only_in_the_account_folder_and_never_over_another() {
        let files = files();
        let create = |slot: &mut Preflight, name: &str| {
            let picks = Picks {
                key: None,
                archive: None,
            };
            let request = PreflightRequest::CreateArchive { name: name.into() };
            let bytes = slot.dispatch(request, "t", &picks, None, &[])?;
            Ok::<Value, ErrorCode>(
                serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone(),
            )
        };
        let mut slot = Preflight::default();
        let folder = files.dir.path().join("archives");
        let held = lintra::PrivateDirectory::provision(&folder).unwrap();
        // No key, then no account folder: nothing is created.
        slot.set_archives(held.path().to_owned());
        assert_eq!(
            create(&mut slot, "cad").err(),
            Some(ErrorCode::InvalidState)
        );
        let mut unprovisioned = Preflight::default();
        key(&mut unprovisioned, KEY_ID, Some(files.key.clone()));
        assert_eq!(
            create(&mut unprovisioned, "cad").err(),
            Some(ErrorCode::InvalidState)
        );
        assert!(fs::read_dir(&folder).unwrap().next().is_none());
        // Created with the loaded key, private, and held as the verified archive.
        key(&mut slot, KEY_ID, Some(files.key.clone()));
        let created = create(&mut slot, "cad").unwrap();
        assert_eq!(created["rejection"], Value::Null);
        assert_eq!(created["key"]["key_id"], KEY_ID);
        assert_eq!(created["archive"]["name"], "cad");
        let archive_ref = created["archive"]["archive_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(slot.is_current(&archive_ref));
        let root = folder.join("cad");
        assert!(root.join("lintra.db").is_file());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&root).unwrap().permissions().mode() & 0o7777,
                0o700
            );
        }
        // Continuity: the same folder opens with the same key.
        let reopened = archive(&mut slot, Some(root.clone())).unwrap();
        assert_eq!(reopened["rejection"], Value::Null);
        assert_eq!(reopened["archive"]["name"], "cad");
        assert_eq!(
            reopened["archive"]["storage_format"],
            created["archive"]["storage_format"]
        );
        // Never over an existing archive; the failed attempt drops the
        // current one, as a rejected choice does.
        let again = create(&mut slot, "cad").unwrap();
        assert_eq!(again["rejection"], "archive_exists");
        assert_eq!(again["archive"], Value::Null);
        assert!(archive(&mut slot, Some(root)).unwrap()["rejection"].is_null());
        // A folder someone else made readable is refused and left as found.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let open = folder.join("open");
            fs::create_dir(&open).unwrap();
            fs::set_permissions(&open, fs::Permissions::from_mode(0o755)).unwrap();
            assert_eq!(
                create(&mut slot, "open").unwrap()["rejection"],
                "archive_unsafe"
            );
            assert_eq!(
                fs::metadata(&open).unwrap().permissions().mode() & 0o7777,
                0o755
            );
            assert!(fs::read_dir(&open).unwrap().next().is_none());
        }
    }

    /// U-OPS-06: a backup folder name is plain and dated; a folder name that
    /// is not plain (spaces, personal data) is never copied into it.
    #[test]
    fn backup_names_are_plain_and_dated_in_utc() {
        use std::time::{Duration, UNIX_EPOCH};
        let at = |seconds| UNIX_EPOCH + Duration::from_secs(seconds);
        let path = std::path::Path::new;
        assert_eq!(
            dated_name(path("/x/cad"), "", at(1_709_251_199)),
            "cad-20240229-235959"
        );
        assert_eq!(
            dated_name(path("/x/cad"), "", at(951_868_800)),
            "cad-20000301-000000"
        );
        assert_eq!(
            dated_name(path("/x/Dati Rossi"), "", at(0)),
            "archivio-19700101-000000"
        );
        assert_eq!(
            dated_name(path("/x/NUL"), "", at(0)),
            "archivio-19700101-000000"
        );
        assert_eq!(dated_name(path("/"), "", at(0)), "archivio-19700101-000000");
    }

    /// U-OPS-06 BACKUP-B: the verified archive, with the key that verified
    /// it, backed up only into the account's `backups`; the copy reopens with
    /// that key, the archive stays current, nothing is written over.
    #[test]
    fn a_backup_of_the_verified_archive_goes_only_to_the_account_backups() {
        let files = files();
        let backup = |slot: &mut Preflight| {
            let picks = Picks {
                key: None,
                archive: None,
            };
            let archive_ref = slot.current_archive().unwrap_or_default().to_owned();
            let request = PreflightRequest::BackupArchive { archive_ref };
            let bytes = slot.dispatch(request, "t", &picks, None, &[])?;
            Ok::<Value, ErrorCode>(
                serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone(),
            )
        };
        assert!(matches!(
            decode(
                "history_archive_backup",
                json!({"schemaVersion":2,"archive_ref":"a".repeat(32)})
            ),
            Ok(PreflightRequest::BackupArchive { .. })
        ));
        assert_eq!(
            decode(
                "history_archive_backup",
                json!({"schemaVersion":2,"name":"x"})
            )
            .err(),
            Some(ErrorCode::InvalidMessage)
        );
        let folder = files.dir.path().join("backups");
        let held = lintra::PrivateDirectory::provision(&folder).unwrap();
        let mut slot = Preflight::default();
        slot.set_backups(held.path().to_owned());
        // No key, then no archive: nothing.
        assert_eq!(backup(&mut slot).err(), Some(ErrorCode::InvalidState));
        key(&mut slot, KEY_ID, Some(files.key.clone()));
        assert_eq!(backup(&mut slot).err(), Some(ErrorCode::InvalidState));
        // No account folder: nothing.
        let mut unprovisioned = Preflight::default();
        key(&mut unprovisioned, KEY_ID, Some(files.key.clone()));
        archive(&mut unprovisioned, Some(files.archive.clone())).unwrap();
        assert_eq!(
            backup(&mut unprovisioned).err(),
            Some(ErrorCode::InvalidState)
        );
        assert!(fs::read_dir(&folder).unwrap().next().is_none());
        let verified = archive(&mut slot, Some(files.archive.clone())).unwrap();
        let reference = verified["archive"]["archive_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        let made = backup(&mut slot).unwrap();
        assert_eq!(made["rejection"], Value::Null);
        assert_eq!(made["backup"]["schemaVersion"], 1);
        assert_eq!(
            made["backup"]["storage_format"],
            verified["archive"]["storage_format"]
        );
        let name = made["backup"]["name"].as_str().unwrap();
        assert!(name.starts_with("archive-") && name.len() == "archive-AAAAMMGG-hhmmss".len());
        let provider = FilePersistenceKeyProvider::load(KEY_ID, &files.key).unwrap();
        SQLitePersistenceAdapter::open(&folder.join(name), Some(KEY_ID), &provider).unwrap();
        assert!(slot.is_current(&reference));
        // Never over an existing folder: the names of the next seconds are
        // taken, so the next backup is refused and they stay empty.
        let now = std::time::SystemTime::now();
        let taken: Vec<_> = (0..5)
            .map(|s| {
                folder.join(dated_name(
                    &files.archive,
                    "",
                    now + std::time::Duration::from_secs(s),
                ))
            })
            .filter(|p| !p.exists())
            .collect();
        for path in &taken {
            fs::create_dir(path).unwrap();
        }
        let again = backup(&mut slot).unwrap();
        assert_eq!(again["rejection"], "backup_exists");
        assert_eq!(again["backup"], Value::Null);
        assert!(
            taken
                .iter()
                .all(|p| fs::read_dir(p).unwrap().next().is_none())
        );
        assert!(slot.is_current(&reference));
        // The backup is an archive the same key opens from «Scegli l'archivio».
        let chosen = archive(&mut slot, Some(folder.join(name))).unwrap();
        assert_eq!(chosen["rejection"], Value::Null);
        assert_eq!(chosen["archive"]["name"], name);
        assert_eq!(
            chosen["archive"]["storage_format"],
            verified["archive"]["storage_format"]
        );
    }

    /// M-FLUSSI-07: the renderer gets the archive's folder name only when it
    /// is plain; a name with spaces, accents or other characters, or longer
    /// than 128 bytes, is withheld, and a path never leaves.
    #[test]
    fn only_a_plain_folder_name_is_shown() {
        let base = std::path::Path::new("account").join("archives");
        let long = "a".repeat(MAX_SHOWN_NAME);
        for (name, shown) in [
            ("cad", Some("cad")),
            (
                "storico-cad-20261217-141742-ripristino-20261217-141750",
                Some("storico-cad-20261217-141742-ripristino-20261217-141750"),
            ),
            ("Archivio_2026", Some("Archivio_2026")),
            (long.as_str(), Some(long.as_str())),
            (&format!("{long}a"), None),
            ("archivio con spazi", None),
            ("àrchivio", None),
            ("-cad", None),
            ("Mario.Rossi", None),
        ] {
            assert_eq!(shown_name(&base.join(name)), shown, "{name}");
        }
        assert_eq!(shown_name(std::path::Path::new("/")), None);
    }

    /// U-OPS-08: a backup chosen in the dialog is restored into a new folder
    /// of the account's `archives` and held as the verified archive, with its
    /// inventory; the backup is only read, a cancelled dialog changes nothing,
    /// a wrong key or a key inside the chosen folder restores nothing.
    #[test]
    fn a_backup_is_restored_only_into_a_new_archive_of_the_account() {
        let files = files();
        let dispatch = |slot: &mut Preflight, request, chosen: Option<PathBuf>| {
            let picks = Picks {
                key: None,
                archive: chosen,
            };
            let bytes = slot.dispatch(request, "t", &picks, None, &[])?;
            Ok::<Value, ErrorCode>(
                serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone(),
            )
        };
        assert!(matches!(
            decode("history_archive_restore", json!({"schemaVersion":1})),
            Ok(PreflightRequest::RestoreArchive)
        ));
        assert_eq!(
            decode(
                "history_archive_restore",
                json!({"schemaVersion":1,"path":"/x"})
            )
            .err(),
            Some(ErrorCode::InvalidMessage)
        );
        let archives = files.dir.path().join("archives");
        let backups = files.dir.path().join("backups");
        let held_archives = lintra::PrivateDirectory::provision(&archives).unwrap();
        let held_backups = lintra::PrivateDirectory::provision(&backups).unwrap();
        let mut slot = Preflight::default();
        slot.set_archives(held_archives.path().to_owned());
        slot.set_backups(held_backups.path().to_owned());
        // No key, then no account folder: nothing, and no dialog result used.
        assert_eq!(
            dispatch(
                &mut slot,
                PreflightRequest::RestoreArchive,
                Some(files.archive.clone())
            )
            .err(),
            Some(ErrorCode::InvalidState)
        );
        let mut unprovisioned = Preflight::default();
        key(&mut unprovisioned, KEY_ID, Some(files.key.clone()));
        assert_eq!(
            dispatch(
                &mut unprovisioned,
                PreflightRequest::RestoreArchive,
                Some(files.archive.clone())
            )
            .err(),
            Some(ErrorCode::InvalidState)
        );
        key(&mut slot, KEY_ID, Some(files.key.clone()));
        archive(&mut slot, Some(files.archive.clone())).unwrap();
        let archive_ref = slot.current_archive().unwrap().to_owned();
        let stale = PreflightRequest::BackupArchive {
            archive_ref: "0".repeat(32),
        };
        // T-UR-119: never a copy of an archive the operator was not shown.
        assert_eq!(
            dispatch(&mut slot, stale, None).err(),
            Some(ErrorCode::StaleContext)
        );
        assert!(fs::read_dir(&backups).unwrap().next().is_none());
        let made = dispatch(
            &mut slot,
            PreflightRequest::BackupArchive { archive_ref },
            None,
        )
        .unwrap();
        let chosen = backups.join(made["backup"]["name"].as_str().unwrap());
        let saved = fs::read(chosen.join("lintra.db")).unwrap();
        // A cancelled dialog: the current archive stays, nothing is restored.
        let current = slot.snapshot(None);
        let cancelled = dispatch(&mut slot, PreflightRequest::RestoreArchive, None).unwrap();
        assert_eq!(
            cancelled,
            json!({"schemaVersion":2,"state":current,"restored":null})
        );
        assert!(fs::read_dir(&archives).unwrap().next().is_none());
        // Restored, verified and held as the current archive.
        let restored = dispatch(
            &mut slot,
            PreflightRequest::RestoreArchive,
            Some(chosen.clone()),
        )
        .unwrap();
        assert_eq!(restored["state"]["rejection"], Value::Null);
        let name = restored["restored"]["name"].as_str().unwrap();
        let stamp = "-AAAAMMGG-hhmmss".len();
        assert!(
            name[..name.len() - stamp].ends_with("-ripristino"),
            "{name}"
        );
        assert!(name.starts_with(chosen.file_name().unwrap().to_str().unwrap()));
        // The held archive is named as the restored folder (M-FLUSSI-07).
        assert_eq!(restored["state"]["archive"]["name"], name);
        assert_eq!(restored["restored"]["schemaVersion"], 1);
        for count in ["namespaces", "revisions", "records", "facts"] {
            assert_eq!(restored["restored"][count], "0", "{count}");
        }
        let reference = restored["state"]["archive"]["archive_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(slot.is_current(&reference));
        let provider = FilePersistenceKeyProvider::load(KEY_ID, &files.key).unwrap();
        SQLitePersistenceAdapter::open(&archives.join(name), Some(KEY_ID), &provider).unwrap();
        assert_eq!(fs::read(chosen.join("lintra.db")).unwrap(), saved);
        // A wrong key restores nothing and drops the current archive.
        let other = files.key_file("other", &[0x5a; 32]);
        key(&mut slot, KEY_ID, Some(other));
        let refused = dispatch(
            &mut slot,
            PreflightRequest::RestoreArchive,
            Some(chosen.clone()),
        )
        .unwrap();
        assert_eq!(refused["state"]["rejection"], "key_mismatch");
        assert_eq!(refused["state"]["archive"], Value::Null);
        assert_eq!(refused["restored"], Value::Null);
        // The key file must not be inside the chosen folder.
        key(&mut slot, KEY_ID, Some(files.key.clone()));
        let inside = dispatch(
            &mut slot,
            PreflightRequest::RestoreArchive,
            Some(files.key.parent().unwrap().to_owned()),
        )
        .unwrap();
        assert_eq!(inside["state"]["rejection"], "key_inside_archive");
        assert_eq!(fs::read_dir(&archives).unwrap().count(), 1);
        assert_eq!(fs::read(chosen.join("lintra.db")).unwrap(), saved);
    }

    #[test]
    fn key_and_archive_are_verified_by_the_core_and_no_path_crosses() {
        let files = files();
        let mut slot = Preflight::default();
        let empty = json!({"schemaVersion":1,"key":null,"archive":null,"rejection":null});
        assert_eq!(
            run(
                &mut slot,
                PreflightRequest::State,
                &Picks {
                    key: None,
                    archive: None
                }
            ),
            empty
        );
        // No archive before a key, and a cancelled dialog changes nothing.
        assert_eq!(
            archive(&mut slot, Some(files.archive.clone())).err(),
            Some(ErrorCode::InvalidState)
        );
        assert_eq!(key(&mut slot, KEY_ID, None), empty);
        // The core's own key rules: identifier and exact length.
        assert_eq!(
            key(&mut slot, " spaced", Some(files.key.clone()))["rejection"],
            "key_id_invalid"
        );
        let short = files.key_file("short", &[7; 31]);
        assert_eq!(
            key(&mut slot, KEY_ID, Some(short))["rejection"],
            "key_length"
        );
        let loaded = key(&mut slot, KEY_ID, Some(files.key.clone()));
        assert_eq!(loaded["key"], json!({"schemaVersion":1,"key_id":KEY_ID}));
        assert_eq!(loaded["rejection"], Value::Null);
        // Unix permission bits: a folder that is not private (0755 under
        // the usual umask), then a private one with no archive.
        #[cfg(unix)]
        {
            let open = files.dir.path().join("open");
            fs::create_dir(&open).unwrap();
            assert_eq!(
                archive(&mut slot, Some(open)).unwrap()["rejection"],
                "archive_unsafe"
            );
            let plain = files.dir.path().join("plain");
            std::os::unix::fs::DirBuilderExt::mode(&mut fs::DirBuilder::new(), 0o700)
                .create(&plain)
                .unwrap();
            assert_eq!(
                archive(&mut slot, Some(plain)).unwrap()["rejection"],
                "archive_missing"
            );
        }
        // The key folder itself.
        let key_folder = files.key.parent().unwrap().to_owned();
        assert_eq!(
            archive(&mut slot, Some(key_folder)).unwrap()["rejection"],
            "key_inside_archive"
        );
        let verified = archive(&mut slot, Some(files.archive.clone())).unwrap();
        assert_eq!(verified["rejection"], Value::Null);
        let reference = verified["archive"]["archive_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(hex32(&json!(reference)).is_ok());
        assert_eq!(verified["archive"]["storage_format"], "3");
        let text = verified.to_string();
        assert!(!text.contains(files.dir.path().to_str().unwrap()));
        assert!(!text.contains("hmac.key"));
        // A new verification gives a new reference.
        let again = archive(&mut slot, Some(files.archive.clone())).unwrap();
        assert_ne!(
            again["archive"]["archive_ref"],
            verified["archive"]["archive_ref"]
        );
        // Other 32 bytes under the same Key ID: the archive audit refuses them,
        // and the archive verified with the previous key is gone.
        let other = files.key_file("other", &[0x5a; 32]);
        let reloaded = key(&mut slot, KEY_ID, Some(other));
        assert_eq!(reloaded["archive"], Value::Null);
        let mismatch = archive(&mut slot, Some(files.archive.clone())).unwrap();
        assert_eq!(mismatch["rejection"], "key_mismatch");
        assert_eq!(mismatch["archive"], Value::Null);
        // A rejected key leaves no key at all.
        assert_eq!(
            key(&mut slot, KEY_ID, Some(files.dir.path().join("absent")))["key"],
            Value::Null
        );
    }
}
