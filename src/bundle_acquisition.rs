//! Shared native-adapter bundle acquisition; listing never certifies a schema.
//!
//! M-FLUSSI-02 (decisions D-12, D-13, D-14): the catalog is the merge of the
//! external bundle selected by DET A.1 (levels 1–3) and the embedded
//! snapshots, keyed by flow **and** version. On the same key the external
//! entry wins; different versions of a flow coexist whatever their source.
//! Every entry keeps the source it was read from, so a run compiles its schema
//! and prepares its reference data from that one source: schemas, manifests
//! and reference data of different sources are never mixed.
use crate::*;
use std::{
    cmp::Ordering,
    collections::BTreeSet,
    error::Error,
    fs, io,
    path::{Path, PathBuf},
    sync::Arc,
};

type Failure = Box<dyn Error + Send + Sync>;

/// One acquired source: the whole external bundle or one embedded snapshot.
/// Its repository, reference preparer and audit always travel together.
pub struct BundleSource {
    repository: Arc<dyn SchemaRepository>,
    references: Arc<dyn ReferenceDataPreparer>,
    audit: BundleAudit,
    // Where the soft-budget preflight counts reference bytes: the same
    // selected source the preparer reads, never a directory guessed later.
    reference_root: Option<PathBuf>,
    #[cfg(feature = "embedded-bundle")]
    embedded: Option<EmbeddedBundle>,
}
impl BundleSource {
    /// Acquire an external pair. `manifest` is an explicit manifest path (CLI
    /// `--bundle-manifest`); without it only the implicit sibling manifest is
    /// read. Every listed schema is loaded through the integrity-checking
    /// repository before the source is accepted: an invalid source is an
    /// error, never a silent fallback to the embedded snapshot.
    pub fn external(
        schema: &Path,
        reference: &Path,
        manifest: Option<&Path>,
    ) -> Result<(Self, Vec<SchemaCatalogEntry>), Failure> {
        let manifest = external_bundle_manifest_path(manifest, schema, reference)?
            .map(|path| {
                fs::read(path)
                    .map_err(BundleError::Io)
                    .and_then(|bytes| BundleManifest::parse(&bytes))
            })
            .transpose()?;
        let filesystem = Arc::new(FileSystemSchemaRepository::new(schema.to_owned())?);
        let entries = filesystem.list_schemas()?;
        // A declared schema that is not there would let the embedded snapshot
        // answer for it: the source is broken, like one with an invalid schema.
        let listed = |file: &str| {
            entries.iter().any(|entry| {
                file == format!(
                    "schemas/{}/{}/flow.json",
                    entry.key.flow_id.0, entry.key.version.0
                )
            })
        };
        if let Some(file) = manifest.iter().flat_map(|m| m.files().keys()).find(|file| {
            file.starts_with("schemas/") && file.ends_with("/flow.json") && !listed(file)
        }) {
            return Err(BundleError::MissingFile(file.clone()).into());
        }
        let audit = BundleAudit::external(manifest.as_ref());
        let (repository, references): (Arc<dyn SchemaRepository>, Arc<dyn ReferenceDataPreparer>) =
            match manifest {
                Some(manifest) => (
                    Arc::new(ManifestSchemaRepository::new(
                        schema.to_owned(),
                        manifest.clone(),
                    )?),
                    Arc::new(ManifestReferenceDataPreparer::new(
                        reference.to_owned(),
                        manifest,
                    )?),
                ),
                None => (
                    filesystem,
                    Arc::new(FileSystemReferenceDataPreparer::new(reference.to_owned())?),
                ),
            };
        for entry in &entries {
            repository.load_raw(&entry.key)?;
        }
        Ok((
            Self {
                repository,
                references,
                audit,
                reference_root: Some(reference.to_owned()),
                #[cfg(feature = "embedded-bundle")]
                embedded: None,
            },
            entries,
        ))
    }
    #[cfg(feature = "embedded-bundle")]
    pub fn embedded(bundle: EmbeddedBundle) -> Result<(Self, Vec<SchemaCatalogEntry>), Failure> {
        let repository = Arc::new(EmbeddedSchemaRepository::new(bundle.clone())?);
        let entries = repository.list_schemas()?;
        Ok((
            Self {
                repository,
                references: Arc::new(EmbeddedReferenceDataPreparer::new(bundle.clone())),
                audit: BundleAudit::embedded(&bundle),
                reference_root: None,
                embedded: Some(bundle),
            },
            entries,
        ))
    }
    pub fn repository(&self) -> Arc<dyn SchemaRepository> {
        self.repository.clone()
    }
    pub fn references(&self) -> Arc<dyn ReferenceDataPreparer> {
        self.references.clone()
    }
    pub fn audit(&self) -> &BundleAudit {
        &self.audit
    }
    /// Reference source for `ValidationService::resource_preflight`, the same
    /// one this source's preparer reads. `None` only if no source is retained.
    pub fn resource_references(&self) -> Option<ResourceReferenceSource<'_>> {
        if let Some(root) = &self.reference_root {
            return Some(ResourceReferenceSource::Filesystem(root));
        }
        #[cfg(feature = "embedded-bundle")]
        if let Some(bundle) = &self.embedded {
            return Some(ResourceReferenceSource::Embedded(bundle));
        }
        None
    }
}

/// The merged catalog. `entries` and `sources` are parallel: `sources[i]` is
/// the source `entries[i]` was read from. Entries are sorted by flow, then by
/// version, newest first (D-13). Immutable once built: a refresh builds a new
/// catalog, so a run holding this one keeps its schema and reference data.
pub struct AnalysisBundle {
    entries: Vec<SchemaCatalogEntry>,
    sources: Vec<Arc<BundleSource>>,
}
impl AnalysisBundle {
    pub fn resolve(
        dirs: &BundleDirectories,
        env: &dyn BundleEnvironment,
        exe: &Path,
    ) -> Result<Self, Failure> {
        Self::from_selection(resolve_bundle_source(dirs, env, exe)?)
    }
    pub fn from_selection(source: BundleSelection) -> Result<Self, Failure> {
        Self::merge(source.external_roots(), None)
    }
    /// Merge the optional external pair (with an optional explicit manifest)
    /// with every embedded snapshot of this build. External first, so it wins
    /// on the same (flow, version).
    pub fn merge(
        external: Option<(&Path, &Path)>,
        manifest: Option<&Path>,
    ) -> Result<Self, Failure> {
        let mut acquired = Vec::new();
        if let Some((schema, reference)) = external {
            acquired.push(BundleSource::external(schema, reference, manifest)?);
        } else if manifest.is_some() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "--bundle-manifest richiede una cartella dati esterna",
            )
            .into());
        }
        #[cfg(feature = "embedded-bundle")]
        for bundle in EmbeddedBundle::all()? {
            acquired.push(BundleSource::embedded(bundle)?);
        }
        if acquired.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "l’origine dati scelta non è disponibile in questa versione dell’app",
            )
            .into());
        }
        Ok(Self::from_sources(acquired))
    }
    fn from_sources(acquired: Vec<(BundleSource, Vec<SchemaCatalogEntry>)>) -> Self {
        let mut seen = std::collections::HashSet::new();
        let mut merged = Vec::new();
        for (source, entries) in acquired {
            let source = Arc::new(source);
            for entry in entries {
                if seen.insert(entry.key.clone()) {
                    merged.push((entry, source.clone()));
                }
            }
        }
        merged.sort_by(|(a, _), (b, _)| {
            a.key
                .flow_id
                .0
                .cmp(&b.key.flow_id.0)
                .then_with(|| listing_order(&a.key.version.0, &b.key.version.0))
        });
        let (entries, sources) = merged.into_iter().unzip();
        Self { entries, sources }
    }
    /// The embedded snapshots only (tests and the embedded-only fallback).
    #[cfg(feature = "embedded-bundle")]
    pub fn builtin() -> Result<Self, Failure> {
        Self::merge(None, None)
    }
    pub fn entries(&self) -> &[SchemaCatalogEntry] {
        &self.entries
    }
    /// The source of `key`; `None` when the catalog has no such schema.
    pub fn source(&self, key: &SchemaKey) -> Option<&Arc<BundleSource>> {
        self.entries
            .iter()
            .position(|e| e.key == *key)
            .map(|index| &self.sources[index])
    }
    /// The source of the entry at `index` of `entries()`.
    pub fn source_at(&self, index: usize) -> Option<&Arc<BundleSource>> {
        self.sources.get(index)
    }
    pub fn flows(&self) -> Vec<String> {
        self.entries
            .iter()
            .map(|e| e.key.flow_id.0.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
    /// Versions of `flow`, newest first (D-13).
    pub fn versions(&self, flow: &str) -> Vec<String> {
        self.entries
            .iter()
            .filter(|e| e.key.flow_id.0 == flow)
            .map(|e| e.key.version.0.clone())
            .collect()
    }
    /// The version proposed by default for `flow` (D-12, D-13), whatever its
    /// source. `None` when no version follows the convention, or when the
    /// newest date carries two different labels: then the operator chooses.
    pub fn default_version(&self, flow: &str) -> Option<String> {
        default_version(self.versions(flow).iter().map(String::as_str)).map(str::to_owned)
    }
    pub fn traces(&self, key: &SchemaKey) -> Vec<String> {
        self.entries
            .iter()
            .find(|e| e.key == *key)
            .map(|e| e.traces.iter().map(|id| id.0.clone()).collect())
            .unwrap_or_default()
    }
}

/// `<normative date>.<label>.<n>` with the date `YYYY-MM` or `YYYY-MM-DD`,
/// a nonempty label and a decimal `n` (D-13). Anything else is `None`.
pub(crate) fn convention(version: &str) -> Option<((u16, u8, u8), &str, u64)> {
    let (date, rest) = version.split_once('.')?;
    let (label, n) = rest.rsplit_once('.')?;
    let digits = |s: &str, len: usize| -> Option<u16> {
        if s.len() == len && s.bytes().all(|b| b.is_ascii_digit()) {
            s.parse().ok()
        } else {
            None
        }
    };
    let parts = date.split('-').collect::<Vec<_>>();
    if !(2..=3).contains(&parts.len()) || label.is_empty() {
        return None;
    }
    let year = digits(parts[0], 4)?;
    let month = u8::try_from(digits(parts[1], 2)?).ok()?;
    let day = match parts.get(2) {
        Some(day) => u8::try_from(digits(day, 2)?).ok()?,
        None => 0,
    };
    // A date of the calendar, in a year that exists; a bare month stands for
    // its first day.
    let first = if parts.len() == 3 { day } else { 1 };
    if year == 0
        || chrono::NaiveDate::from_ymd_opt(year.into(), month.into(), first.into()).is_none()
    {
        return None;
    }
    if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(((year, month, day), label, n.parse().ok()?))
}

/// Listing order inside a flow (D-13): conventional versions first, newest
/// first (date, label, `n`); the others after them, in ascending order.
pub(crate) fn listing_order(a: &str, b: &str) -> Ordering {
    match (convention(a), convention(b)) {
        (Some(x), Some(y)) => y.cmp(&x).then_with(|| b.cmp(a)),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => a.cmp(b),
    }
}

fn default_version<'a>(versions: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let parsed = versions
        .filter_map(|v| convention(v).map(|c| (c, v)))
        .collect::<Vec<_>>();
    let newest = parsed.iter().map(|((date, _, _), _)| *date).max()?;
    let top = parsed
        .iter()
        .filter(|((date, _, _), _)| *date == newest)
        .collect::<Vec<_>>();
    let label = top.first()?.0.1;
    if top.iter().any(|((_, l, _), _)| *l != label) {
        return None;
    }
    top.iter().max_by_key(|((_, _, n), _)| *n).map(|(_, v)| *v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn convention_parses_both_date_forms_and_rejects_the_rest() {
        assert_eq!(
            convention("2024-06.runtime-candidate.1"),
            Some(((2024, 6, 0), "runtime-candidate", 1))
        );
        assert_eq!(
            convention("2026-04-20.cross-run-monthly.12"),
            Some(((2026, 4, 20), "cross-run-monthly", 12))
        );
        for bad in [
            "v1",
            "2024-13.x.1",
            "2024-06..1",
            "2024-06.x.",
            "2024-06.x.a",
            "24-06.x.1",
            "2024-06-01-02.x.1",
            "2024-6.x.1",
            "2024-06-00.x.1",
            "2025-02-30.x.1",
            "2025-02-29.x.1",
            "2025-04-31.x.1",
            "0000-06.x.1",
            "0000-06-01.x.1",
        ] {
            assert_eq!(convention(bad), None, "{bad}");
        }
    }

    /// T-UR-024: an impossible date is listed and never proposed.
    #[test]
    fn an_impossible_date_is_never_the_default() {
        let pick = |v: &[&'static str]| default_version(v.iter().copied());
        assert_eq!(
            pick(&["2025-02-28.a.1", "2025-02-30.a.1"]),
            Some("2025-02-28.a.1")
        );
        assert_eq!(
            pick(&["2024-02-29.a.1", "2024-02-28.a.1"]),
            Some("2024-02-29.a.1")
        );
        assert_eq!(pick(&["2025-02-30.a.1", "0000-01-01.a.1"]), None);
    }

    #[test]
    fn default_is_newest_date_then_highest_n() {
        let pick = |v: &[&'static str]| default_version(v.iter().copied());
        assert_eq!(
            pick(&["2024-06.a.1", "2024-06.a.2", "2023-01.a.9"]),
            Some("2024-06.a.2")
        );
        assert_eq!(
            pick(&["2026-04-20.x.1", "2026-04.x.7"]),
            Some("2026-04-20.x.1")
        );
        // Same newest date, different labels: the operator chooses.
        assert_eq!(
            pick(&["2026-04-20.cross-run.1", "2026-04-20.structural.2"]),
            None
        );
        // Out-of-convention versions are listed but never the default.
        assert_eq!(pick(&["v1", "v9"]), None);
        assert_eq!(pick(&["v9", "2020-01.a.1"]), Some("2020-01.a.1"));
    }

    #[test]
    fn listing_order_puts_newest_conventional_first() {
        let mut versions = vec![
            "v2",
            "v1",
            "2024-06.a.1",
            "2024-06.a.10",
            "2024-06.a.2",
            "2025-01.a.1",
        ];
        versions.sort_by(|a, b| listing_order(a, b));
        assert_eq!(
            versions,
            [
                "2025-01.a.1",
                "2024-06.a.10",
                "2024-06.a.2",
                "2024-06.a.1",
                "v1",
                "v2"
            ]
        );
    }
}
