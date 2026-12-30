//! Presence resolution stays in engine; schema/validators never import engine.
use super::field_guide::domain_literal;
use super::{
    error_factory::ErrorFactory,
    expression_evaluator::{EvaluationContext, ExpressionEvaluator, TruthValue, UnknownReason},
    rule_diagnostics::expression_refs,
};
use crate::{
    FieldSlice, ValidationCode,
    schema::compiled::{
        BasePresence, ComparisonOperator, CompiledExpr, CompiledFieldSpec, CompiledPresencePolicy,
        CompiledRecordSchema, CompiledValue, DerivedValuePlan, EncodingSpec, ResolvedFieldRef,
    },
    validators::{
        FieldViolation,
        presence::{DecidedPresence, PresenceValidationResult, validate_decided_presence},
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresenceState {
    Required,
    Optional,
    Forbidden,
    Conflict,
    Unknown(UnknownReason),
}

/// Conditions within each list are ORed in declared order. The base required
/// obligation persists; a forbidden obligation cannot silently override it.
pub fn resolve_presence(
    policy: &CompiledPresencePolicy,
    ctx: &EvaluationContext<'_>,
) -> PresenceState {
    let required = policy.required_if.iter().fold(
        if policy.base == BasePresence::Required {
            TruthValue::True
        } else {
            TruthValue::False
        },
        |value, expr| value.or(ExpressionEvaluator.evaluate(expr, ctx)),
    );
    let forbidden = policy
        .forbidden_if
        .iter()
        .fold(TruthValue::False, |value, expr| {
            value.or(ExpressionEvaluator.evaluate(expr, ctx))
        });
    match (required, forbidden) {
        (TruthValue::True, TruthValue::True) => PresenceState::Conflict,
        (TruthValue::True, TruthValue::False) => PresenceState::Required,
        (TruthValue::False, TruthValue::True) => PresenceState::Forbidden,
        (TruthValue::False, TruthValue::False) => PresenceState::Optional,
        (TruthValue::Unknown(reason), _) | (_, TruthValue::Unknown(reason)) => {
            PresenceState::Unknown(reason)
        }
    }
}

/// Pure bridge: evaluation is owned by engine, byte-presence checks by validators.
/// Unknown has no decided policy and therefore never reaches semantic checks.
/// A conditional violation says which condition of the schema held on the record;
/// `schema` gives the names of its fields and its calculated values.
pub(crate) fn validate_presence_state(
    state: PresenceState,
    field: &CompiledFieldSpec,
    value: FieldSlice<'_>,
    ctx: &EvaluationContext<'_>,
    schema: Option<&CompiledRecordSchema>,
    encoding: &EncodingSpec,
) -> Result<PresenceValidationResult, FieldViolation> {
    let decided = match state {
        PresenceState::Required => DecidedPresence::Required,
        PresenceState::Optional => DecidedPresence::Optional,
        PresenceState::Forbidden => DecidedPresence::Forbidden,
        PresenceState::Conflict => DecidedPresence::Conflict,
        PresenceState::Unknown(_) => return Ok(PresenceValidationResult::Unknown),
    };
    validate_decided_presence(field, value, decided).map_err(|mut violation| {
        let policy = field.presence_policy();
        let (obligation, conditions) = match violation.code {
            ValidationCode::ConditionalRequired => ("Obbligatorio", &policy.required_if),
            ValidationCode::ForbiddenField => ("Vietato", &policy.forbidden_if),
            _ => return violation,
        };
        if let Some(why) = holding_condition(conditions, ctx, schema, encoding) {
            violation.reason = format!("{obligation} perché {why}.");
        }
        violation
    })
}

/// Italian text of the first condition that holds: only the tests that decide
/// it, so one branch of an OR. It prints schema literals, never record values.
/// An explicit stack, as in `ExpressionEvaluator`: no recursion on nested input.
fn holding_condition(
    conditions: &[CompiledExpr],
    ctx: &EvaluationContext<'_>,
    schema: Option<&CompiledRecordSchema>,
    encoding: &EncodingSpec,
) -> Option<String> {
    let holds = |expr: &CompiledExpr, wanted: bool| {
        let value = ExpressionEvaluator.evaluate(expr, ctx);
        value
            == if wanted {
                TruthValue::True
            } else {
                TruthValue::False
            }
    };
    let derived = |index: usize| {
        let schema = schema?;
        let plan = schema.derived_values().get(index)?;
        Some(derived_source(plan, schema))
    };
    // Each step: an expression and the truth value it has on this record.
    let mut work = vec![(conditions.iter().find(|expr| holds(expr, true))?, true)];
    // Tested field, whether it is only a presence test, text.
    let mut tests: Vec<(&ResolvedFieldRef, bool, String)> = Vec::new();
    while let Some((expr, wanted)) = work.pop() {
        let (reference, presence_only, part, text) = match expr {
            CompiledExpr::Const(_) => continue,
            CompiledExpr::Not(child) => {
                work.push((child, !wanted));
                continue;
            }
            CompiledExpr::And(children) | CompiledExpr::Or(children) => {
                if matches!(expr, CompiledExpr::And(_)) == wanted {
                    work.extend(children.iter().rev().map(|child| (child, wanted)));
                } else {
                    let decisive = children.iter().find(|child| holds(child, wanted))?;
                    work.push((decisive, wanted));
                }
                continue;
            }
            CompiledExpr::Eq(reference, value) | CompiledExpr::Ne(reference, value) => {
                let equal = matches!(expr, CompiledExpr::Eq(..)) == wanted;
                let literal = domain_literal(value, encoding);
                let relation = if equal {
                    "è uguale a"
                } else {
                    "è diverso da"
                };
                (reference, false, None, format!("{relation} {literal}"))
            }
            CompiledExpr::In(reference, values) | CompiledExpr::NotIn(reference, values) => {
                let inside = matches!(expr, CompiledExpr::In(..)) == wanted;
                let shown = values.iter().take(16);
                let shown: Vec<_> = shown.map(|v| domain_literal(v, encoding)).collect();
                let more = if values.len() > shown.len() {
                    ", …"
                } else {
                    ""
                };
                let relation = if inside {
                    "è uno fra"
                } else {
                    "non è uno fra"
                };
                (
                    reference,
                    false,
                    None,
                    format!("{relation} {}{more}", shown.join(", ")),
                )
            }
            CompiledExpr::IsPresent(reference) | CompiledExpr::IsMissing(reference) => {
                let present = matches!(expr, CompiledExpr::IsPresent(_)) == wanted;
                let text = if present {
                    "è compilato"
                } else {
                    "non è compilato"
                };
                (reference, present, None, text.to_owned())
            }
            CompiledExpr::DerivedEq {
                field,
                derived_index,
            } => {
                let (source, part) = derived(*derived_index)?;
                let relation = if wanted {
                    "è uguale a"
                } else {
                    "è diverso da"
                };
                (
                    field,
                    false,
                    None,
                    format!("{relation} {}", label(source, schema, Some(&part))),
                )
            }
            CompiledExpr::DerivedCompare {
                derived_index,
                operator,
                value,
            } => {
                let (source, part) = derived(*derived_index)?;
                let verb = if wanted { "è" } else { "non è" };
                let operator = match operator {
                    ComparisonOperator::Eq => "uguale a",
                    ComparisonOperator::Ne => "diverso da",
                    ComparisonOperator::Lt => "minore di",
                    ComparisonOperator::Le => "minore o uguale a",
                    ComparisonOperator::Gt => "maggiore di",
                    ComparisonOperator::Ge => "maggiore o uguale a",
                };
                let literal = match value {
                    CompiledValue::Bytes(bytes) => domain_literal(bytes, encoding),
                    CompiledValue::Integer(number) => number.to_string(),
                    CompiledValue::Date(d) => format!("{:02}/{:02}/{:04}", d.day, d.month, d.year),
                };
                (
                    source,
                    false,
                    Some(part),
                    format!("{verb} {operator} {literal}"),
                )
            }
        };
        let named = label(reference, schema, part.as_deref());
        tests.push((reference, presence_only, format!("{named} {text}")));
    }
    // "2.12 è compilato" adds nothing to "2.12 è diverso da …".
    let compared: Vec<_> = tests.iter().filter(|t| !t.1).map(|t| t.0).collect();
    tests.retain(|(field, presence_only, _)| !presence_only || !compared.contains(field));
    let texts: Vec<_> = tests.into_iter().map(|test| test.2).collect();
    (!texts.is_empty()).then(|| texts.join(" e "))
}

/// "2.12 (Patologia concomitante)", the ID alone without the record schema.
fn label(
    reference: &ResolvedFieldRef,
    schema: Option<&CompiledRecordSchema>,
    part: Option<&str>,
) -> String {
    let (ResolvedFieldRef::Local { field_id, .. } | ResolvedFieldRef::External { field_id, .. }) =
        reference;
    let name = match (reference, schema) {
        (ResolvedFieldRef::Local { field_index, .. }, Some(schema)) => {
            schema.fields().get(*field_index).map(|field| field.name())
        }
        _ => None,
    };
    let details: Vec<_> = name.into_iter().chain(part).collect();
    if details.is_empty() {
        return field_id.0.clone();
    }
    format!("{} ({})", field_id.0, details.join(", "))
}

/// The field a calculated value starts from, and what is taken from it.
fn derived_source<'a>(
    plan: &'a DerivedValuePlan,
    schema: &CompiledRecordSchema,
) -> (&'a ResolvedFieldRef, String) {
    match plan {
        DerivedValuePlan::Substring { source, range, .. } => {
            let start = range.start();
            let part = format!("caratteri {}-{}", start + 1, start + range.len());
            (source, part)
        }
        DerivedValuePlan::CalendarQuarter { source, .. } => (source, "trimestre".into()),
        DerivedValuePlan::AgeInCompletedYears {
            birth, reference, ..
        } => (
            birth,
            format!(
                "anni compiuti alla data {}",
                label(reference, Some(schema), None)
            ),
        ),
        DerivedValuePlan::CalendarYearDelta {
            birth, reference, ..
        } => (
            birth,
            format!(
                "differenza in anni con {}",
                label(reference, Some(schema), None)
            ),
        ),
    }
}

/// Attach the values that decided a conditional violation: the fields read by
/// each condition that held. A static obligation has none.
pub(crate) fn presence_context(
    mut violation: FieldViolation,
    field: &CompiledFieldSpec,
    ctx: &EvaluationContext<'_>,
    factory: &ErrorFactory<'_>,
) -> FieldViolation {
    let policy = field.presence_policy();
    let (required, forbidden) = match violation.code {
        ValidationCode::ConditionalRequired => (true, false),
        ValidationCode::ForbiddenField => (false, true),
        ValidationCode::RuleConflict => (true, true),
        _ => return violation,
    };
    let Some((record, schema)) = ctx.fields.local_record() else {
        return violation;
    };
    let conditions = (policy.required_if.iter().filter(|_| required))
        .chain(policy.forbidden_if.iter().filter(|_| forbidden))
        .filter(|condition| ExpressionEvaluator.evaluate(condition, ctx) == TruthValue::True);
    let mut references = Vec::new();
    // These conditions were just decided on this record, so every reference
    // resolves; an inconsistent plan would only leave the context empty.
    let resolved = conditions
        .into_iter()
        .try_for_each(|condition| expression_refs(condition, schema, &mut references))
        .and_then(|()| factory.local_context(references, record, schema));
    violation.diagnostic_context = resolved.unwrap_or_default();
    violation
}
