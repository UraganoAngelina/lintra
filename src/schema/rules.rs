//! Local rule lowering inside compiler: refs/literals/templates are frozen first.
use super::*;
use crate::schema::{
    expression::{compile_expr, compile_local_expr, operator_plan},
    reference_binding::ReferenceBindings,
    rule_template::{self, Part, Token},
};

type Issue = (Code, String);
impl Checks<'_> {
    pub(super) fn rules(
        &mut self,
        record: &RawRecordSchema,
        trace_index: usize,
        joins: &[CompiledJoinSpec],
    ) {
        let bindings = match ReferenceBindings::cross(self.raw, trace_index, joins) {
            Ok(bindings) => bindings,
            Err((code, message)) => {
                self.error(code, Some(&record.id), None, message);
                return;
            }
        };
        let mut ids = HashSet::new();
        for rule in &record.rules {
            if rule.id.is_empty() || rule.id.trim() != rule.id || !ids.insert(&rule.id) {
                self.error(
                    Code::InvalidSchemaValue,
                    Some(&record.id),
                    None,
                    "gli ID delle regole devono essere presenti, unici e senza spazi ai bordi",
                );
            }
            // Reuse exactly the field constraint checks and regex cache. A rule
            // target does not get an independent, weaker validation dialect.
            for assertion in &rule.assertions {
                if let RawAssertion::Constraint { field, constraint } = assertion
                    && let Ok(reference) = bindings.resolve(field)
                    && let Ok(field) = bindings.field(&reference)
                {
                    let mut spec = field.clone();
                    spec.constraints = vec![constraint.clone()];
                    let width = match spec.physical {
                        RawPhysical::Numeric { length, .. }
                        | RawPhysical::Alphanumeric { length, .. }
                        | RawPhysical::Date { length, .. }
                        | RawPhysical::Decimal { length, .. } => length,
                    };
                    self.constraints(&spec, width, Some(&record.id));
                }
            }
            if let Err((code, message)) =
                compile_rule(rule, &bindings, &self.regexes, &self.raw.reference_data)
            {
                self.error(code, Some(&record.id), None, message);
            }
        }
    }
}
pub(super) fn compile_rules(
    record: &RawRecordSchema,
    regexes: &RegexPlans,
    dependencies: &[RawReferenceDataDependency],
    bindings: &ReferenceBindings<'_>,
) -> Result<Vec<CompiledRule>, Issue> {
    record
        .rules
        .iter()
        .map(|rule| compile_rule(rule, bindings, regexes, dependencies))
        .collect()
}
fn compile_rule(
    rule: &RawRule,
    bindings: &ReferenceBindings<'_>,
    regexes: &RegexPlans,
    dependencies: &[RawReferenceDataDependency],
) -> Result<CompiledRule, Issue> {
    if rule.assertions.is_empty() {
        return Err((
            Code::InvalidSchemaValue,
            "la regola richiede almeno un controllo".into(),
        ));
    }
    let when = compile_expr(&rule.when, bindings)?;
    let assertions = rule
        .assertions
        .iter()
        .map(|assertion| compile_assertion(assertion, bindings, regexes, dependencies))
        .collect::<Result<Vec<_>, _>>()?;
    let parts = rule_template::parse(&rule.message_template)
        .map_err(|message| (Code::InvalidSchemaValue, message.into()))?;
    if parts
        .iter()
        .any(|part| matches!(part, Part::Token(Token::FieldId | Token::FieldName)))
        && assertions
            .iter()
            .any(|assertion| assertion.primary_ref().is_none())
    {
        return Err((
            Code::InvalidSchemaValue,
            "i segnaposto del campo richiedono un campo principale in ogni controllo".into(),
        ));
    }
    Ok(CompiledRule {
        id: rule.id.clone().into(),
        when,
        assertions,
        error_code: rule.error_code.parse().map_err(|_| {
            (
                Code::InvalidDiagnosticCode,
                "codice di errore della regola non valido".into(),
            )
        })?,
        message_template: rule.message_template.clone().into(),
    })
}
fn compile_assertion(
    raw: &RawAssertion,
    bindings: &ReferenceBindings<'_>,
    regexes: &RegexPlans,
    dependencies: &[RawReferenceDataDependency],
) -> Result<CompiledAssertion, Issue> {
    let record = bindings.record;
    Ok(match raw {
        RawAssertion::FieldPresent { field } => {
            CompiledAssertion::FieldPresent(bindings.resolve(field)?)
        }
        RawAssertion::ConditionTrue { condition } => {
            CompiledAssertion::ConditionTrue(compile_expr(condition, bindings)?)
        }
        RawAssertion::Constraint { field, constraint } => CompiledAssertion::Constraint {
            field: bindings.resolve(field)?,
            constraint: compile_constraint(constraint, regexes, dependencies).map_err(|code| {
                (
                    code,
                    "vincolo della regola non supportato o non valido".into(),
                )
            })?,
        },
        RawAssertion::EqualsConcat { field, parts } => {
            if parts.is_empty() {
                return Err((
                    Code::InvalidSchemaValue,
                    "concat richiede almeno una parte".into(),
                ));
            }
            CompiledAssertion::EqualsConcat {
                field: bindings.resolve(field)?,
                parts: parts
                    .iter()
                    .map(|part| bindings.resolve(part))
                    .collect::<Result<_, _>>()?,
            }
        }
        RawAssertion::FieldCompare {
            left,
            operator,
            right,
            value_type,
        } => {
            let value_type = match value_type {
                RawMetadataBindingValueType::Bytes => ValueType::Bytes,
                RawMetadataBindingValueType::Integer => ValueType::Integer,
                RawMetadataBindingValueType::Date => ValueType::Date,
            };
            CompiledAssertion::FieldCompare {
                left: operand(left, value_type, bindings)?,
                operator: operator_plan(operator),
                right: operand(right, value_type, bindings)?,
                value_type,
            }
        }
        RawAssertion::DerivedCompare {
            derived_value,
            operator,
            value,
        } => {
            let (derived_index, kind) = crate::schema::derived::binding(record, derived_value)?;
            let operator = operator_plan(operator);
            match value {
                RawDerivedOperand::Literal(value) => CompiledAssertion::DerivedCompare {
                    derived_index,
                    operator,
                    value: crate::schema::derived::literal(value, kind)?,
                },
                RawDerivedOperand::Parameter(RawParameterRef { parameter }) => {
                    CompiledAssertion::DerivedCompareParameter {
                        derived_index,
                        operator,
                        parameter_index: bindings.compared_parameter(parameter)?,
                        field: match &record.derived_values[derived_value] {
                            RawDerived::Substring { source_ref, .. }
                            | RawDerived::CalendarQuarter { source_ref, .. } => {
                                Some(bindings.resolve(source_ref)?)
                            }
                            _ => None,
                        },
                    }
                }
            }
        }
        RawAssertion::SubstringEqualsDerivedYear {
            field,
            start,
            length,
            source_ref,
            source_format,
            year_digits,
        } => {
            let field = bindings.resolve(field)?;
            let range = source_range(*start, *length)
                .map_err(|code| (code, "intervallo non valido nel controllo dell’anno".into()))?;
            let year_digits = match year_digits {
                2 => YearDigits::Two,
                4 => YearDigits::Four,
                _ => {
                    return Err((
                        Code::InvalidTypeParameters,
                        "year_digits deve essere 2 o 4".into(),
                    ));
                }
            };
            let width = match bindings.field(&field)?.physical {
                RawPhysical::Numeric { length, .. }
                | RawPhysical::Alphanumeric { length, .. }
                | RawPhysical::Date { length, .. }
                | RawPhysical::Decimal { length, .. } => length,
            };
            let digits = match year_digits {
                YearDigits::Two => 2,
                YearDigits::Four => 4,
            };
            if range.len() != digits
                || range.end_exclusive()
                    > usize::try_from(width).map_err(|_| {
                        (
                            Code::RangeOverflow,
                            "lunghezza troppo grande nel controllo dell’anno".into(),
                        )
                    })?
            {
                return Err((
                    Code::InvalidTypeParameters,
                    "l’intervallo del controllo dell’anno deve corrispondere al campo e a year_digits".into(),
                ));
            }
            CompiledAssertion::SubstringEqualsDerivedYear {
                field,
                range,
                source: {
                    let source = bindings.resolve(source_ref)?;
                    if !matches!(bindings.field(&source)?.physical, RawPhysical::Date { .. }) {
                        return Err((
                            Code::ConstraintTypeMismatch,
                            "il controllo dell’anno richiede un campo data".into(),
                        ));
                    }
                    source
                },
                format: crate::schema::derived::date_format_plan(source_format),
                year_digits,
            }
        }
        RawAssertion::RecordExists { join } => CompiledAssertion::RecordExists {
            join_index: bindings.join(join)?.0,
        },
        RawAssertion::SetExists { join, predicate } => {
            bindings.require_sets()?;
            let (join_index, plan) = bindings.join(join)?;
            let target = bindings.target(plan.target_trace)?;
            // Predicates are explicitly local to the target, not nested joins.
            let predicate = compile_local_expr(predicate, target.record)?;
            let plans = crate::schema::derived::compile_scoped(&target)?;
            if !crate::schema::derived::expression_is_local(&predicate, &plans)? {
                return Err((
                    Code::UnsupportedConstruct,
                    "le condizioni su più record richiedono valori calcolati dello stesso tracciato".into(),
                ));
            }
            CompiledAssertion::SetExists {
                join_index,
                predicate,
            }
        }
    })
}
fn operand(
    raw: &RawOperand,
    kind: ValueType,
    bindings: &ReferenceBindings<'_>,
) -> Result<CompiledOperand, Issue> {
    let mismatch = || {
        (
            Code::ConstraintTypeMismatch,
            "un operando della regola non è compatibile con value_type".into(),
        )
    };
    Ok(match raw {
        RawOperand::Ref(reference) => {
            let field = bindings.resolve(reference)?;
            let compatible = match kind {
                ValueType::Bytes => true,
                ValueType::Integer => matches!(
                    bindings.field(&field)?.physical,
                    RawPhysical::Numeric { .. }
                ),
                ValueType::Date => {
                    matches!(bindings.field(&field)?.physical, RawPhysical::Date { .. })
                }
            };
            if !compatible {
                return Err(mismatch());
            }
            CompiledOperand::Field(field)
        }
        RawOperand::Literal(value) => CompiledOperand::Literal(match (kind, value) {
            (ValueType::Bytes, RawValue::Text(value)) => {
                CompiledValue::Bytes(value.as_bytes().to_vec())
            }
            (ValueType::Integer, RawValue::Integer(value)) => {
                CompiledValue::Integer(value.0.to_string().parse().map_err(|_| mismatch())?)
            }
            (ValueType::Date, RawValue::Text(value)) => CompiledValue::Date(
                DateLiteral::from_ddmmyyyy(value.as_bytes()).ok_or_else(|| {
                    (
                        Code::InvalidSchemaValue,
                        "data GGMMAAAA non valida nella regola".into(),
                    )
                })?,
            ),
            _ => return Err(mismatch()),
        }),
    })
}
