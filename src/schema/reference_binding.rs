//! Compile-time reference binding, with explicit local or flow context.
use super::{compiled::*, linter::SchemaIssueCode as Code, raw::*};
use crate::{FieldId, JoinId};
type Issue = (Code, String);

pub(crate) struct ReferenceBindings<'a> {
    pub record: &'a RawRecordSchema,
    flow: Option<(&'a RawFlowSchema, &'a [CompiledJoinSpec], usize)>,
}
impl<'a> ReferenceBindings<'a> {
    pub(crate) fn require_sets(&self) -> Result<(), Issue> {
        let Some((flow, _, _)) = self.flow else {
            return Err((
                Code::UnsupportedConstruct,
                "i controlli su più record richiedono un collegamento fra tracciati".into(),
            ));
        };
        if !flow
            .required_capabilities
            .contains(&RawFlowSchemaRequiredCapabilitiesItem::JoinsSetsV1)
        {
            return Err((
                Code::MissingCapability,
                "set_exists richiede joins.sets.v1".into(),
            ));
        }
        Ok(())
    }
    /// Index of a declared integer parameter for a comparison in a rule.
    pub(crate) fn compared_parameter(&self, id: &str) -> Result<usize, Issue> {
        let Some((flow, _, _)) = self.flow.filter(|(f, _, _)| f.schema_format_version == 3) else {
            return Err((
                Code::UnsupportedConstruct,
                "il confronto con un parametro dell’invio richiede il formato 3".into(),
            ));
        };
        if !flow
            .required_capabilities
            .contains(&RawFlowSchemaRequiredCapabilitiesItem::ParametersCompareV1)
        {
            return Err((
                Code::MissingCapability,
                "il confronto con un parametro dell’invio richiede parameters.compare.v1".into(),
            ));
        }
        flow.parameters
            .iter()
            .position(|p| matches!(p, RawParameter::Integer { id: declared, .. } if declared == id))
            .ok_or((
                Code::InvalidSchemaValue,
                "il confronto richiede un parametro intero dichiarato".into(),
            ))
    }
    pub(crate) fn local(record: &'a RawRecordSchema) -> Self {
        Self { record, flow: None }
    }
    pub(crate) fn cross(
        flow: &'a RawFlowSchema,
        source: usize,
        joins: &'a [CompiledJoinSpec],
    ) -> Result<Self, Issue> {
        let record = flow.traces.get(source).ok_or((
            Code::InternalCompilerInvariant,
            "tracciato di origine non coerente".into(),
        ))?;
        Ok(Self {
            record,
            flow: Some((flow, joins, source)),
        })
    }
    pub(crate) fn join(&self, id: &str) -> Result<(usize, &'a CompiledJoinSpec), Issue> {
        let (_, joins, source) = self.flow.ok_or((
            Code::UnsupportedConstruct,
            "il collegamento richiede una regola fra tracciati".into(),
        ))?;
        let (index, join) = joins
            .iter()
            .enumerate()
            .find(|(_, join)| join.id.0 == id)
            .ok_or((
                Code::InvalidSchemaValue,
                "il collegamento indicato non è dichiarato".into(),
            ))?;
        if join.source_trace != source {
            return Err((
                Code::InvalidSchemaValue,
                "il collegamento indicato appartiene a un altro tracciato".into(),
            ));
        }
        Ok((index, join))
    }
    pub(crate) fn target(&self, trace: usize) -> Result<Self, Issue> {
        let (flow, joins, _) = self.flow.ok_or((
            Code::UnsupportedConstruct,
            "la condizione sul tracciato collegato richiede una regola fra tracciati".into(),
        ))?;
        Self::cross(flow, trace, joins)
    }
    pub(crate) fn resolve(&self, reference: &RawRef) -> Result<ResolvedFieldRef, Issue> {
        match reference {
            RawRef::Local(reference) => {
                let field_index = self
                    .record
                    .fields
                    .iter()
                    .position(|field| field.id == reference.field)
                    .ok_or((
                        Code::MissingFieldReference,
                        "il campo della condizione non esiste nel tracciato".into(),
                    ))?;
                Ok(ResolvedFieldRef::Local {
                    field_index,
                    field_id: FieldId(reference.field.clone()),
                })
            }
            RawRef::External(reference) => {
                let (join_index, join) = self.join(&reference.join)?;
                let (flow, _, _) = self.flow.ok_or((
                    Code::InternalCompilerInvariant,
                    "manca il flusso per il campo di un altro tracciato".into(),
                ))?;
                let trace = flow.traces.get(join.target_trace).ok_or((
                    Code::MissingTraceReference,
                    "il tracciato collegato non esiste".into(),
                ))?;
                if trace.id != reference.trace {
                    return Err((
                        Code::InvalidSchemaValue,
                        "il campo esterno non corrisponde al suo collegamento".into(),
                    ));
                }
                let field_index = trace
                    .fields
                    .iter()
                    .position(|field| field.id == reference.field)
                    .ok_or((
                        Code::MissingFieldReference,
                        "il campo esterno della condizione non esiste".into(),
                    ))?;
                if let Some(consensus) = &join.consensus {
                    if !consensus.fields.contains(&field_index) {
                        return Err((
                            Code::UnsupportedConstruct,
                            "il campo esterno non fa parte del consenso".into(),
                        ));
                    }
                } else if matches!(
                    join.cardinality,
                    JoinCardinality::OneOrMany | JoinCardinality::ZeroOrMany
                ) {
                    return Err((
                        Code::UnsupportedConstruct,
                        "un campo preso da più record richiede il consenso".into(),
                    ));
                }
                Ok(ResolvedFieldRef::External {
                    trace_index: join.target_trace,
                    field_index,
                    field_id: FieldId(reference.field.clone()),
                    join_index,
                    join_id: JoinId(reference.join.clone()),
                })
            }
        }
    }
    pub(crate) fn field(&self, reference: &ResolvedFieldRef) -> Result<&'a RawFieldSpec, Issue> {
        let (record, index, id) = match reference {
            ResolvedFieldRef::Local {
                field_index,
                field_id,
            } => (self.record, *field_index, field_id),
            ResolvedFieldRef::External {
                trace_index,
                field_index,
                field_id,
                ..
            } => {
                let (flow, _, _) = self.flow.ok_or((
                    Code::UnsupportedConstruct,
                    "il campo esterno richiede l’intero flusso".into(),
                ))?;
                (
                    flow.traces.get(*trace_index).ok_or((
                        Code::MissingTraceReference,
                        "il tracciato esterno non esiste".into(),
                    ))?,
                    *field_index,
                    field_id,
                )
            }
        };
        record
            .fields
            .get(index)
            .filter(|field| field.id == id.0)
            .ok_or((
                Code::InternalCompilerInvariant,
                "dati del campo non coerenti".into(),
            ))
    }
}
