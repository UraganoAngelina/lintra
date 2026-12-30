//! Bundle identity and exact file hashes. No schema compilation or record rules.
use crate::schema::repository::validate_unique_json;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, fmt};

#[derive(Debug)]
#[non_exhaustive]
pub enum BundleError {
    Json(serde_json::Error),
    Io(std::io::Error),
    InvalidManifest(&'static str),
    UnsafePath(String),
    MissingFile(String),
    Integrity(String),
}
impl fmt::Display for BundleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(_) => {
                f.write_str("impossibile leggere i metadati o il contenuto della cartella dati")
            }
            Self::Json(_) => f.write_str("JSON del manifest dei dati non valido"),
            Self::InvalidManifest(reason) => write!(f, "manifest dei dati non valido: {reason}"),
            Self::UnsafePath(path) => write!(f, "percorso non sicuro nella cartella dati: {path}"),
            Self::MissingFile(path) => write!(f, "file assente dalla cartella dati scelta: {path}"),
            Self::Integrity(path) => {
                write!(f, "l’impronta SHA-256 del file non corrisponde: {path}")
            }
        }
    }
}
impl Error for BundleError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Json(e) => Some(e),
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BundleManifest {
    bundle_version: String,
    schema_format_version: u32,
    files: BTreeMap<String, String>,
}
impl BundleManifest {
    pub fn parse(bytes: &[u8]) -> Result<Self, BundleError> {
        validate_unique_json(bytes).map_err(BundleError::Json)?;
        // An object, as manifest.schema.json asks: serde would also read the
        // three values by position from an array.
        let object: serde_json::Map<String, serde_json::Value> =
            serde_json::from_slice(bytes).map_err(BundleError::Json)?;
        let value: Self = serde_json::from_value(object.into()).map_err(BundleError::Json)?;
        if value.bundle_version.is_empty() || value.files.is_empty() {
            return Err(BundleError::InvalidManifest(
                "servono la versione e l’elenco dei file",
            ));
        }
        // Every schema of the bundle must declare this same format (checked by
        // the repositories); the format itself must be one this engine compiles.
        if !crate::EngineCapabilities::current()
            .supported_schema_formats
            .contains(&crate::SchemaFormatVersion(value.schema_format_version))
        {
            return Err(BundleError::InvalidManifest(
                "formato dello schema non supportato",
            ));
        }
        for (path, hash) in &value.files {
            if !crate::reference_data::filesystem::portable_relative(path)
                || !(path.starts_with("schemas/") || path.starts_with("reference-data/"))
            {
                return Err(BundleError::UnsafePath(path.clone()));
            }
            if hash.len() != 64
                || !hash
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                return Err(BundleError::InvalidManifest(
                    "è richiesta un’impronta SHA-256 in minuscolo",
                ));
            }
        }
        Ok(value)
    }
    pub fn bundle_version(&self) -> &str {
        &self.bundle_version
    }
    pub fn schema_format_version(&self) -> u32 {
        self.schema_format_version
    }
    pub fn files(&self) -> &BTreeMap<String, String> {
        &self.files
    }
    pub fn verify_bytes(&self, path: &str, bytes: &[u8]) -> Result<(), BundleError> {
        let expected = self
            .files
            .get(path)
            .ok_or_else(|| BundleError::MissingFile(path.into()))?;
        let actual = Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        if &actual != expected {
            return Err(BundleError::Integrity(path.into()));
        }
        Ok(())
    }
}

#[cfg(feature = "embedded-bundle")]
#[derive(Debug)]
pub struct EmbeddedFile {
    pub path: &'static str,
    pub bytes: &'static [u8],
}
#[cfg(feature = "embedded-bundle")]
#[derive(Debug, Clone)]
pub struct EmbeddedBundle {
    manifest: std::sync::Arc<BundleManifest>,
    files: std::sync::Arc<BTreeMap<&'static str, &'static [u8]>>,
}
#[cfg(feature = "embedded-bundle")]
impl EmbeddedBundle {
    /// Hash every supplied payload, reject duplicates/missing/unlisted assets.
    /// Bytes remain borrowed from the executable; no temporary extraction.
    pub fn from_static(
        manifest: &[u8],
        files: &'static [EmbeddedFile],
    ) -> Result<Self, BundleError> {
        let manifest = BundleManifest::parse(manifest)?;
        let mut inventory = BTreeMap::new();
        for file in files {
            if inventory.insert(file.path, file.bytes).is_some() {
                return Err(BundleError::InvalidManifest(
                    "percorso incorporato duplicato",
                ));
            }
            manifest.verify_bytes(file.path, file.bytes)?;
        }
        for path in manifest.files.keys() {
            if !inventory.contains_key(path.as_str()) {
                return Err(BundleError::MissingFile(path.clone()));
            }
        }
        Ok(Self {
            manifest: std::sync::Arc::new(manifest),
            files: std::sync::Arc::new(inventory),
        })
    }
    /// Production snapshot: the operational CAD, COT, HOSPICE, SIAR and SIOC profiles with the CAD
    /// reference data (M-FLUSSI-02). Files listed in `bundles/embedded/MANIFEST.json`.
    pub fn builtin() -> Result<Self, BundleError> {
        static FILES: &[EmbeddedFile] = &[
            EmbeddedFile {
                path: "schemas/CAD/2024-06.runtime-candidate.1/flow.json",
                bytes: include_bytes!(
                    "../bundles/embedded/schemas/CAD/2024-06.runtime-candidate.1/flow.json"
                ),
            },
            EmbeddedFile {
                path: "schemas/CAD/2024-06.runtime-candidate.2/flow.json",
                bytes: include_bytes!(
                    "../bundles/embedded/schemas/CAD/2024-06.runtime-candidate.2/flow.json"
                ),
            },
            EmbeddedFile {
                path: "schemas/CAD/2026-11.runtime-candidate.1/flow.json",
                bytes: include_bytes!(
                    "../bundles/embedded/schemas/CAD/2026-11.runtime-candidate.1/flow.json"
                ),
            },
            EmbeddedFile {
                path: "schemas/COT/2026-11.runtime-candidate.1/flow.json",
                bytes: include_bytes!(
                    "../bundles/embedded/schemas/COT/2026-11.runtime-candidate.1/flow.json"
                ),
            },
            EmbeddedFile {
                path: "schemas/HOSPICE/2026-11.runtime-candidate.1/flow.json",
                bytes: include_bytes!(
                    "../bundles/embedded/schemas/HOSPICE/2026-11.runtime-candidate.1/flow.json"
                ),
            },
            EmbeddedFile {
                path: "schemas/SIAR/2026-11-03.runtime-candidate.1/flow.json",
                bytes: include_bytes!(
                    "../bundles/embedded/schemas/SIAR/2026-11-03.runtime-candidate.1/flow.json"
                ),
            },
            EmbeddedFile {
                path: "schemas/SIOC/2026-04-20.cross-run-monthly.1/flow.json",
                bytes: include_bytes!(
                    "../bundles/embedded/schemas/SIOC/2026-04-20.cross-run-monthly.1/flow.json"
                ),
            },
            EmbeddedFile {
                path: "schemas/SIOC/2026-11.runtime-candidate.1/flow.json",
                bytes: include_bytes!(
                    "../bundles/embedded/schemas/SIOC/2026-11.runtime-candidate.1/flow.json"
                ),
            },
            EmbeddedFile {
                path: "reference-data/data/cipi-membership.json",
                bytes: include_bytes!(
                    "../bundles/embedded/reference-data/data/cipi-membership.json"
                ),
            },
            EmbeddedFile {
                path: "reference-data/data/icd10-categories-membership.json",
                bytes: include_bytes!(
                    "../bundles/embedded/reference-data/data/icd10-categories-membership.json"
                ),
            },
            EmbeddedFile {
                path: "reference-data/data/icd10-membership.json",
                bytes: include_bytes!(
                    "../bundles/embedded/reference-data/data/icd10-membership.json"
                ),
            },
            EmbeddedFile {
                path: "reference-data/data/icd10-signs-membership.json",
                bytes: include_bytes!(
                    "../bundles/embedded/reference-data/data/icd10-signs-membership.json"
                ),
            },
            EmbeddedFile {
                path: "reference-data/data/icd9-membership.json",
                bytes: include_bytes!(
                    "../bundles/embedded/reference-data/data/icd9-membership.json"
                ),
            },
            EmbeddedFile {
                path: "reference-data/data/icpc-membership.json",
                bytes: include_bytes!(
                    "../bundles/embedded/reference-data/data/icpc-membership.json"
                ),
            },
            EmbeddedFile {
                path: "reference-data/data/prestations-membership.json",
                bytes: include_bytes!(
                    "../bundles/embedded/reference-data/data/prestations-membership.json"
                ),
            },
        ];
        Self::from_static(include_bytes!("../bundles/embedded/MANIFEST.json"), FILES)
    }
    /// Development snapshot SYNTHETIC/v1, compiled only with the test feature
    /// `synthetic-bundle`; never part of a release build (M-FLUSSI-02).
    #[cfg(feature = "synthetic-bundle")]
    pub fn synthetic() -> Result<Self, BundleError> {
        static FILES: &[EmbeddedFile] = &[
            EmbeddedFile {
                path: "schemas/SYNTHETIC/v1/flow.json",
                bytes: include_bytes!("../bundles/synthetic/schemas/SYNTHETIC/v1/flow.json"),
            },
            EmbeddedFile {
                path: "reference-data/example-codes.json",
                bytes: include_bytes!("../bundles/synthetic/reference-data/example-codes.json"),
            },
        ];
        Self::from_static(include_bytes!("../bundles/synthetic/MANIFEST.json"), FILES)
    }
    /// Every snapshot compiled into this build, production first.
    pub fn all() -> Result<Vec<Self>, BundleError> {
        #[cfg_attr(not(feature = "synthetic-bundle"), allow(unused_mut))]
        let mut bundles = vec![Self::builtin()?];
        #[cfg(feature = "synthetic-bundle")]
        bundles.push(Self::synthetic()?);
        Ok(bundles)
    }
    pub fn manifest(&self) -> &BundleManifest {
        &self.manifest
    }
    pub fn file(&self, path: &str) -> Option<&'static [u8]> {
        self.files.get(path).copied()
    }
}

/// Provenance supplied by the adapter that actually selected the bundle.
/// Private fields keep source/version/manifest status consistent. An absent
/// external version is serialized as null, never inferred from a schema or path.
#[derive(Debug, Clone, Serialize)]
pub struct BundleAudit {
    bundle_source: &'static str,
    bundle_version: Option<String>,
    bundle_manifest_status: &'static str,
}
impl BundleAudit {
    pub fn source(&self) -> &str {
        self.bundle_source
    }
    pub fn bundle_version(&self) -> Option<&str> {
        self.bundle_version.as_deref()
    }
    pub fn manifest_status(&self) -> &str {
        self.bundle_manifest_status
    }

    pub fn external(manifest: Option<&BundleManifest>) -> Self {
        Self {
            bundle_source: "external",
            bundle_version: manifest.map(|m| m.bundle_version().to_owned()),
            bundle_manifest_status: if manifest.is_some() {
                "present"
            } else {
                "absent"
            },
        }
    }
    #[cfg(feature = "embedded-bundle")]
    pub fn embedded(bundle: &EmbeddedBundle) -> Self {
        Self {
            bundle_source: "embedded",
            bundle_version: Some(bundle.manifest().bundle_version().to_owned()),
            bundle_manifest_status: "present",
        }
    }
}

/// Optional manifest guard for an explicitly configured filesystem schema root.
/// Reads once: exactly the bytes checked against the manifest are deserialized.
/// Canonical containment rejects symlink escape, without claiming protection
/// against hostile concurrent replacement of filesystem objects.
pub struct ManifestSchemaRepository {
    repository: crate::FileSystemSchemaRepository,
    manifest: BundleManifest,
}
impl ManifestSchemaRepository {
    pub fn new(
        root: std::path::PathBuf,
        manifest: BundleManifest,
    ) -> Result<Self, crate::SchemaLoadError> {
        Ok(Self {
            repository: crate::FileSystemSchemaRepository::new(root)?,
            manifest,
        })
    }
}
impl crate::SchemaRepository for ManifestSchemaRepository {
    fn load_raw(
        &self,
        key: &crate::SchemaKey,
    ) -> Result<crate::RawFlowSchema, crate::SchemaLoadError> {
        use crate::SchemaLoadError;
        let path = self.repository.schema_path(key)?;
        let file = format!("schemas/{}/{}/flow.json", key.flow_id.0, key.version.0);
        if crate::schema::repository::is_absent(self.repository.root(), &path)
            .map_err(|source| SchemaLoadError::Bundle(BundleError::Io(source)))?
        {
            // Not offered by this bundle, or offered and lost: only the first
            // lets another source answer.
            return Err(if self.manifest.files.contains_key(&file) {
                SchemaLoadError::Bundle(BundleError::MissingFile(file))
            } else {
                SchemaLoadError::NotFound { key: key.clone() }
            });
        }
        let acquire = || -> Result<Vec<u8>, BundleError> {
            let root = std::fs::canonicalize(self.repository.root()).map_err(BundleError::Io)?;
            let actual = std::fs::canonicalize(&path).map_err(BundleError::Io)?;
            if !actual.starts_with(&root) {
                return Err(BundleError::UnsafePath(path.display().to_string()));
            }
            let bytes =
                crate::schema::repository::read_regular(&actual).map_err(BundleError::Io)?;
            self.manifest.verify_bytes(&file, &bytes)?;
            Ok(bytes)
        };
        let bytes = acquire().map_err(SchemaLoadError::Bundle)?;
        let raw = crate::schema::repository::parse_raw_schema(&bytes, &path)?;
        if raw.schema_format_version != self.manifest.schema_format_version() {
            return Err(SchemaLoadError::Bundle(BundleError::InvalidManifest(
                "il formato dello schema è diverso da quello del manifest",
            )));
        }
        let found = crate::SchemaKey {
            flow_id: crate::FlowId(raw.flow_id.clone()),
            version: crate::SchemaVersion(raw.schema_version.clone()),
        };
        if found != *key {
            return Err(SchemaLoadError::KeyMismatch {
                requested: key.clone(),
                found,
            });
        }
        Ok(raw)
    }
}

/// Checks declaration metadata only, then delegates byte acquisition and trust
/// classification to the existing filesystem preparer. No global file scan,
/// digest override, dataset fallback or altered Strict/Continue behavior.
pub struct ManifestReferenceDataPreparer {
    preparer: crate::FileSystemReferenceDataPreparer,
    manifest: BundleManifest,
}
impl ManifestReferenceDataPreparer {
    pub fn new(
        root: std::path::PathBuf,
        manifest: BundleManifest,
    ) -> Result<Self, crate::FilesystemReferenceError> {
        Ok(Self {
            preparer: crate::FileSystemReferenceDataPreparer::new(root)?,
            manifest,
        })
    }
}
impl crate::ReferenceDataPreparer for ManifestReferenceDataPreparer {
    fn prepare(
        &self,
        dependencies: &[crate::ReferenceDependency],
        policy: crate::DatasetPreparationPolicy,
    ) -> Result<crate::PreparedReferenceEvidence, crate::ReferencePreparationError> {
        for dependency in dependencies {
            let path = format!("reference-data/{}", dependency.bundle_path);
            let digest = dependency
                .sha256
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>();
            if self.manifest.files().get(&path) != Some(&digest) {
                return Err(crate::ReferencePreparationError::Provider(Box::new(
                    BundleError::InvalidManifest(
                        "il percorso o l’impronta dei dati di riferimento è diverso da quello del manifest",
                    ),
                )));
            }
        }
        self.preparer.prepare(dependencies, policy)
    }
}

/// Real parent and name of a bundle root, so that every spelling of one folder
/// (relative, absolute, with dots) finds the same manifest. A link, or a root
/// that does not exist, keeps the place its own name has.
fn located_root(
    root: &std::path::Path,
) -> Result<Option<(std::path::PathBuf, std::ffi::OsString)>, std::io::Error> {
    let missing = |error: &std::io::Error| error.kind() == std::io::ErrorKind::NotFound;
    let path = match std::fs::symlink_metadata(root) {
        Ok(meta) if !meta.is_symlink() => std::fs::canonicalize(root)?,
        Err(error) if !missing(&error) => return Err(error),
        _ => {
            let (Some(parent), Some(name)) = (root.parent(), root.file_name()) else {
                return Ok(None);
            };
            let parent = if parent.as_os_str().is_empty() {
                std::path::Path::new(".")
            } else {
                parent
            };
            match std::fs::canonicalize(parent) {
                Ok(parent) => parent.join(name),
                Err(error) if missing(&error) => return Ok(None),
                Err(error) => return Err(error),
            }
        }
    };
    Ok(path
        .parent()
        .zip(path.file_name())
        .map(|(parent, name)| (parent.to_owned(), name.to_owned())))
}

/// Adapter manifest discovery shared by CLI/UI. No per-file fallback, symlink
/// acceptance or inference of a version from a directory. Absent implicit
/// metadata alone is optional; explicit/present invalid metadata is an error.
pub fn external_bundle_manifest_path(
    configured: Option<&std::path::Path>,
    schema: &std::path::Path,
    reference: &std::path::Path,
) -> Result<Option<std::path::PathBuf>, std::io::Error> {
    let explicit = configured.is_some();
    let candidate = if explicit {
        configured.map(std::path::Path::to_path_buf)
    } else {
        match (located_root(schema)?, located_root(reference)?) {
            (Some((parent, schema)), Some((other, reference)))
                if parent == other && schema == "schemas" && reference == "reference-data" =>
            {
                Some(parent.join("MANIFEST.json"))
            }
            _ => None,
        }
    };
    let Some(path) = candidate else {
        return Ok(None);
    };
    let metadata = match std::fs::symlink_metadata(&path) {
        Ok(value) => value,
        Err(error) if !explicit && error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "il manifest dei dati deve essere un file regolare, non un collegamento",
        ));
    }
    Ok(Some(std::fs::canonicalize(path)?))
}
