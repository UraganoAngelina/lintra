//! Source-anchored cross diagnostics from real projected bytes only.
use super::{
    error_factory::ErrorFactory,
    projected_context::ProjectedEvaluationContext,
    rule_diagnostics::{
        RuleDiagnosticError, assertion_refs, condition_text, expression_refs, name_fields,
    },
};
use crate::{
    DiagnosticContextItem, FieldDiagnostic, FieldValueResolver, FieldViolation, ProjectedRecord,
    ResolvedFieldValue, ValidationError, render_diagnostic_value,
    schema::{
        compiled::*,
        rule_template::{self, Part, Token},
    },
};
use std::collections::BTreeSet;

pub(crate) struct CrossDiagnosticInput<'a> {
    pub flow: &'a CompiledFlowSchema,
    pub source: &'a ProjectedRecord,
    pub rule: &'a CompiledRule,
    pub assertion_index: Option<usize>,
    pub context: &'a ProjectedEvaluationContext<'a>,
    pub missing_join: Option<usize>,
    pub template: &'a str,
}
impl ErrorFactory<'_> {
    pub(crate) fn cross_rule_error(
        &self,
        input: CrossDiagnosticInput<'_>,
        violation: FieldViolation,
    ) -> Result<ValidationError, RuleDiagnosticError> {
        let schema = input
            .flow
            .trace(&input.source.trace_id)
            .ok_or(RuleDiagnosticError::InvalidPlan)?;
        let assertion = input
            .assertion_index
            .map(|index| {
                input
                    .rule
                    .assertions
                    .get(index)
                    .ok_or(RuleDiagnosticError::InvalidPlan)
            })
            .transpose()?;
        // The temporal plan already binds the restricted source field and the
        // date it judges. Attach their actual source coordinates without
        // borrowing a target row or adding redundant field IDs to the compiled
        // temporal contract.
        let source_field = |index: usize| {
            let field = schema
                .fields()
                .get(index)
                .ok_or(RuleDiagnosticError::InvalidPlan)?;
            Ok(ResolvedFieldRef::Local {
                field_index: index,
                field_id: field.id().clone(),
            })
        };
        let (temporal_primary, temporal_date) = match assertion {
            Some(CompiledAssertion::AfterDateRestriction(plan)) => {
                (Some(plan.restricted_field), Some(plan.date_field))
            }
            Some(CompiledAssertion::IntervalExclusion(plan)) => (None, Some(plan.point_field)),
            _ => (None, None),
        };
        let temporal_primary = temporal_primary.map(source_field).transpose()?;
        let temporal_date = temporal_date.map(source_field).transpose()?;
        let primary_ref = assertion
            .and_then(CompiledAssertion::primary_ref)
            .or(temporal_primary.as_ref());
        let primary = primary_ref
            .map(|reference| {
                match reference {
                    ResolvedFieldRef::Local {
                        field_index,
                        field_id,
                    } => schema
                        .fields()
                        .get(*field_index)
                        .filter(|field| field.id() == field_id),
                    ResolvedFieldRef::External {
                        trace_index,
                        field_index,
                        field_id,
                        ..
                    } => input
                        .flow
                        .traces()
                        .get(*trace_index)
                        .and_then(|trace| trace.fields().get(*field_index))
                        .filter(|field| field.id() == field_id),
                }
                .ok_or(RuleDiagnosticError::InvalidPlan)
            })
            .transpose()?;
        let condition = condition_text(&input.rule.when, schema)?;
        let mut message = String::new();
        for part in rule_template::parse(input.template)
            .map_err(|_| RuleDiagnosticError::InvalidTemplate)?
        {
            message.push_str(match part {
                Part::Text(text) => text,
                Part::Token(Token::RuleId) => &input.rule.id,
                Part::Token(Token::Condition) => &condition,
                Part::Token(Token::FieldId) => {
                    &primary.ok_or(RuleDiagnosticError::InvalidTemplate)?.id().0
                }
                Part::Token(Token::FieldName) => {
                    primary.ok_or(RuleDiagnosticError::InvalidTemplate)?.name()
                }
            });
        }
        let mut references = Vec::new();
        expression_refs(&input.rule.when, schema, &mut references)?;
        let conditions = references.len();
        if let Some(assertion) = assertion
            && !matches!(
                assertion,
                CompiledAssertion::RecordExists { .. }
                    | CompiledAssertion::SetExists { .. }
                    | CompiledAssertion::IntervalExclusion(_)
                    | CompiledAssertion::AfterDateRestriction(_)
                    | CompiledAssertion::InactivityWithPauses(_)
            )
        {
            assertion_refs(assertion, schema, &mut references)?;
        }
        // What the rule checks, for the message: the failed assertion first.
        let traces = input.flow.traces();
        let spec = |trace: usize, field: usize| {
            let trace = traces.get(trace).ok_or(RuleDiagnosticError::InvalidPlan)?;
            let other = (trace.id() != schema.id()).then_some(trace.id());
            let field = trace.fields().get(field);
            Ok((field.ok_or(RuleDiagnosticError::InvalidPlan)?, other))
        };
        let joins = &input.flow.cross_record_plan().joins;
        let target = |join: usize| {
            let join = joins.get(join).ok_or(RuleDiagnosticError::InvalidPlan)?;
            Ok(join.target_trace)
        };
        let own = |field: usize| {
            let field = schema.fields().get(field);
            Ok((field.ok_or(RuleDiagnosticError::InvalidPlan)?, None))
        };
        let mut involved = Vec::new();
        match assertion {
            _ if input.missing_join.is_some() => {}
            Some(CompiledAssertion::IntervalExclusion(plan)) => {
                let interval = target(plan.interval_join)?;
                involved.push(own(plan.point_field)?);
                involved.push(spec(interval, plan.start_field)?);
                involved.push(spec(interval, plan.end_field)?);
            }
            Some(CompiledAssertion::AfterDateRestriction(plan)) => {
                let conclusion = target(plan.conclusion_join)?;
                involved.push(own(plan.restricted_field)?);
                involved.push(own(plan.date_field)?);
                involved.push(spec(conclusion, plan.conclusion_date_field)?);
            }
            Some(CompiledAssertion::InactivityWithPauses(plan)) => {
                let evaluation = target(plan.evaluations_join)?;
                involved.push(spec(evaluation, plan.conclusion_code_field)?);
                involved.push(spec(evaluation, plan.conclusion_date_field)?);
                involved.push(spec(target(plan.accesses_join)?, plan.access_date_field)?);
            }
            _ => {}
        }
        let missing = input.missing_join.or(match assertion {
            Some(
                CompiledAssertion::RecordExists { join_index }
                | CompiledAssertion::SetExists { join_index, .. },
            ) => Some(*join_index),
            _ => None,
        });
        if let Some(index) = missing {
            let join = joins.get(index).ok_or(RuleDiagnosticError::InvalidPlan)?;
            for &field in &join.source_fields {
                involved.push(own(field)?);
            }
        }
        // `references` holds the condition first, then the assertion.
        for reference in references[conditions..]
            .iter()
            .chain(&references[..conditions])
        {
            involved.push(match reference {
                ResolvedFieldRef::Local { field_index, .. } => own(*field_index)?,
                ResolvedFieldRef::External {
                    trace_index,
                    field_index,
                    ..
                } => spec(*trace_index, *field_index)?,
            });
        }
        name_fields(&mut message, involved);
        references.extend(&temporal_date);
        let mut seen = BTreeSet::new();
        let mut context = Vec::new();
        for reference in references {
            let (trace, field, join) = match reference {
                ResolvedFieldRef::Local { field_id, .. } => (schema.id(), field_id, None),
                ResolvedFieldRef::External {
                    trace_index,
                    field_id,
                    join_index,
                    ..
                } => (
                    input
                        .flow
                        .traces()
                        .get(*trace_index)
                        .ok_or(RuleDiagnosticError::InvalidPlan)?
                        .id(),
                    field_id,
                    Some(*join_index),
                ),
            };
            if !seen.insert((trace.0.as_str(), field.0.as_str(), join)) {
                continue;
            }
            let bytes = match reference {
                ResolvedFieldRef::Local { .. } => input.source.values.get(field).map(Vec::as_slice),
                ResolvedFieldRef::External { .. } => {
                    match input.context.resolve_raw_field(reference) {
                        ResolvedFieldValue::Present(value) => Some(value),
                        // Missing decides the rule; the record still has bytes.
                        ResolvedFieldValue::Missing => input.context.related_bytes(reference),
                        ResolvedFieldValue::Unavailable(_) => None,
                    }
                }
            };
            if let Some(bytes) = bytes {
                context.push(DiagnosticContextItem {
                    trace_id: trace.clone(),
                    field_id: field.clone(),
                    value: render_diagnostic_value(bytes, self.encoding),
                });
            }
        }
        if let Some(index) = missing {
            let join = input
                .flow
                .cross_record_plan()
                .joins
                .get(index)
                .ok_or(RuleDiagnosticError::InvalidPlan)?;
            for &index in &join.source_fields {
                let field = schema
                    .fields()
                    .get(index)
                    .ok_or(RuleDiagnosticError::InvalidPlan)?;
                if seen.insert((schema.id().0.as_str(), field.id().0.as_str(), None)) {
                    let raw = input
                        .source
                        .values
                        .get(field.id())
                        .ok_or(RuleDiagnosticError::InvalidPlan)?;
                    context.push(DiagnosticContextItem {
                        trace_id: schema.id().clone(),
                        field_id: field.id().clone(),
                        value: render_diagnostic_value(raw, self.encoding),
                    });
                }
            }
        }
        // A target field never borrows source coordinates. Such a diagnostic is
        // anchored to the source record, with target values in tagged context.
        let local_primary = primary.filter(|_| {
            input.missing_join.is_none()
                && matches!(primary_ref, Some(ResolvedFieldRef::Local { .. }))
        });
        let actual = local_primary
            .and_then(|field| input.source.values.get(field.id()))
            .map(|bytes| render_diagnostic_value(bytes, self.encoding));
        Ok(ValidationError {
            code: violation.code,
            flow_id: self.flow_id.clone(),
            schema_version: self.schema_version.clone(),
            trace_id: input.source.trace_id.clone(),
            line_number: input.source.line_number,
            record_identity: input.source.identity.clone(),
            field: local_primary.map(|field| {
                FieldDiagnostic::from_range(field.id().clone(), field.name().into(), field.range())
            }),
            actual,
            expected: violation.expected,
            context,
            message,
        })
    }
}
