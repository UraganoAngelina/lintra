use super::{
    InputAuditCompletion, InvalidInputAudit, InvalidValidationCode, RunMetadata, RunStatus,
    SchemaKey, ScopeSummary, ValidationCode, ValidationSummary,
};
use std::{collections::BTreeMap, error::Error, fmt, time::Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SummaryCounter {
    Processed,
    Valid,
    Invalid,
    Errors,
    ErrorsByCode,
    SkippedRules,
}
impl fmt::Display for SummaryCounter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Processed => "record elaborati",
            Self::Valid => "record validi",
            Self::Invalid => "record non validi",
            Self::Errors => "errori",
            Self::ErrorsByCode => "errori per codice",
            Self::SkippedRules => "regole saltate",
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SummaryBuildError {
    CounterOverflow(SummaryCounter),
    UnreportedReferenceEvidence,
    UnreportedFullEvidence,
    InconsistentFullAudit,
    InconsistentReferenceAudit,
    PreviousFailure,
    InconsistentRecordCounts,
    InconsistentErrorCounts,
    InconsistentStatus,
    InvalidCode(InvalidValidationCode),
    InvalidInputAudit(InvalidInputAudit),
    IncompleteInput,
    MissingInputAudit,
    InputOutsideScope,
    EmptyMetadata,
}
impl fmt::Display for SummaryBuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InconsistentFullAudit => {
                f.write_str("gli esiti dell’analisi completa non corrispondono all’esecuzione")
            }
            Self::UnreportedFullEvidence => {
                f.write_str("l’analisi completa richiede un riepilogo esplicito degli esiti")
            }
            Self::InconsistentReferenceAudit => {
                f.write_str("gli esiti sui dati di riferimento non corrispondono all’esecuzione")
            }
            Self::UnreportedReferenceEvidence => f.write_str(
                "la completezza dei dati di riferimento richiede un riepilogo esplicito",
            ),
            Self::CounterOverflow(counter) => {
                write!(f, "un conteggio del riepilogo supera il limite: {counter}")
            }
            Self::PreviousFailure => f.write_str("il riepilogo non può riprendere dopo un errore"),
            Self::InconsistentRecordCounts => {
                f.write_str("i conteggi dei record nel riepilogo non sono coerenti")
            }
            Self::InconsistentErrorCounts => {
                f.write_str("i conteggi degli errori nel riepilogo non sono coerenti")
            }
            Self::InconsistentStatus => {
                f.write_str("l’esito del riepilogo non corrisponde ai conteggi")
            }
            Self::InvalidCode(_) => {
                f.write_str("il riepilogo contiene un codice di errore non valido")
            }
            Self::InvalidInputAudit(_) => {
                f.write_str("il riepilogo contiene dati non validi sui file di input")
            }
            Self::IncompleteInput => f.write_str(
                "l’esecuzione è terminata ma un file di input non è stato letto per intero",
            ),
            Self::MissingInputAudit => {
                f.write_str("mancano i dati del file da cui provengono i record")
            }
            Self::InputOutsideScope => {
                f.write_str("il riepilogo contiene un file estraneo all’analisi")
            }
            Self::EmptyMetadata => f.write_str("i metadati del riepilogo sono vuoti"),
        }
    }
}
impl Error for SummaryBuildError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidCode(e) => Some(e),
            Self::InvalidInputAudit(e) => Some(e),
            _ => None,
        }
    }
}

impl ValidationSummary {
    pub fn validate(&self) -> Result<(), SummaryBuildError> {
        if self.schema_key.flow_id.0.is_empty()
            || self.schema_key.version.0.is_empty()
            || self.validator_version.is_empty()
            || self.schema_hash.is_empty()
        {
            return Err(SummaryBuildError::EmptyMetadata);
        }
        let classified = self.valid_records.checked_add(self.invalid_records).ok_or(
            SummaryBuildError::CounterOverflow(SummaryCounter::Processed),
        )?;
        if self.records_processed > 0 && self.inputs.is_empty() {
            return Err(SummaryBuildError::MissingInputAudit);
        }
        let interrupted = self.run_status == RunStatus::Cancelled || self.truncated;
        if classified > self.records_processed
            || (!interrupted && classified != self.records_processed)
        {
            return Err(SummaryBuildError::InconsistentRecordCounts);
        }
        let mut total = 0u64;
        for (code, &count) in &self.errors_by_code {
            code.as_symbol().map_err(SummaryBuildError::InvalidCode)?;
            total = total
                .checked_add(count)
                .ok_or(SummaryBuildError::CounterOverflow(SummaryCounter::Errors))?;
        }
        if total != self.total_errors {
            return Err(SummaryBuildError::InconsistentErrorCounts);
        }
        let invalid = self.total_errors > 0 || self.invalid_records > 0;
        if (self.run_status == RunStatus::CompletedValid && invalid)
            || (self.run_status == RunStatus::CompletedInvalid && !invalid)
        {
            return Err(SummaryBuildError::InconsistentStatus);
        }
        for audit in &self.inputs {
            audit
                .validate()
                .map_err(SummaryBuildError::InvalidInputAudit)?;
            let in_scope = match &self.scope_summary {
                ScopeSummary::Trace { trace_id } => trace_id == &audit.trace_id,
                ScopeSummary::Flow { trace_ids } => trace_ids.contains(&audit.trace_id),
            };
            if !in_scope {
                return Err(SummaryBuildError::InputOutsideScope);
            }
            if !interrupted && !matches!(audit.completion, InputAuditCompletion::Complete { .. }) {
                return Err(SummaryBuildError::IncompleteInput);
            }
        }
        match (&self.full_validation, self.validation_mode) {
            (Some(audit), super::ValidationMode::Full) if audit.valid(self) => {}
            (None, super::ValidationMode::LocalOnly) => {}
            _ => return Err(SummaryBuildError::InconsistentFullAudit),
        }
        if let Some(audit) = &self.reference_validation
            && (!audit.valid(interrupted || self.skipped_rules > 0)
                || audit.verified_versions() != self.reference_data_versions
                || audit.field_violations().is_none_or(|violations| {
                    violations
                        > self
                            .errors_by_code
                            .get(&ValidationCode::ReferenceData)
                            .copied()
                            .unwrap_or(0)
                })
                || audit
                    .controls
                    .iter()
                    .any(|control| match &self.scope_summary {
                        ScopeSummary::Trace { trace_id } => trace_id != &control.trace_id,
                        ScopeSummary::Flow { trace_ids } => !trace_ids.contains(&control.trace_id),
                    }))
        {
            return Err(SummaryBuildError::InconsistentReferenceAudit);
        }
        Ok(())
    }
}

/// Central checked counters; consumes the authoritative frozen metadata at finish.
pub struct ValidationSummaryBuilder {
    key: SchemaKey,
    scope: ScopeSummary,
    started: Instant,
    processed: u64,
    valid: u64,
    invalid: u64,
    errors: u64,
    skipped: u64,
    skipped_bindings: u64,
    by_code: BTreeMap<ValidationCode, u64>,
    cancelled: bool,
    truncated: bool,
    error_budget: Option<super::ErrorBudget>,
    failed: bool,
    unreported_reference_evidence: bool,
    unreported_full_evidence: bool,
    expected_full: Option<FullExecutionExpectation>,
}
impl ValidationSummaryBuilder {
    pub fn new(key: SchemaKey, scope: ScopeSummary) -> Self {
        Self {
            key,
            scope,
            started: Instant::now(),
            processed: 0,
            valid: 0,
            invalid: 0,
            errors: 0,
            skipped: 0,
            skipped_bindings: 0,
            by_code: BTreeMap::new(),
            cancelled: false,
            truncated: false,
            error_budget: None,
            failed: false,
            unreported_reference_evidence: false,
            unreported_full_evidence: false,
            expected_full: None,
        }
    }
    /// Application configures once on a fresh builder after request preflight.
    /// None allocates nothing and preserves the unlimited public engine path.
    pub(crate) fn with_error_limit(mut self, maximum: Option<std::num::NonZeroU64>) -> Self {
        self.error_budget = maximum.map(super::ErrorBudget::new);
        self
    }
    pub(crate) fn error_budget(&self) -> Option<super::ErrorBudget> {
        self.error_budget.clone()
    }
    pub(crate) fn error_limit_reached(&self) -> bool {
        self.error_budget
            .as_ref()
            .is_some_and(super::ErrorBudget::reached)
    }
    fn increment(&mut self, counter: SummaryCounter) -> Result<(), SummaryBuildError> {
        if self.failed {
            return Err(SummaryBuildError::PreviousFailure);
        }
        let value = match counter {
            SummaryCounter::Processed => &mut self.processed,
            SummaryCounter::Valid => &mut self.valid,
            SummaryCounter::Invalid => &mut self.invalid,
            SummaryCounter::SkippedRules => &mut self.skipped,
            _ => unreachable!("solo i conteggi indipendenti si incrementano"),
        };
        match value.checked_add(1) {
            Some(next) => {
                *value = next;
                Ok(())
            }
            None => {
                self.failed = true;
                Err(SummaryBuildError::CounterOverflow(counter))
            }
        }
    }
    pub fn record_processed(&mut self) -> Result<(), SummaryBuildError> {
        self.increment(SummaryCounter::Processed)
    }
    pub fn record_valid(&mut self) -> Result<(), SummaryBuildError> {
        self.increment(SummaryCounter::Valid)
    }
    pub fn record_invalid(&mut self) -> Result<(), SummaryBuildError> {
        self.increment(SummaryCounter::Invalid)
    }
    pub fn rule_skipped(&mut self) -> Result<(), SummaryBuildError> {
        self.increment(SummaryCounter::SkippedRules)
    }
    /// A namespace binding left unevaluated, kept apart from the cross rules
    /// whose own summaries account for the rest of a Full run's skips.
    pub(crate) fn binding_skipped(&mut self) -> Result<(), SummaryBuildError> {
        self.rule_skipped()?;
        self.skipped_bindings += 1; // never above the checked total
        Ok(())
    }
    /// Batch known omitted physical record/rule evaluations without an O(n)
    /// loop when cancellation leaves a large projected context unevaluated.
    pub(crate) fn rules_skipped(&mut self, count: u64) -> Result<(), SummaryBuildError> {
        if self.failed {
            return Err(SummaryBuildError::PreviousFailure);
        }
        match self.skipped.checked_add(count) {
            Some(next) => {
                self.skipped = next;
                Ok(())
            }
            None => {
                self.failed = true;
                Err(SummaryBuildError::CounterOverflow(
                    SummaryCounter::SkippedRules,
                ))
            }
        }
    }
    pub fn error_emitted(&mut self, code: &ValidationCode) -> Result<(), SummaryBuildError> {
        if self.failed {
            return Err(SummaryBuildError::PreviousFailure);
        }
        if let Err(e) = code.as_symbol() {
            self.failed = true;
            return Err(SummaryBuildError::InvalidCode(e));
        }
        let total = self.errors.checked_add(1);
        let count = self.by_code.get(code).copied().unwrap_or(0).checked_add(1);
        let (Some(total), Some(count)) = (total, count) else {
            self.failed = true;
            return Err(SummaryBuildError::CounterOverflow(if total.is_none() {
                SummaryCounter::Errors
            } else {
                SummaryCounter::ErrorsByCode
            }));
        };
        self.errors = total;
        self.by_code.insert(code.clone(), count);
        if !self.cancelled
            && let Some(budget) = &self.error_budget
        {
            budget.observe(total);
            if budget.reached() {
                self.truncated = true;
            }
        }
        Ok(())
    }
    pub fn cancel(&mut self) {
        // DEC-16: a limit already observed by emission is the first controlled
        // cause. Later cancellation cannot relabel that completed prefix.
        if !self.error_limit_reached() {
            self.cancelled = true;
        }
    }
    pub fn truncate(&mut self) {
        self.truncated = true;
    }
    pub(crate) fn mark_unreported_reference_evidence(&mut self) {
        self.unreported_reference_evidence = true;
    }
    pub(crate) fn begin_full(
        &mut self,
        key: &SchemaKey,
        traces: &[crate::TraceId],
        context_traces: Vec<crate::TraceId>,
        controls: Vec<(crate::TraceId, String)>,
        cross_run: bool,
    ) -> Result<(), SummaryBuildError> {
        if self.failed
            || self.unreported_full_evidence
            || self.processed != 0
            || self.errors != 0
            || self.valid != 0
            || self.invalid != 0
            || self.skipped != 0
            || self.cancelled
            || self.truncated
        {
            return Err(SummaryBuildError::PreviousFailure);
        }
        if &self.key != key
            || !matches!(&self.scope, ScopeSummary::Flow { trace_ids } if trace_ids == traces)
        {
            return Err(SummaryBuildError::InconsistentRecordCounts);
        }
        self.unreported_full_evidence = true;
        self.expected_full = Some(FullExecutionExpectation {
            traces: context_traces,
            controls,
            cross_run,
        });
        Ok(())
    }
    pub(crate) fn invalidate_previously_valid_record(&mut self) -> Result<(), SummaryBuildError> {
        if self.failed {
            return Err(SummaryBuildError::PreviousFailure);
        }
        let Some(valid) = self.valid.checked_sub(1) else {
            self.failed = true;
            return Err(SummaryBuildError::InconsistentRecordCounts);
        };
        let Some(invalid) = self.invalid.checked_add(1) else {
            self.failed = true;
            return Err(SummaryBuildError::CounterOverflow(SummaryCounter::Invalid));
        };
        self.valid = valid;
        self.invalid = invalid;
        Ok(())
    }
    pub fn counters(&self) -> ValidationCounters {
        ValidationCounters {
            records_processed: self.processed,
            valid_records: self.valid,
            invalid_records: self.invalid,
            total_errors: self.errors,
            skipped_evaluations: self.skipped,
        }
    }
    /// Checked Result refines DET §58 to report counter/audit failures explicitly.
    pub fn finish(self, metadata: RunMetadata) -> Result<ValidationSummary, SummaryBuildError> {
        self.finish_inner(metadata, None, None)
    }
    pub fn finish_with_reference_data(
        self,
        metadata: RunMetadata,
        mut audit: super::ReferenceValidationSummary,
    ) -> Result<ValidationSummary, SummaryBuildError> {
        if self.unreported_reference_evidence != audit.has_non_definitive_evaluations() {
            return Err(SummaryBuildError::InconsistentReferenceAudit);
        }
        audit.completeness = if self.cancelled
            || self.truncated
            || self.skipped > 0
            || audit.has_non_definitive_evaluations()
        {
            super::ValidationCompleteness::Partial
        } else {
            super::ValidationCompleteness::Complete
        };
        self.finish_inner(metadata, Some(audit), None)
    }
    pub fn finish_full(
        self,
        metadata: RunMetadata,
        mut audit: super::FullValidationSummary,
        mut references: Option<super::ReferenceValidationSummary>,
    ) -> Result<ValidationSummary, SummaryBuildError> {
        if !self.unreported_full_evidence || metadata.validation_mode != super::ValidationMode::Full
        {
            return Err(SummaryBuildError::InconsistentFullAudit);
        }
        let expected = self
            .expected_full
            .as_ref()
            .ok_or(SummaryBuildError::InconsistentFullAudit)?;
        if expected
            .traces
            .iter()
            .ne(audit.traces.iter().map(|trace| &trace.trace_id))
            || expected
                .controls
                .iter()
                .map(|(trace, rule)| (trace, rule.as_str()))
                .ne(audit
                    .controls
                    .iter()
                    .map(|control| (&control.trace_id, control.rule_id.as_str())))
            || expected.cross_run != audit.cross_run_validation.is_some()
            || audit
                .controls
                .iter()
                .try_fold(self.skipped_bindings, |sum, control| {
                    sum.checked_add(control.skipped)
                })
                != Some(self.skipped)
        {
            return Err(SummaryBuildError::InconsistentFullAudit);
        }
        if self.unreported_reference_evidence
            != references
                .as_ref()
                .is_some_and(|audit| audit.has_non_definitive_evaluations())
        {
            return Err(SummaryBuildError::InconsistentReferenceAudit);
        }
        let interrupted = self.cancelled || self.truncated || self.skipped > 0;
        if let Some(references) = &mut references {
            references.completeness = if interrupted || references.has_non_definitive_evaluations()
            {
                super::ValidationCompleteness::Partial
            } else {
                super::ValidationCompleteness::Complete
            };
        }
        audit.completeness = if interrupted
            || audit.partial(&self.scope)
            || references
                .as_ref()
                .is_some_and(|audit| audit.has_non_definitive_evaluations())
        {
            super::ValidationCompleteness::Partial
        } else {
            super::ValidationCompleteness::Complete
        };
        self.finish_inner(metadata, references, Some(audit))
    }
    fn finish_inner(
        self,
        metadata: RunMetadata,
        reference_validation: Option<super::ReferenceValidationSummary>,
        full_validation: Option<super::FullValidationSummary>,
    ) -> Result<ValidationSummary, SummaryBuildError> {
        if self.failed {
            return Err(SummaryBuildError::PreviousFailure);
        }
        if self.unreported_full_evidence != full_validation.is_some() {
            return Err(SummaryBuildError::UnreportedFullEvidence);
        }
        if self.unreported_reference_evidence && reference_validation.is_none() {
            return Err(SummaryBuildError::UnreportedReferenceEvidence);
        }
        let run_status = if self.cancelled {
            RunStatus::Cancelled
        } else if self.errors > 0 || self.invalid > 0 {
            RunStatus::CompletedInvalid
        } else {
            RunStatus::CompletedValid
        };
        let summary = ValidationSummary {
            started_at: metadata.started_at,
            validation_mode: metadata.validation_mode,
            run_status,
            schema_key: self.key,
            scope_summary: self.scope,
            records_processed: self.processed,
            valid_records: self.valid,
            invalid_records: self.invalid,
            total_errors: self.errors,
            errors_by_code: self.by_code,
            skipped_rules: self.skipped,
            truncated: self.truncated,
            validator_version: metadata.validator_version,
            schema_hash: metadata.schema_hash,
            reference_data_versions: metadata.reference_data_versions,
            reference_validation,
            full_validation,
            elapsed: self.started.elapsed(),
            inputs: metadata.inputs,
        };
        summary.validate()?;
        Ok(summary)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_summary_requires_exactly_the_cross_run_evidence_of_its_plan() {
        let trace = crate::TraceId("A".into());
        let evidence = super::super::CrossRunValidationSummary {
            format_version: 1,
            namespace_generation: None,
            reporting_year: 2026,
            reporting_month: Some(1),
            reporting_quarter: None,
            initial_baseline: true,
            traces: vec![super::super::CrossRunTraceSummary {
                trace_id: trace.clone(),
                baseline_revision: None,
                missing_previous_record_code: "E_MISSING_PREVIOUS_RECORD".into(),
                carry_forward_identical: 0,
                new_records: 0,
                historical_key_content_mismatch: 0,
                reused_records: 0,
                missing_previous_records: 0,
                indeterminate: false,
                unknown_reason: None,
            }],
            unreported_errors: 0,
        };
        for (expected, supplied) in [(false, false), (false, true), (true, false), (true, true)] {
            let key = SchemaKey {
                flow_id: super::super::FlowId("T".into()),
                version: super::super::SchemaVersion("v1".into()),
            };
            let mut b = ValidationSummaryBuilder::new(
                key.clone(),
                ScopeSummary::Flow { trace_ids: vec![] },
            );
            b.begin_full(&key, &[], vec![trace.clone()], vec![], expected)
                .unwrap();
            let result = b.finish_full(
                RunMetadata {
                    validation_mode: super::super::ValidationMode::Full,
                    validator_version: "synthetic".into(),
                    schema_hash: "synthetic".into(),
                    reference_data_versions: Default::default(),
                    started_at: std::time::UNIX_EPOCH,
                    inputs: vec![],
                },
                super::super::FullValidationSummary {
                    cross_run_validation: supplied.then(|| evidence.clone()),
                    completeness: super::super::ValidationCompleteness::Complete,
                    parameters: Default::default(),
                    traces: vec![super::super::FlowTraceEvidence {
                        trace_id: trace.clone(),
                        coverage: super::super::ContextCoverage::Unavailable,
                        records_processed: 0,
                        unprojectable_records: 0,
                        cross_rules_declared: 0,
                        record_keys_checked: 0,
                        duplicate_record_keys: 0,
                        inconclusive_record_keys: 0,
                    }],
                    controls: vec![],
                },
                None,
            );
            if expected == supplied {
                assert!(result.is_ok(), "{result:?}");
            } else {
                assert!(matches!(
                    result,
                    Err(SummaryBuildError::InconsistentFullAudit)
                ));
            }
        }
    }
    #[test]
    fn all_counter_overflows_are_detected_and_terminal() {
        for kind in [
            SummaryCounter::Processed,
            SummaryCounter::Valid,
            SummaryCounter::Invalid,
            SummaryCounter::SkippedRules,
        ] {
            let mut b = ValidationSummaryBuilder::new(
                SchemaKey {
                    flow_id: super::super::FlowId("T".into()),
                    version: super::super::SchemaVersion("v1".into()),
                },
                ScopeSummary::Flow { trace_ids: vec![] },
            );
            b.processed = u64::MAX;
            b.valid = u64::MAX;
            b.invalid = u64::MAX;
            b.skipped = u64::MAX;
            assert_eq!(
                b.increment(kind),
                Err(SummaryBuildError::CounterOverflow(kind))
            );
            assert_eq!(
                b.record_processed(),
                Err(SummaryBuildError::PreviousFailure)
            );
        }
        for kind in [SummaryCounter::Errors, SummaryCounter::ErrorsByCode] {
            let mut b = ValidationSummaryBuilder::new(
                SchemaKey {
                    flow_id: super::super::FlowId("T".into()),
                    version: super::super::SchemaVersion("v1".into()),
                },
                ScopeSummary::Flow { trace_ids: vec![] },
            );
            if kind == SummaryCounter::Errors {
                b.errors = u64::MAX;
            } else {
                b.by_code.insert(ValidationCode::RequiredField, u64::MAX);
            }
            assert_eq!(
                b.error_emitted(&ValidationCode::RequiredField),
                Err(SummaryBuildError::CounterOverflow(kind))
            );
            assert_eq!(
                b.error_emitted(&ValidationCode::RequiredField),
                Err(SummaryBuildError::PreviousFailure)
            );
        }
    }
}

/// Snapshot of the single authoritative builder; no independent Full counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValidationCounters {
    pub records_processed: u64,
    pub valid_records: u64,
    pub invalid_records: u64,
    pub total_errors: u64,
    pub skipped_evaluations: u64,
}

/// Captured by engine preflight from the compiled plan, never supplied by a
/// report consumer. Prevents a finalizer from dropping expected controls.
struct FullExecutionExpectation {
    traces: Vec<crate::TraceId>,
    controls: Vec<(crate::TraceId, String)>,
    cross_run: bool,
}
