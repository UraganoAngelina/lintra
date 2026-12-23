//! Collision-safe owned tuples of explicitly extracted logical byte values.
use crate::{
    CompiledRecordSchema, FieldId, LogicalValueError, RecordView, is_missing, logical_value,
};
use std::{collections::TryReserveError, error::Error, fmt};

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct JoinKey(Vec<u8>);
impl JoinKey {
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}
impl fmt::Debug for JoinKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JoinKey")
            .field("encoded_length", &self.0.len())
            .finish_non_exhaustive()
    }
}
#[derive(Debug)]
pub enum JoinKeyError {
    EmptyFields,
    InvalidFieldIndex(usize),
    FieldUnavailable(FieldId),
    MissingComponent(FieldId),
    Logical(LogicalValueError),
    LengthOverflow,
    Allocation(TryReserveError),
}
impl fmt::Display for JoinKeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::EmptyFields => "la chiave di collegamento richiede almeno un campo",
            Self::InvalidFieldIndex(_) => "campo non valido nella chiave di collegamento",
            Self::FieldUnavailable(_) => "componente della chiave di collegamento non disponibile",
            Self::MissingComponent(_) => "componente della chiave di collegamento mancante",
            Self::Logical(_) => "estrazione della chiave di collegamento non riuscita",
            Self::LengthOverflow => "chiave di collegamento troppo lunga",
            Self::Allocation(_) => "memoria insufficiente per la chiave di collegamento",
        })
    }
}
impl Error for JoinKeyError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Logical(e) => Some(e),
            Self::Allocation(e) => Some(e),
            _ => None,
        }
    }
}
fn component<'record>(
    record: &RecordView<'record>,
    index: usize,
    schema: &CompiledRecordSchema,
) -> Result<&'record [u8], JoinKeyError> {
    let field = schema
        .fields()
        .get(index)
        .ok_or(JoinKeyError::InvalidFieldIndex(index))?;
    let value = record
        .field(field)
        .ok_or_else(|| JoinKeyError::FieldUnavailable(field.id().clone()))?;
    if is_missing(field.missing_value_policy(), value.as_bytes()) {
        return Err(JoinKeyError::MissingComponent(field.id().clone()));
    }
    logical_value(&field.alignment(), value)
        .map(|value| value.as_bytes())
        .map_err(JoinKeyError::Logical)
}

/// Eight-byte big-endian length then original bytes per component. Lengths are
/// byte counts, independent of host pointer width/endianness or text encoding.
/// Missing data remains a typed outcome, never an invented empty key component.
pub fn build_join_key(
    record: &RecordView<'_>,
    fields: &[usize],
    schema: &CompiledRecordSchema,
) -> Result<JoinKey, JoinKeyError> {
    build_join_key_from_components(fields.iter().map(|&index| component(record, index, schema)))
}

/// Share the exact v1 length frames with compiler-bound persistence projections.
/// Two immutable traversals avoid cloning source values or maintaining a second
/// tuple protocol. A zero-length value still has its eight-byte frame; only an
/// empty list of fields is rejected here.
pub(crate) fn build_join_key_from_components<'a>(
    components: impl Iterator<Item = Result<&'a [u8], JoinKeyError>> + Clone,
) -> Result<JoinKey, JoinKeyError> {
    let mut length = 0usize;
    for value in components.clone() {
        let value = value?;
        u64::try_from(value.len()).map_err(|_| JoinKeyError::LengthOverflow)?;
        length = length
            .checked_add(8)
            .and_then(|length| length.checked_add(value.len()))
            .ok_or(JoinKeyError::LengthOverflow)?;
    }
    if length == 0 {
        return Err(JoinKeyError::EmptyFields);
    }
    let mut encoded = Vec::new();
    encoded
        .try_reserve_exact(length)
        .map_err(JoinKeyError::Allocation)?;
    for value in components {
        let value = value?;
        let length = u64::try_from(value.len()).map_err(|_| JoinKeyError::LengthOverflow)?;
        encoded.extend_from_slice(&length.to_be_bytes());
        encoded.extend_from_slice(value);
    }
    Ok(JoinKey(encoded))
}
