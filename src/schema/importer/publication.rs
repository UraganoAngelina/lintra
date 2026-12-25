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
    // The pair must be one the ordinary use of the new version can select.
    crate::bundle_resolution::external_pair(schemas, references)?;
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

/// An installed program keeps its own folder closed to imports, whatever the
/// rights of who runs it. A program placed in an ordinary folder has no such
/// folder: the pair beside it is a catalog like any other (D-14).
fn installed(program: &Path) -> bool {
    program.join("uninstall.exe").is_file()
        || ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"]
            .iter()
            .filter_map(std::env::var_os)
            .filter_map(|folder| fs::canonicalize(folder).ok())
            .any(|folder| program.starts_with(folder))
}

/// Names already used in the folder of `flow`, also by what the catalog does
/// not list: `publish` never adopts them, so the version must avoid them.
/// Lowercase like the generated versions, for file systems that ignore case.
fn occupied(root: &Path, flow: &str) -> io::Result<Vec<String>> {
    let folder = root.join(flow);
    if !crate::schema::repository::portable_component(flow) || !folder.is_dir() {
        return Ok(vec![]); // refused with its own message by compile or publish
    }
    fs::read_dir(folder)?
        .map(|entry| Ok(entry?.file_name().to_string_lossy().to_lowercase()))
        .collect()
}

/// The temporary file goes away before an error is returned, so the caller can
/// remove the folder it created.
fn write_new(destination: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut pending = tempfile::NamedTempFile::new_in(destination)?;
    pending.write_all(bytes)?;
    pending.flush()?;
    pending.as_file().sync_all()?;
    pending
        .persist_noclobber(destination.join("flow.json"))
        .map_err(|error| error.error)?;
    Ok(())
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
            && installed(parent)
        {
            return Err(
                "La cartella degli schemi deve essere esterna alla cartella del programma.".into(),
            );
        }
        let previous = versions(schemas, references, flow)?;
        let mut taken = previous.clone();
        taken.extend(occupied(&root, flow)?);
        let schema = self.compile(flow, date, &taken, choices)?;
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
        let result = write_new(&destination, &self.bytes);
        if result.is_err() {
            let _ = fs::remove_dir(&destination);
        }
        Ok(result?)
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
    if error.is::<crate::BundleResolveError>() {
        return "La cartella degli schemi o quella dei dati di riferimento non esiste o non è una cartella.".into();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_write_leaves_no_temporary_file_while_its_error_is_held() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("flow.json"), b"keep").unwrap();
        let error = write_new(dir.path(), b"new").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        let left: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(left, ["flow.json"]);
        assert_eq!(fs::read(dir.path().join("flow.json")).unwrap(), b"keep");
    }
}
