//! A preview owns the compiled bytes and destination. The renderer cannot
//! change either at confirmation time. D-19 always adds a free version.
use super::{ImportError, StructuralWorkbook};
use crate::{AnalysisBundle, RawFlowSchema, canonical_schema_bytes, external_bundle_manifest_path};
use std::{
    collections::BTreeMap,
    error::Error,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

type Failure = Box<dyn Error + Send + Sync>;

pub struct StructuralPlan {
    roots: (PathBuf, PathBuf),
    root: PathBuf,
    previous: Vec<String>,
    schema: RawFlowSchema,
    bytes: Vec<u8>,
}

fn versions(schemas: &Path, references: &Path, flow: &str) -> Result<Vec<String>, Failure> {
    // A manifest-bound bundle cannot acquire an unlisted file. Never edit
    // the manifest or silently choose a different external source.
    if external_bundle_manifest_path(None, schemas, references)?.is_some() {
        return Err("Il catalogo è vincolato a un manifest e non accetta import diretti.".into());
    }
    #[cfg_attr(feature = "embedded-bundle", allow(unused_mut))]
    let mut found = AnalysisBundle::merge(Some((schemas, references)), None)?.versions(flow);
    #[cfg(not(feature = "embedded-bundle"))]
    for version in builtin_versions(flow)? {
        if !found.contains(&version) {
            found.push(version);
        }
    }
    Ok(found)
}

/// Versions of `flow` in the built-in catalog, read from its manifest alone.
/// A build without `embedded-bundle` cannot open them, but the desktop app and
/// the released CLI do, so the import counts them as existing and asks for
/// the same confirmation (M-FLUSSI-07, minor finding of M-FLUSSI-04).
#[cfg(not(feature = "embedded-bundle"))]
fn builtin_versions(flow: &str) -> Result<Vec<String>, Failure> {
    let manifest =
        crate::BundleManifest::parse(include_bytes!("../../../bundles/embedded/MANIFEST.json"))?;
    Ok(manifest
        .files()
        .keys()
        .filter_map(|path| {
            let rest = path.strip_prefix("schemas/")?.strip_suffix("/flow.json")?;
            let (id, version) = rest.split_once('/')?;
            (id == flow && !version.contains('/')).then(|| version.to_owned())
        })
        .collect())
}

impl StructuralWorkbook {
    pub fn prepare(
        &self,
        schemas: &Path,
        references: &Path,
        flow: &str,
        date: &str,
        choices: &BTreeMap<u32, String>,
    ) -> Result<StructuralPlan, Failure> {
        let root = fs::canonicalize(schemas)?;
        if let Some(parent) = std::env::current_exe()?.canonicalize()?.parent()
            && root.starts_with(parent)
        {
            return Err(
                "La cartella degli schemi deve essere esterna alla cartella del programma.".into(),
            );
        }
        let previous = versions(schemas, references, flow)?;
        let schema = self.compile(flow, date, &previous, choices)?;
        let bytes = canonical_schema_bytes(&schema)?;
        Ok(StructuralPlan {
            roots: (schemas.to_owned(), references.to_owned()),
            root,
            previous,
            schema,
            bytes,
        })
    }
}

impl StructuralPlan {
    pub fn schema(&self) -> &RawFlowSchema {
        &self.schema
    }
    pub fn existing(&self) -> &[String] {
        &self.previous
    }

    /// Re-read the catalog before touching the destination. Two writers
    /// racing after this check still cannot replace each other's flow.json.
    pub fn publish(self, confirm_existing: bool) -> Result<(), Failure> {
        if !self.previous.is_empty() && !confirm_existing {
            return Err("Il flusso esiste già. Conferma l’aggiunta della nuova versione.".into());
        }
        let (schemas, references) = &self.roots;
        let flow = &self.schema.flow_id;
        if versions(schemas, references, flow)? != self.previous {
            return Err("Il catalogo è cambiato. Ripeti l’anteprima.".into());
        }
        let root = fs::canonicalize(schemas)?;
        if root != self.root {
            return Err("La cartella degli schemi è cambiata. Ripeti l’anteprima.".into());
        }
        let folder = root.join(flow);
        match fs::create_dir(&folder) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                // Windows may resolve a differently cased flow name. Such a
                // directory would fail the repository's exact key check.
                let mut exact = false;
                for child in fs::read_dir(&root)? {
                    if child?.file_name() == flow.as_str() {
                        exact = true;
                        break;
                    }
                }
                if !fs::symlink_metadata(&folder)?.is_dir() || !exact {
                    return Err("Cartella del flusso non compatibile.".into());
                }
            }
            Err(e) => return Err(e.into()),
        }
        let destination = folder.join(&self.schema.schema_version);
        // An existing directory without flow.json may contain unrelated
        // files. Never adopt it. Only remove our own empty directory on error.
        fs::create_dir(&destination)?;
        let write = || -> Result<(), Failure> {
            let mut pending = tempfile::NamedTempFile::new_in(&destination)?;
            pending.write_all(&self.bytes)?;
            pending.flush()?;
            pending.as_file().sync_all()?;
            pending.persist_noclobber(destination.join("flow.json"))?;
            Ok(())
        };
        let result = write();
        if result.is_err() {
            let _ = fs::remove_dir(&destination);
        }
        result
    }
}

/// Untrusted filesystem errors can carry absolute paths. Only expose
/// workbook coordinates and controlled messages, never the source path.
pub fn structural_import_error(error: &(dyn Error + 'static)) -> String {
    if let Some(e) = error.downcast_ref::<ImportError>() {
        if let ImportError::Cell {
            sheet,
            row,
            column,
            reason,
        } = e
        {
            let reason = match *reason {
                "formula in a text cell" => "formula non ammessa in una cella di testo",
                "expected original text, not a numeric or converted value" => {
                    "è richiesto un valore testuale"
                }
                "required text is missing" => "testo obbligatorio mancante",
                other => other,
            };
            return format!("Foglio «{sheet}», riga {row}, colonna {column}. {reason}.");
        }
        if matches!(e, ImportError::MacroWorkbook) {
            return "Il file contiene macro. Scegli un file XLSX senza macro.".into();
        }
        return "Impossibile leggere il file XLSX. Controlla i permessi.".into();
    }
    if let Some(io) = error.downcast_ref::<std::io::Error>() {
        return match io.kind() {
            std::io::ErrorKind::PermissionDenied => {
                "La cartella degli schemi non è scrivibile. Controlla i permessi."
            }
            std::io::ErrorKind::AlreadyExists => "Versione già presente. Ripeti l’anteprima.",
            _ => "Errore di lettura o scrittura nella cartella degli schemi.",
        }
        .into();
    }
    "Import non riuscito. Controlla il catalogo esterno e i permessi. I cataloghi con manifest non accettano import.".into()
}
