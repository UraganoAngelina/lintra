//! Compile generic cross-run bindings before any input or history is read.
//! The capability never enables itself on an old profile or ordinary execution.
use super::{compiled::*, raw::*};
use crate::{SchemaIssueCode as Code, ValidationCode};
use std::collections::HashSet;

pub(super) fn compile(
    raw: &RawFlowSchema,
    parameters: &[ParameterDefinition],
    keys: &[PolicyKey],
) -> Result<Option<CrossRunValidationPlan>, (Code, String)> {
    let fail = || {
        (
            Code::InvalidSchemaValue,
            "regole di confronto fra invii non valide".into(),
        )
    };
    let declared = raw
        .required_capabilities
        .contains(&RawFlowSchemaRequiredCapabilitiesItem::PersistenceCrossRunV1);
    let Some(policy) = raw
        .persistence_policy
        .as_ref()
        .and_then(|p| p.cross_run_validation.as_ref())
    else {
        return if declared { Err(fail()) } else { Ok(None) };
    };
    let persistence = raw.persistence_policy.as_ref().ok_or_else(fail)?;
    if !declared
        || raw.schema_format_version != 3
        || policy.traces.is_empty()
        || persistence.snapshot.is_some()
        || !persistence.history_identity_invariants.is_empty()
        || !persistence.temporal_rules.is_empty()
        || !matches!(
            persistence.version_compatibility,
            RawPersistenceVersionCompatibility::SameSchemaVersion {}
        )
    {
        return Err(fail());
    }
    let integer = |id: &str, low: i64, high: i64| {
        parameters
            .iter()
            .position(|p| {
                matches!(p,
            ParameterDefinition::Integer {id: name, min, max}
            if name.as_ref() == id && min >= &low.to_string().parse().unwrap()
                && max <= &high.to_string().parse().unwrap())
            })
            .ok_or_else(fail)
    };
    let year_parameter = integer(&policy.year_parameter, 1, 9999)?;
    // Cumulative coverage starts from an empty January, which a quarter has not.
    let (period, quarterly) = match (&policy.month_parameter, &policy.quarter_parameter) {
        (Some(month), None) => (month, false),
        (None, Some(quarter))
            if policy
                .traces
                .iter()
                .all(|t| t.mode == RawCrossRunMode::RejectPreviouslySeen) =>
        {
            (quarter, true)
        }
        _ => return Err(fail()),
    };
    let period_parameter = integer(period, 1, if quarterly { 4 } else { 12 })?;
    if year_parameter == period_parameter
        || persistence
            .namespace_parameters
            .contains(&policy.year_parameter)
        || persistence.namespace_parameters.contains(period)
    {
        return Err(fail());
    }
    let mut seen = HashSet::new();
    let traces = policy
        .traces
        .iter()
        .map(|trace| {
            let trace_index = raw
                .traces
                .iter()
                .position(|t| t.id == trace.trace)
                .ok_or_else(fail)?;
            if !seen.insert(trace_index)
                || !keys.iter().any(|k| k.trace_index == trace_index)
                || !persistence
                    .run_uniqueness
                    .iter()
                    .any(|k| k.trace == trace.trace && matches!(k.key, RawPolicyKeyKey::RecordKey))
            {
                return Err(fail());
            }
            for symbol in [&trace.reuse_error, &trace.missing_error] {
                if symbol.is_empty() {
                    return Err(fail());
                }
                symbol.parse::<ValidationCode>().map_err(|_| fail())?;
            }
            Ok(CrossRunTracePlan {
                trace_index,
                mode: trace.mode.clone(),
                duplicate_in_second_pass: trace.duplicate_in_second_pass,
                reuse_error: trace.reuse_error.parse().map_err(|_| fail())?,
                missing_error: trace.missing_error.parse().map_err(|_| fail())?,
            })
        })
        .collect::<Result<Vec<_>, (Code, String)>>()?;
    Ok(Some(CrossRunValidationPlan {
        year_parameter,
        period_parameter,
        quarterly,
        traces,
    }))
}
