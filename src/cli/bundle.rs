//! Adapter composition: per-key merge of the external bundle and the embedded
//! snapshots (M-FLUSSI-02). No file-level mixing inside one source.
use super::{args::ValidateArgs, paths::BundleSource};
use lintra::*;
#[cfg(feature = "embedded-bundle")]
use std::io;
use std::{error::Error, fs, path::PathBuf, sync::Arc};
type Failure = Box<dyn Error>;

/// Returns the actual service and audit plus filesystem inputs to protect.
/// Embedded has no fictitious filesystem roots or temporary extraction.
pub(super) struct SelectedBundle {
    pub service: ValidationService,
    pub audit: BundleAudit,
    pub roots: Vec<PathBuf>,
    pub manifest_path: Option<PathBuf>,
    /// The files under `roots` that answer the key: its schema and the
    /// reference data the schema declares. Empty for an embedded snapshot.
    pub data_files: Vec<PathBuf>,
    /// The embedded snapshot that answered the key, for the resource preflight.
    /// `None` when the external bundle answered.
    #[cfg(feature = "embedded-bundle")]
    pub embedded: Option<EmbeddedBundle>,
    #[cfg(not(feature = "embedded-bundle"))]
    pub embedded: Option<std::convert::Infallible>,
}

/// Only the standard sibling pair admits implicit manifest metadata. Explicit
/// paths remain valid for roots with unrelated parents. Missing implicit metadata
/// means absent; malformed/unreadable/present symlinks never mean absent.
fn manifest_path(
    args: &ValidateArgs,
    schema: &std::path::Path,
    reference: &std::path::Path,
) -> Result<Option<PathBuf>, Failure> {
    external_bundle_manifest_path(args.bundle_manifest.as_deref(), schema, reference)
        .map_err(Into::into)
}

// Without embedded-bundle the selection has only the External variant.
#[cfg_attr(not(feature = "embedded-bundle"), allow(irrefutable_let_patterns))]
pub(super) fn compose(
    args: &ValidateArgs,
    source: BundleSource,
) -> Result<SelectedBundle, Failure> {
    let registry = |repository: Arc<dyn SchemaRepository>| {
        SchemaRegistry::new(repository, SchemaCompiler, args.encoding.clone())
    };
    // Per-key merge (M-FLUSSI-02, D-12): the external bundle wins when it has
    // this exact flow and version. Only a clean NotFound lets the embedded
    // snapshot answer; a broken manifest, an unreadable or invalid schema of
    // the external bundle is an error, never a fallback.
    if let BundleSource::External {
        schema_root,
        reference_data_root,
    } = &source
    {
        let path = manifest_path(args, schema_root, reference_data_root)?;
        let manifest = path
            .as_ref()
            .map(|p| -> Result<_, Failure> { Ok(BundleManifest::parse(&fs::read(p)?)?) })
            .transpose()?;
        let audit = BundleAudit::external(manifest.as_ref());
        let (repository, references): (Arc<dyn SchemaRepository>, Arc<dyn ReferenceDataPreparer>) =
            match manifest {
                None => (
                    Arc::new(FileSystemSchemaRepository::new(schema_root.clone())?),
                    Arc::new(FileSystemReferenceDataPreparer::new(
                        reference_data_root.clone(),
                    )?),
                ),
                Some(manifest) => (
                    Arc::new(ManifestSchemaRepository::new(
                        schema_root.clone(),
                        manifest.clone(),
                    )?),
                    Arc::new(ManifestReferenceDataPreparer::new(
                        reference_data_root.clone(),
                        manifest,
                    )?),
                ),
            };
        let loaded = repository.load_raw(&args.request.schema_key);
        let absent = matches!(loaded, Err(SchemaLoadError::NotFound { .. }));
        #[cfg(feature = "embedded-bundle")]
        if absent && let Some(selected) = embedded(args, &registry)? {
            return Ok(SelectedBundle {
                roots: vec![schema_root.clone(), reference_data_root.clone()],
                manifest_path: path,
                ..selected
            });
        }
        #[cfg(not(feature = "embedded-bundle"))]
        let _ = absent;
        // A schema that does not load, or compile, fails the run by itself.
        let mut data_files = Vec::new();
        if let Ok(raw) = loaded {
            data_files.push(
                FileSystemSchemaRepository::new(schema_root.clone())?
                    .schema_path(&args.request.schema_key)?,
            );
            data_files.extend(
                compile_reference_dependencies(&raw.reference_data)
                    .unwrap_or_default()
                    .iter()
                    .map(|data| reference_data_root.join(data.bundle_path.as_ref())),
            );
        }
        let service = ValidationService::new(Arc::new(registry(repository)))
            .with_reference_data(references, args.reference_policy);
        return Ok(SelectedBundle {
            service,
            audit,
            roots: vec![schema_root.clone(), reference_data_root.clone()],
            manifest_path: path,
            data_files,
            embedded: None,
        });
    }
    #[cfg(feature = "embedded-bundle")]
    {
        // An explicit external manifest cannot describe a different snapshot.
        if args.bundle_manifest.is_some() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "--bundle-manifest requires an external bundle",
            )
            .into());
        }
        match embedded(args, &registry)? {
            Some(selected) => Ok(selected),
            // No snapshot has the key: the production snapshot reports NotFound.
            None => Ok(from_snapshot(args, &registry, EmbeddedBundle::builtin()?)?),
        }
    }
    #[cfg(not(feature = "embedded-bundle"))]
    unreachable!("without embedded-bundle the resolver returns only external sources")
}

/// The embedded snapshot holding the requested key, if any.
#[cfg(feature = "embedded-bundle")]
fn embedded(
    args: &ValidateArgs,
    registry: &dyn Fn(Arc<dyn SchemaRepository>) -> SchemaRegistry,
) -> Result<Option<SelectedBundle>, Failure> {
    for bundle in EmbeddedBundle::all()? {
        let repository = EmbeddedSchemaRepository::new(bundle.clone())?;
        if repository.load_raw(&args.request.schema_key).is_ok() {
            return Ok(Some(from_snapshot(args, registry, bundle)?));
        }
    }
    Ok(None)
}

#[cfg(feature = "embedded-bundle")]
fn from_snapshot(
    args: &ValidateArgs,
    registry: &dyn Fn(Arc<dyn SchemaRepository>) -> SchemaRegistry,
    bundle: EmbeddedBundle,
) -> Result<SelectedBundle, Failure> {
    let audit = BundleAudit::embedded(&bundle);
    let repository = Arc::new(EmbeddedSchemaRepository::new(bundle.clone())?);
    let service = ValidationService::new(Arc::new(registry(repository))).with_reference_data(
        Arc::new(EmbeddedReferenceDataPreparer::new(bundle.clone())),
        args.reference_policy,
    );
    Ok(SelectedBundle {
        service,
        audit,
        roots: vec![],
        manifest_path: None,
        data_files: vec![],
        embedded: Some(bundle),
    })
}
