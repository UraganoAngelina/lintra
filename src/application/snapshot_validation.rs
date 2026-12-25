//! Explicit executable snapshot workflow. The ordinary audit/CLI paths retain
//! their original scope; this path uses the same input/run and approval ports.
use super::*;
use crate::application::history_existence::HistoryCollectorSetup;
use crate::application::history_existence::{
    HistoricalOriginAttestation, HistoryCollector, MissingHistoricalOrigin,
};
use sha2::{Digest, Sha256};

pub struct HistoricalSnapshotValidationRequest {
    pub validation: HistoricalValidationRequest,
    pub proceed_consent: Option<MissingTraceProceedConsent>,
    pub origins: Vec<HistoricalOriginAttestation>,
}
/// Origin information to present in the actual approval review. Entity and row
/// values remain protected; the user sees the source/responsibility they attest.
#[derive(Debug, Clone, serde::Serialize)]
pub struct HistoricalOriginReview {
    pub predicate: Sha256Digest,
    pub entity: Fingerprint,
    pub year: u16,
    pub quarter: u8,
    pub evidence_sha256: Sha256Digest,
    pub reference: String,
    pub responsible: String,
    pub recorded_at: String,
}

/// Result of [`HistoricalValidationService::preflight_snapshot`]: the history
/// line a snapshot run with these parameters would extend in this archive.
/// `base_generation` is `None` when the namespace has never been written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct HistoricalSnapshotPreflight {
    pub base_generation: Option<SnapshotRevision>,
    pub year: u16,
    pub quarter: u8,
}

/// Result of [`HistoricalValidationService::history_namespace`]: one history
/// line of this archive, bound for a read-only consultation (U-CAD-07).
/// `generation` is the line's current revision when it was bound (`None`:
/// never written); a later read must observe it again.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct HistoricalNamespaceRead {
    pub profile: CompiledPersistenceProfile,
    pub namespace: PersistenceNamespace,
    pub generation: Option<SnapshotRevision>,
}

impl<'repo> HistoricalValidationService<'_, 'repo> {
    /// Read-only binding of one history line for consultation (U-CAD-07):
    /// historical resolution and profile policy as a snapshot run or, for a
    /// profile declaring cross-run validation (SIOC, U-NORM-04), as a
    /// cross-run run; the namespace from exactly its declared namespace
    /// parameters (no period, no submission), and the archive's protection
    /// audit against the configured key. Nothing is written and no snapshot
    /// is loaded.
    pub fn history_namespace(
        &self,
        schema_key: &SchemaKey,
        parameters: &BTreeMap<String, NamespaceValue>,
    ) -> Result<HistoricalNamespaceRead, HistoricalValidationError> {
        use HistoricalValidationError as E;
        let registry = &self.validation.schema_registry;
        let resolved = registry
            .resolve_historical_snapshot(schema_key)
            .or_else(|snapshot| {
                registry
                    .resolve_historical_validation(schema_key)
                    .ok()
                    .filter(|r| {
                        r.profile()
                            .policy()
                            .is_some_and(|p| p.cross_run_validation.is_some())
                    })
                    .ok_or(snapshot)
            })
            .map_err(E::Resolution)?;
        let profile = resolved.profile();
        if profile.policy().is_none_or(|p| {
            p.cross_run_audit.is_empty() && p.history_identity_invariants.is_empty()
        }) {
            return Err(E::InvalidRequest);
        }
        let namespace = crate::application::session::bind_history_namespace(profile, parameters)
            .map_err(approval_error)?;
        self.protector
            .verify_audit(&self.repository.load_protection_audit()?)
            .map_err(E::Protection)?;
        Ok(HistoricalNamespaceRead {
            generation: self.repository.current_generation(&namespace)?,
            profile: profile.clone(),
            namespace,
        })
    }

    /// Read-only preflight of archive, key and namespace for a snapshot run.
    /// It runs exactly the checks `validate_snapshot` runs before reading any
    /// input, through the same code: historical resolution, profile policy,
    /// namespace and period binding of the typed parameters, the archive's
    /// protection audit against the configured key, current generation. No
    /// input, consent, origin, session or write; the base generation can
    /// still change before a later run, which observes it again.
    pub fn preflight_snapshot(
        &self,
        schema_key: &SchemaKey,
        parameters: &BTreeMap<String, NamespaceValue>,
        submission_id: &str,
    ) -> Result<HistoricalSnapshotPreflight, HistoricalValidationError> {
        let (_, namespace, period) =
            self.snapshot_context(schema_key, parameters, submission_id)?;
        self.protector
            .verify_audit(&self.repository.load_protection_audit()?)
            .map_err(HistoricalValidationError::Protection)?;
        Ok(HistoricalSnapshotPreflight {
            base_generation: self.repository.current_generation(&namespace)?,
            year: period.year,
            quarter: period.quarter,
        })
    }

    /// Shared by preflight and run so the two can never bind differently.
    fn snapshot_context(
        &self,
        schema_key: &SchemaKey,
        parameters: &BTreeMap<String, NamespaceValue>,
        submission_id: &str,
    ) -> Result<
        (
            ResolvedHistoricalSchema,
            PersistenceNamespace,
            crate::persistence::history::HistoryPeriod,
        ),
        HistoricalValidationError,
    > {
        use HistoricalValidationError as E;
        if submission_id.trim().is_empty() || submission_id.trim() != submission_id {
            return Err(E::InvalidRequest);
        }
        let resolved = self
            .validation
            .schema_registry
            .resolve_historical_snapshot(schema_key)
            .map_err(E::Resolution)?;
        let profile = resolved.profile();
        if profile.policy().is_none_or(|p| {
            p.cross_run_audit.is_empty() && p.history_identity_invariants.is_empty()
        }) {
            return Err(E::InvalidRequest);
        }
        let (namespace, period) =
            crate::application::session::bind_snapshot_context(profile, parameters, submission_id)
                .map_err(approval_error)?;
        Ok((resolved, namespace, period))
    }

    pub fn validate_snapshot(
        &self,
        request: HistoricalSnapshotValidationRequest,
        sink: &mut dyn ValidationSink,
        audit_sink: &mut dyn HistoricalAuditSink,
        progress: &mut dyn ProgressObserver,
        cancellation: &CancellationToken,
    ) -> Result<HistoricalValidationOutcome<'repo>, HistoricalValidationError> {
        self.validate_snapshot_with_missing_origins(
            request,
            sink,
            audit_sink,
            progress,
            cancellation,
            &mut Vec::new(),
        )
    }

    /// [`Self::validate_snapshot`] that also fills `missing` with the source
    /// entities left Unknown for lack of any C1 origin, once the input has
    /// been evaluated, whatever the outcome (U-CAD-04). The list is a
    /// by-product of this same run: it adds no evaluation and changes no
    /// outcome. A later run with attestations built by
    /// [`MissingHistoricalOrigin::attest`] evaluates them as usual.
    pub fn validate_snapshot_with_missing_origins(
        &self,
        request: HistoricalSnapshotValidationRequest,
        sink: &mut dyn ValidationSink,
        audit_sink: &mut dyn HistoricalAuditSink,
        progress: &mut dyn ProgressObserver,
        cancellation: &CancellationToken,
        missing: &mut Vec<MissingHistoricalOrigin>,
    ) -> Result<HistoricalValidationOutcome<'repo>, HistoricalValidationError> {
        use HistoricalValidationError as E;
        missing.clear();
        checkpoint(cancellation)?;
        let HistoricalSnapshotValidationRequest {
            validation: request,
            proceed_consent,
            origins,
        } = request;
        if request.validation.mode != ValidationMode::Full
            || !matches!(request.validation.scope, ValidationScope::Flow(_))
        {
            return Err(E::InvalidRequest);
        }
        let (resolved, namespace, period) = self.snapshot_context(
            &request.validation.schema_key,
            &request.parameters,
            &request.submission_id,
        )?;
        let profile = resolved.profile();
        let schema = resolved.resolved().schema();
        let ValidationScope::Flow(input) = &request.validation.scope else {
            return Err(E::InvalidRequest);
        };
        let mut absent = profile
            .trace_ids()
            .iter()
            .filter(|id| !input.traces.iter().any(|t| &t.trace_id == *id))
            .cloned()
            .collect::<Vec<_>>();
        absent.sort_by(|a, b| a.0.cmp(&b.0));
        match (&proceed_consent, absent.is_empty()) {
            (None, false) => {
                return Err(E::Approval(SessionApprovalError::Rejected(
                    SessionRejection::MissingProceedConsent,
                )));
            }
            (Some(consent), _) if consent.traces() != absent => {
                return Err(E::Approval(SessionApprovalError::InvalidBinding));
            }
            _ => {}
        }
        let mut collector = HistoryCollector::new(
            HistoryCollectorSetup {
                schema,
                profile,
                namespace: namespace.clone(),
                period,
                repository: self.repository,
                protector: self.protector,
                cancellation,
            },
            origins,
            &request.submission_id,
        )?;
        let parameters = request
            .parameters
            .iter()
            .map(|(id, value)| {
                (
                    id.clone(),
                    match value {
                        NamespaceValue::String(v) => v.clone(),
                        NamespaceValue::Integer(v) => v.to_string(),
                    },
                )
            })
            .collect();
        let mut deferred = DeferredSink(sink);
        let mut deferred_progress = |event| {
            if event != ProgressEvent::RunCompleted {
                progress.on_event(event);
            }
        };
        let outcome = self
            .validation
            .validate_resolved_with_parameters(
                request.validation,
                parameters,
                FullServicePorts {
                    sink: &mut deferred,
                    progress: &mut deferred_progress,
                    cancellation,
                    started_at: self.validation.clock.now(),
                    resolved: resolved.resolved(),
                    record_observer: Some(&mut collector),
                },
            )
            .map_err(E::Validation)?;
        *missing = collector.missing_origins().map_err(E::Persistence)?;
        // Unknown/skipped rules never acquire an approval capability, even with
        // PROCEED. Missing trace consent cannot manufacture historical coverage.
        if outcome.status != RunStatus::CompletedValid
            || outcome
                .summary
                .full_validation
                .as_ref()
                .is_none_or(|f| f.has_non_definitive_evaluations())
            || outcome
                .summary
                .reference_validation
                .as_ref()
                .is_some_and(|r| r.completeness != ValidationCompleteness::Complete)
        {
            sink.on_summary(&outcome.summary).map_err(E::Report)?;
            progress.on_event(ProgressEvent::RunCompleted);
            return Ok(HistoricalValidationOutcome::ValidationOnly(Box::new(
                outcome,
            )));
        }
        checkpoint(cancellation)?;
        let summary = &outcome.summary;
        let full = summary.full_validation.as_ref().ok_or(E::InvalidRequest)?;
        let traces = profile
            .trace_ids()
            .iter()
            .map(|id| {
                let Some(input) = summary.inputs.iter().find(|i| &i.trace_id == id) else {
                    return Ok(SubmissionTrace {
                        trace_id: id.clone(),
                        presence: TracePresence::Absent,
                        input_sha256: None,
                    });
                };
                let InputAuditCompletion::Complete { sha256 } = &input.completion else {
                    return Err(E::InvalidRequest);
                };
                let trace = full
                    .traces
                    .iter()
                    .find(|t| &t.trace_id == id)
                    .ok_or(E::InvalidRequest)?;
                Ok(SubmissionTrace {
                    trace_id: id.clone(),
                    presence: TracePresence::Present {
                        record_count: trace.records_processed,
                    },
                    input_sha256: Some(sha256.clone()),
                })
            })
            .collect::<Result<Vec<_>, E>>()?;
        let parts = SourceSubmissionParts {
            namespace,
            submission_id: request.submission_id,
            schema_key: profile.schema_key().clone(),
            schema_hash: profile.schema_hash().clone(),
            period: None,
            created_at: source_time(summary.started_at)
                .ok_or(E::Report(ReportError::InvalidTimestamp))?,
            validator_version: summary.validator_version.clone(),
            validation_mode: summary.validation_mode,
            validation_status: summary.run_status,
            reference_data_versions: summary
                .reference_data_versions
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
            traces,
            fingerprint: self
                .protector
                .draft_fingerprint(profile.schema_hash())
                .map_err(E::Protection)?,
            state: SessionState::Draft,
        };
        let draft = ApprovalDraft::new(profile, request.parameters, parts, proceed_consent)
            .map_err(approval_error)?;
        let projections = std::mem::take(&mut collector.projections);
        let qualify = |snapshot: &HistoricalSnapshot| collector.attach(snapshot);
        let approval = if profile
            .policy()
            .is_some_and(|p| !p.history_identity_invariants.is_empty())
        {
            let preview = draft
                .validated_historical_records(&outcome, projections, self.protector)
                .and_then(|validated| {
                    validated.preview_qualified(self.repository, cancellation, &qualify)
                });
            match preview {
                // The reused identity is a violation of the record, reported
                // and counted like any other, and leaves nothing to approve.
                Err(SessionApprovalError::InvariantRejected(error)) => {
                    let mut outcome = outcome;
                    reject_record(&mut outcome, &error)?;
                    sink.on_error(&error).map_err(E::Report)?;
                    sink.on_summary(&outcome.summary).map_err(E::Report)?;
                    progress.on_event(ProgressEvent::RunCompleted);
                    return Ok(HistoricalValidationOutcome::ValidationOnly(Box::new(
                        outcome,
                    )));
                }
                preview => preview.map_err(approval_error)?,
            }
        } else {
            let identities = projections.into_iter().flat_map(|p| p.tokens).collect();
            draft
                .validated_historical(&outcome, identities, self.protector)
                .map_err(approval_error)?
                .preview_qualified(self.repository, cancellation, &qualify)
                .map_err(approval_error)?
        };
        let service = HistoricalAuditService::for_profile(profile, self.protector, self.repository);
        // An exact replay of a committed session is audited where it was
        // approved, not against itself or against what came later.
        let prepared = if approval.state() == Some(SessionState::ApprovedImmutable) {
            service.prepare_committed(approval.snapshot(), cancellation)
        } else {
            service.prepare(approval.snapshot(), cancellation)
        }
        .map_err(audit_error)?;
        if approval.state() == Some(SessionState::Validated)
            && prepared.metadata().namespace_generation != approval.expected_generation()
        {
            return Err(E::Persistence(PersistenceError::GenerationConflict {
                expected: approval.expected_generation(),
                actual: prepared.metadata().namespace_generation,
            }));
        }
        let audit = prepared
            .write_diffs(cancellation, |diff| audit_sink.on_diff(diff))
            .map_err(audit_error)?;
        audit_sink.on_summary(&audit).map_err(E::Report)?;
        self.check_settled(&prepared, cancellation)?;
        let manifest = crate::persistence::history::SnapshotManifest::create(approval.candidate())?;
        let canonical = crate::schema::canonical::canonical_value_bytes(
            serde_json::to_value(manifest).map_err(|_| PersistenceError::CorruptStorage)?,
        )
        .map_err(|_| PersistenceError::CorruptStorage)?;
        let history_commitment = Some(Sha256Digest(Sha256::digest(canonical).into()));
        let origins = approval
            .candidate()
            .history_facts()
            .iter()
            .flat_map(|batch| {
                batch
                    .payload
                    .origins
                    .iter()
                    .map(|o| HistoricalOriginReview {
                        predicate: batch.plan_digest().clone(),
                        entity: o.entity.clone(),
                        year: o.from.year,
                        quarter: o.from.quarter,
                        evidence_sha256: o.evidence_sha256.clone(),
                        reference: o.evidence_reference.clone(),
                        responsible: o.responsible.clone(),
                        recorded_at: o.recorded_at.clone(),
                    })
            })
            .collect();
        checkpoint(cancellation)?;
        sink.on_summary(&outcome.summary).map_err(E::Report)?;
        self.check_settled(&prepared, cancellation)?;
        progress.on_event(ProgressEvent::RunCompleted);
        Ok(HistoricalValidationOutcome::Preview(Box::new(
            HistoricalValidationPreview {
                outcome,
                audit,
                approval,
                history_commitment,
                origins,
            },
        )))
    }
}

/// One violation found on a record of a run that had none.
fn reject_record(
    outcome: &mut ValidationRunOutcome,
    error: &ValidationError,
) -> Result<(), HistoricalValidationError> {
    let summary = &mut outcome.summary;
    summary.valid_records = summary
        .valid_records
        .checked_sub(1)
        .ok_or(HistoricalValidationError::InvalidRequest)?;
    summary.invalid_records += 1;
    summary.total_errors += 1;
    *summary
        .errors_by_code
        .entry(error.code.clone())
        .or_default() += 1;
    summary.run_status = RunStatus::CompletedInvalid;
    outcome.status = RunStatus::CompletedInvalid;
    Ok(())
}
