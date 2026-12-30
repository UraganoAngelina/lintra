//! Current-submission join declarations. Full execution remains a later task.
use super::*;
use crate::JoinId;

pub(super) fn compile_joins(raw: &RawFlowSchema) -> Result<Vec<CompiledJoinSpec>, (Code, String)> {
    let mut ids = HashSet::new();
    let mut joins = vec![];
    for (source_index, source) in raw.traces.iter().enumerate() {
        for join in &source.joins {
            let invalid = |message: &str| (Code::InvalidSchemaValue, message.to_owned());
            if join.id.is_empty() || join.id.trim() != join.id || !ids.insert(&join.id) {
                return Err(invalid(
                    "gli ID dei collegamenti devono essere presenti, senza spazi ai bordi e unici nel flusso",
                ));
            }
            if !matches!(join.scope, RawJoinSpecScope::CurrentSubmission)
                && (raw.schema_format_version != 3
                    || !raw
                        .required_capabilities
                        .contains(&RawFlowSchemaRequiredCapabilitiesItem::HistoryExistenceV1))
            {
                return Err((
                    Code::UnsupportedConstruct,
                    "il collegamento allo storico richiede il formato 3 e l’esecuzione con archivio"
                        .into(),
                ));
            }
            if join
                .namespace_parameters
                .iter()
                .collect::<HashSet<_>>()
                .len()
                != join.namespace_parameters.len()
            {
                return Err(invalid(
                    "i parametri dell’organizzazione nel collegamento devono essere unici",
                ));
            }
            let namespace_parameters = join
                .namespace_parameters
                .iter()
                .map(|id| {
                    raw.parameters
                        .iter()
                        .position(|parameter| match parameter {
                            RawParameter::String {
                                id: parameter_id, ..
                            }
                            | RawParameter::Integer {
                                id: parameter_id, ..
                            } => parameter_id == id,
                        })
                        .ok_or((
                            Code::MissingParameterReference,
                            "un parametro dell’organizzazione nel collegamento non è dichiarato"
                                .into(),
                        ))
                })
                .collect::<Result<Vec<_>, _>>()?;
            let target_index = raw
                .traces
                .iter()
                .position(|target| target.id == join.target_trace)
                .ok_or((
                    Code::MissingTraceReference,
                    "il tracciato di destinazione del collegamento non esiste".into(),
                ))?;
            let target = &raw.traces[target_index];
            if join.source_fields.is_empty()
                || join.source_fields.len() != join.target_fields.len()
                || join.source_fields.iter().collect::<HashSet<_>>().len()
                    != join.source_fields.len()
                || join.target_fields.iter().collect::<HashSet<_>>().len()
                    != join.target_fields.len()
            {
                return Err(invalid(
                    "i campi del collegamento devono essere elenchi unici e di pari lunghezza",
                ));
            }
            let source_fields = join
                .source_fields
                .iter()
                .map(|id| index(source, id))
                .collect::<Result<Vec<_>, _>>()?;
            let target_fields = join
                .target_fields
                .iter()
                .map(|id| index(target, id))
                .collect::<Result<Vec<_>, _>>()?;
            let cardinality = match join.cardinality {
                RawJoinSpecCardinality::ZeroOrOne => JoinCardinality::ZeroOrOne,
                RawJoinSpecCardinality::ExactlyOne => JoinCardinality::ExactlyOne,
                RawJoinSpecCardinality::OneOrMany => JoinCardinality::OneOrMany,
                RawJoinSpecCardinality::ZeroOrMany => JoinCardinality::ZeroOrMany,
            };
            let on_missing_record = policy(&join.on_missing_record)?;
            let on_missing_trace = policy(&join.on_missing_trace)?;
            if matches!(
                cardinality,
                JoinCardinality::ExactlyOne | JoinCardinality::OneOrMany
            ) && (matches!(on_missing_record, RelatedPolicy::NotApplicable { .. })
                || matches!(on_missing_trace, RelatedPolicy::NotApplicable { .. }))
            {
                return Err(invalid(
                    "un collegamento obbligatorio non può ignorare un record mancante",
                ));
            }
            // An explicit existence rule on a complete empty target is decided:
            // Unknown belongs to an unavailable target, on_missing_trace.
            if matches!(
                cardinality,
                JoinCardinality::ExactlyOne | JoinCardinality::OneOrMany
            ) && matches!(on_missing_record, RelatedPolicy::Unknown { .. })
                && source.rules.iter().flat_map(|rule| &rule.assertions).any(
                    |assertion| matches!(assertion, RawAssertion::RecordExists { join: id } if *id == join.id),
                )
            {
                return Err(invalid(
                    "record_exists su un collegamento con almeno un record richiede una violazione quando il record manca",
                ));
            }
            if !raw
                .required_capabilities
                .contains(&RawFlowSchemaRequiredCapabilitiesItem::JoinsV1)
            {
                return Err((
                    Code::MissingCapability,
                    "il collegamento richiede joins.v1".into(),
                ));
            }
            if matches!(
                cardinality,
                JoinCardinality::OneOrMany | JoinCardinality::ZeroOrMany
            ) && !raw
                .required_capabilities
                .contains(&RawFlowSchemaRequiredCapabilitiesItem::JoinsSetsV1)
            {
                return Err((
                    Code::MissingCapability,
                    "un collegamento a più record richiede joins.sets.v1".into(),
                ));
            }
            let consensus = join
                .reduction
                .as_ref()
                .map(|reduction| {
                    if !raw
                        .required_capabilities
                        .contains(&RawFlowSchemaRequiredCapabilitiesItem::JoinsConsensusV1)
                    {
                        return Err((
                            Code::MissingCapability,
                            "il consenso richiede joins.consensus.v1".into(),
                        ));
                    }
                    if reduction.fields.is_empty()
                        || reduction.fields.iter().collect::<HashSet<_>>().len()
                            != reduction.fields.len()
                    {
                        return Err(invalid(
                            "i campi del consenso devono essere presenti e unici",
                        ));
                    }
                    Ok(ConsensusPlan {
                        fields: reduction
                            .fields
                            .iter()
                            .map(|id| index(target, id))
                            .collect::<Result<_, _>>()?,
                        include_if: crate::schema::expression::compile_local_expr(
                            &reduction.include_if,
                            target,
                        )?,
                        conflict_diagnostic: diagnostic(&reduction.diagnostic)?,
                    })
                })
                .transpose()?;
            joins.push(CompiledJoinSpec {
                id: JoinId(join.id.clone()),
                source_trace: source_index,
                target_trace: target_index,
                source_fields,
                target_fields,
                cardinality,
                scope: match join.scope {
                    RawJoinSpecScope::CurrentSubmission => JoinScope::CurrentSubmission,
                    RawJoinSpecScope::HistoryIncludingCurrent => JoinScope::HistoryIncludingCurrent,
                    RawJoinSpecScope::HistoryUnlessCurrent => JoinScope::HistoryUnlessCurrent,
                },
                namespace_parameters,
                on_missing_record,
                on_missing_trace,
                consensus,
            });
        }
    }
    Ok(joins)
}
/// A related diagnostic has no field of its own to name.
pub(super) fn check_unbound_templates(join: &CompiledJoinSpec) -> Result<(), (Code, String)> {
    use crate::schema::rule_template::{Part, Token, parse};
    for diagnostic in [
        Some(join.on_missing_record.diagnostic()),
        Some(join.on_missing_trace.diagnostic()),
        join.consensus
            .as_ref()
            .map(|plan| &plan.conflict_diagnostic),
    ]
    .into_iter()
    .flatten()
    {
        let parts = parse(&diagnostic.message_template)
            .map_err(|message| (Code::InvalidSchemaValue, message.into()))?;
        if parts
            .iter()
            .any(|part| matches!(part, Part::Token(Token::FieldId | Token::FieldName)))
        {
            return Err((
                Code::UnsupportedConstruct,
                "i segnaposto del campo nel messaggio del collegamento richiedono un campo esplicito".into(),
            ));
        }
    }
    Ok(())
}
pub(super) fn policy(raw: &RawRelatedPolicy) -> Result<RelatedPolicy, (Code, String)> {
    let diagnostic = diagnostic(&raw.diagnostic)?;
    Ok(match (&raw.policy, &raw.error_code) {
        (RawRelatedPolicyPolicy::Violation, Some(code)) => RelatedPolicy::Violation {
            diagnostic,
            error_code: code.parse().map_err(|_| {
                (
                    Code::InvalidDiagnosticCode,
                    "codice di errore del collegamento non valido".into(),
                )
            })?,
        },
        (RawRelatedPolicyPolicy::NotApplicable, None) => {
            RelatedPolicy::NotApplicable { diagnostic }
        }
        (RawRelatedPolicyPolicy::Unknown, None) => RelatedPolicy::Unknown { diagnostic },
        _ => {
            return Err((
                Code::InvalidSchemaValue,
                "error_code è ammesso solo con violation".into(),
            ));
        }
    })
}

fn diagnostic(raw: &RawDiagnostic) -> Result<RelatedDiagnostic, (Code, String)> {
    if raw.code.is_empty() || raw.code.trim() != raw.code || raw.message_template.is_empty() {
        return Err((
            Code::InvalidSchemaValue,
            "il messaggio del collegamento richiede codice e testo".into(),
        ));
    }
    crate::schema::rule_template::parse(&raw.message_template)
        .map_err(|message| (Code::InvalidSchemaValue, message.into()))?;
    Ok(RelatedDiagnostic {
        code: raw.code.as_str().into(),
        message_template: raw.message_template.as_str().into(),
    })
}

pub(super) fn compile_parameters(
    raw: &[RawParameter],
) -> Result<Vec<ParameterDefinition>, (Code, String)> {
    let mut ids = HashSet::new();
    raw.iter()
        .map(|parameter| {
            let id = match parameter {
                RawParameter::String { id, .. } | RawParameter::Integer { id, .. } => id,
            };
            if id.is_empty() || id.trim() != id || !ids.insert(id) {
                return Err((
                    Code::InvalidSchemaValue,
                    "gli ID dei parametri devono essere presenti, senza spazi ai bordi e unici"
                        .into(),
                ));
            }
            Ok(match parameter {
                RawParameter::String { id, allowed_values } => {
                    if allowed_values.is_empty()
                        || allowed_values.iter().any(String::is_empty)
                        || allowed_values.iter().collect::<HashSet<_>>().len()
                            != allowed_values.len()
                    {
                        return Err((
                            Code::InvalidSchemaValue,
                            "i valori ammessi del parametro devono essere testi non vuoti e unici"
                                .into(),
                        ));
                    }
                    ParameterDefinition::String {
                        id: id.as_str().into(),
                        allowed_values: allowed_values
                            .iter()
                            .map(|value| value.as_str().into())
                            .collect(),
                    }
                }
                RawParameter::Integer { id, min, max } => {
                    let invalid = || {
                        (
                            Code::InvalidSchemaValue,
                            "il parametro intero richiede min <= max".into(),
                        )
                    };
                    let min = min
                        .0
                        .to_string()
                        .parse::<IntegerLiteral>()
                        .map_err(|_| invalid())?;
                    let max = max
                        .0
                        .to_string()
                        .parse::<IntegerLiteral>()
                        .map_err(|_| invalid())?;
                    if min > max {
                        return Err(invalid());
                    }
                    ParameterDefinition::Integer {
                        id: id.as_str().into(),
                        min,
                        max,
                    }
                }
            })
        })
        .collect()
}
