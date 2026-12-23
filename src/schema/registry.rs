//! Exact-key loading and compilation for each resolution, without a cache.
use super::{
    SchemaCompilationError, SchemaCompiler,
    compiled::CompiledFlowSchema,
    raw::RawResolvedEncoding,
    repository::{SchemaLoadError, SchemaRepository},
};
use crate::domain::{FlowId, SchemaKey, SchemaVersion};
use std::{error::Error, fmt, sync::Arc};

/// Module-local technical failures; application maps these payloads to its run error.
#[derive(Debug)]
#[non_exhaustive]
pub enum SchemaResolutionError {
    Load(SchemaLoadError),
    Compilation(SchemaCompilationError),
    Canonical(crate::CanonicalSchemaError),
}
impl fmt::Display for SchemaResolutionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Load(error) => write!(f, "caricamento dello schema non riuscito: {error}"),
            Self::Compilation(error) => {
                write!(f, "compilazione dello schema non riuscita: {error}")
            }
            Self::Canonical(_) => f.write_str("calcolo dell’impronta dello schema non riuscito"),
        }
    }
}
impl Error for SchemaResolutionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(match self {
            Self::Load(error) => error,
            Self::Compilation(error) => error,
            Self::Canonical(error) => error,
        })
    }
}
impl From<SchemaLoadError> for SchemaResolutionError {
    fn from(error: SchemaLoadError) -> Self {
        Self::Load(error)
    }
}
impl From<SchemaCompilationError> for SchemaResolutionError {
    fn from(error: SchemaCompilationError) -> Self {
        Self::Compilation(error)
    }
}

/// Resolves and compiles afresh, with an explicit encoding selected by the caller.
/// Format support does not bypass the compiler's AST capability checks.
pub struct SchemaRegistry {
    repository: Arc<dyn SchemaRepository>,
    compiler: SchemaCompiler,
    encoding: RawResolvedEncoding,
}
impl SchemaRegistry {
    /// Resolve a declaration-only persistence plan by its exact flow/version.
    ///
    /// This deliberately returns no executable schema: a checked snapshot plan
    /// is not evidence that historical identity or temporal rules can execute.
    /// The compiler keeps rejecting unsupported declarations instead of dropping
    /// them. Each compatibility member is loaded by the same flow and its exact
    /// declared version, so a name alone cannot certify cross-version PK meaning.
    pub fn resolve_persistence_profile(
        &self,
        key: &SchemaKey,
    ) -> Result<crate::CompiledPersistenceProfile, SchemaResolutionError> {
        let mut raw = self.repository.load_raw(key)?;
        check_selected(&raw, key)?;
        raw.encoding.resolved = Some(self.encoding.clone());
        // Lint before following group references: malformed declarations must
        // fail before they can trigger any additional repository reads.
        let issues = crate::lint_raw_schema(&raw);
        if issues
            .iter()
            .any(|i| i.severity == crate::SchemaIssueSeverity::Error)
        {
            return Err(SchemaCompilationError { issues }.into());
        }
        let mut members = Vec::new();
        if let Some(policy) = &raw.persistence_policy
            && let super::raw::RawPersistenceVersionCompatibility::DeclaredGroup {
                schema_versions,
                ..
            } = &policy.version_compatibility
        {
            for version in schema_versions {
                if version == &raw.schema_version {
                    continue;
                }
                let member_key = SchemaKey {
                    flow_id: key.flow_id.clone(),
                    version: SchemaVersion(version.clone()),
                };
                let mut member = self.repository.load_raw(&member_key)?;
                check_selected(&member, &member_key)?;
                member.encoding.resolved = Some(self.encoding.clone());
                members.push(member);
            }
        }
        // One selected source supplies both the bindings and their fingerprint.
        // No second load can replace the schema between identity and compilation.
        Ok(self.compiler.compile_persistence_profile(&raw, &members)?)
    }

    /// Explicit audit resolution from the same source used for normal validation.
    /// Other group members are loaded by exact declared keys; no policy is stripped
    /// and the ordinary resolve path keeps rejecting unsupported history contexts.
    pub fn resolve_historical_audit(
        &self,
        key: &SchemaKey,
    ) -> Result<ResolvedHistoricalSchema, SchemaResolutionError> {
        self.resolve_historical_mode(key, false, false)
    }
    /// Resolve a complete snapshot profile through its explicit producer path.
    pub fn resolve_historical_snapshot(
        &self,
        key: &SchemaKey,
    ) -> Result<ResolvedHistoricalSchema, SchemaResolutionError> {
        self.resolve_historical_mode(key, true, false)
    }
    /// Select the declared normative producer without weakening audit-only API.
    pub fn resolve_historical_validation(
        &self,
        key: &SchemaKey,
    ) -> Result<ResolvedHistoricalSchema, SchemaResolutionError> {
        self.resolve_historical_mode(key, false, true)
    }
    fn resolve_historical_mode(
        &self,
        key: &SchemaKey,
        snapshot: bool,
        allow_cross_run: bool,
    ) -> Result<ResolvedHistoricalSchema, SchemaResolutionError> {
        let raw = self.repository.load_raw(key)?;
        self.compile_historical(raw, key, snapshot, allow_cross_run)
    }
    /// Compile one loaded snapshot through the historical producer path.
    fn compile_historical(
        &self,
        mut raw: super::raw::RawFlowSchema,
        key: &SchemaKey,
        snapshot: bool,
        allow_cross_run: bool,
    ) -> Result<ResolvedHistoricalSchema, SchemaResolutionError> {
        check_selected(&raw, key)?;
        let schema_hash =
            crate::schema_fingerprint(&raw).map_err(SchemaResolutionError::Canonical)?;
        raw.encoding.resolved = Some(self.encoding.clone());
        let issues = crate::lint_raw_schema(&raw);
        if issues
            .iter()
            .any(|i| i.severity == crate::SchemaIssueSeverity::Error)
        {
            return Err(SchemaCompilationError { issues }.into());
        }
        let mut members = Vec::new();
        if let Some(policy) = &raw.persistence_policy
            && let super::raw::RawPersistenceVersionCompatibility::DeclaredGroup {
                schema_versions,
                ..
            } = &policy.version_compatibility
        {
            for version in schema_versions {
                if version == &raw.schema_version {
                    continue;
                }
                let member_key = SchemaKey {
                    flow_id: key.flow_id.clone(),
                    version: SchemaVersion(version.clone()),
                };
                let mut member = self.repository.load_raw(&member_key)?;
                check_selected(&member, &member_key)?;
                member.encoding.resolved = Some(self.encoding.clone());
                members.push(member);
            }
        }
        let compiled = if snapshot {
            self.compiler.compile_historical_snapshot(raw, &members)?
        } else if allow_cross_run
            && raw
                .persistence_policy
                .as_ref()
                .is_some_and(|p| p.cross_run_validation.is_some())
        {
            self.compiler.compile_historical_cross_run(raw, &members)?
        } else {
            self.compiler.compile_historical_audit(raw, &members)?
        };
        let (schema, profile, definitions) = compiled.into_parts();
        if schema.key() != key
            || profile.schema_key() != key
            || profile.schema_hash() != &schema_hash
        {
            return Err(SchemaCompilationError {
                issues: vec![crate::SchemaIssue {
                    severity: crate::SchemaIssueSeverity::Error,
                    code: crate::SchemaIssueCode::InternalCompilerInvariant,
                    flow_id: Some(key.flow_id.clone()),
                    trace_id: None,
                    field_id: None,
                    message: "gli schemi compilati per lo storico non corrispondono all’origine"
                        .into(),
                    source_note: None,
                }],
            }
            .into());
        }
        Ok(ResolvedHistoricalSchema {
            resolved: ResolvedSchema {
                schema: Arc::new(schema),
                schema_hash,
                warnings: issues
                    .into_iter()
                    .filter(|i| i.severity == crate::SchemaIssueSeverity::Warning)
                    .collect(),
            },
            profile,
            definitions,
        })
    }
    /// Encoding is a runtime binding, never read from locale or inferred from data.
    /// This caller-supplied profile is authoritative for each resolution; repository
    /// values are raw configuration and do not select the run's encoding.
    pub fn new(
        repository: Arc<dyn SchemaRepository>,
        compiler: SchemaCompiler,
        encoding: RawResolvedEncoding,
    ) -> Self {
        Self {
            repository,
            compiler,
            encoding,
        }
    }

    pub fn resolve(
        &self,
        key: &SchemaKey,
    ) -> Result<Arc<CompiledFlowSchema>, SchemaResolutionError> {
        Ok(self.resolve_with_hash(key)?.schema)
    }

    /// Bind the actual compiled product to its canonical normative fingerprint.
    /// Both originate from one repository load, never a second file read.
    pub fn resolve_with_hash(
        &self,
        key: &SchemaKey,
    ) -> Result<ResolvedSchema, SchemaResolutionError> {
        let raw = self.repository.load_raw(key)?;
        self.compile_ordinary(raw, key)
    }
    /// Resolution for a LocalOnly run (M-FLUSSI-02, D-07). A schema the
    /// ordinary compiler accepts compiles exactly as `resolve_with_hash`. A
    /// historical profile (CAD, SIOC) compiles through the same historical
    /// producer path the historical engine uses (snapshot profile when it
    /// declares a snapshot, otherwise the validation path), from this single
    /// load. LocalOnly never reads history and skips every cross-record rule
    /// (counted as skipped), so no historical check is executed or claimed.
    /// Full stays on `resolve_with_hash`, which keeps rejecting historical
    /// profiles: Full for them belongs to the historical engine only.
    pub fn resolve_local_only(
        &self,
        key: &SchemaKey,
    ) -> Result<ResolvedSchema, SchemaResolutionError> {
        let raw = self.repository.load_raw(key)?;
        // The ordinary compiler already accepts namespace-only and read-only
        // temporal profiles; only what it refuses takes the historical path.
        match raw
            .persistence_policy
            .as_ref()
            .map(|p| p.snapshot.is_some())
        {
            Some(snapshot) if !SchemaCompiler::ordinary_policy(&raw) => {
                Ok(self.compile_historical(raw, key, snapshot, true)?.resolved)
            }
            _ => self.compile_ordinary(raw, key),
        }
    }
    fn compile_ordinary(
        &self,
        mut raw: super::raw::RawFlowSchema,
        key: &SchemaKey,
    ) -> Result<ResolvedSchema, SchemaResolutionError> {
        // Also enforce selection integrity for custom repository implementations.
        let found = SchemaKey {
            flow_id: FlowId(raw.flow_id.clone()),
            version: SchemaVersion(raw.schema_version.clone()),
        };
        if found != *key {
            return Err(SchemaLoadError::KeyMismatch {
                requested: key.clone(),
                found,
            }
            .into());
        }
        let schema_hash =
            crate::schema_fingerprint(&raw).map_err(SchemaResolutionError::Canonical)?;
        raw.encoding.resolved = Some(self.encoding.clone());
        // Preserve authoring warnings from this exact loaded snapshot; compiler
        // remains authoritative and failures carry its own issue sequence.
        let warnings = crate::lint_raw_schema(&raw)
            .into_iter()
            .filter(|issue| issue.severity == crate::SchemaIssueSeverity::Warning)
            .collect();
        Ok(ResolvedSchema {
            schema: Arc::new(self.compiler.compile(raw)?),
            schema_hash,
            warnings,
        })
    }
}

fn check_selected(raw: &super::raw::RawFlowSchema, key: &SchemaKey) -> Result<(), SchemaLoadError> {
    let found = SchemaKey {
        flow_id: FlowId(raw.flow_id.clone()),
        version: SchemaVersion(raw.schema_version.clone()),
    };
    if found == *key {
        Ok(())
    } else {
        Err(SchemaLoadError::KeyMismatch {
            requested: key.clone(),
            found,
        })
    }
}

/// An execution/profile/definition bundle whose source cannot be swapped after
/// resolution. Only historical application wiring consumes the executable schema.
pub struct ResolvedHistoricalSchema {
    resolved: ResolvedSchema,
    profile: crate::CompiledPersistenceProfile,
    definitions: Vec<crate::RecordByteProjectionDefinition>,
}
impl ResolvedHistoricalSchema {
    pub fn profile(&self) -> &crate::CompiledPersistenceProfile {
        &self.profile
    }
    pub fn schema_hash(&self) -> &crate::Sha256Digest {
        self.resolved.schema_hash()
    }
    pub fn record_projections(&self) -> &[crate::RecordByteProjectionDefinition] {
        &self.definitions
    }
    pub fn warnings(&self) -> &[crate::SchemaIssue] {
        self.resolved.warnings()
    }
    /// The executable schema of this resolution, read-only. A desktop adapter
    /// indexes the report of a snapshot run with it (details, guides,
    /// domains), as an ordinary run does with `ResolvedSchema::schema`
    /// (U-CAD-05). It grants no way to replace schema, hash or profile.
    pub fn schema(&self) -> &Arc<CompiledFlowSchema> {
        self.resolved.schema()
    }
    pub(crate) fn resolved(&self) -> &ResolvedSchema {
        &self.resolved
    }
}

/// Immutable pairing: callers cannot replace the compiled schema or its hash.
pub struct ResolvedSchema {
    schema: Arc<CompiledFlowSchema>,
    schema_hash: crate::Sha256Digest,
    warnings: Vec<crate::SchemaIssue>,
}
impl ResolvedSchema {
    pub fn schema(&self) -> &Arc<CompiledFlowSchema> {
        &self.schema
    }
    pub fn schema_hash(&self) -> &crate::Sha256Digest {
        &self.schema_hash
    }
    /// Successful compilation retains authoring diagnostics, never record errors.
    pub fn warnings(&self) -> &[crate::SchemaIssue] {
        &self.warnings
    }
}
