"""Development-only DTO generation from the approved grammar; never a runtime compiler.

--write updates raw.rs; --check verifies reproducibility. Review generated changes.
Numeric/string bounds and cross-property conditions remain linter/compiler duties.
"""
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
# The latest grammar: each format only adds to the previous one (T-UR-201).
PATH = ROOT / 'docs/schema-authoring/flow-v3.schema.json'
SOURCE = PATH.read_text(encoding='utf-8')  # LF on every checkout, so the digest below is portable
GRAMMAR = json.loads(SOURCE)
NAMES = {key: 'Raw' + ''.join(s.title() for s in key.split('_')) for key in GRAMMAR['$defs']}
NAMES.update(trace='RawRecordSchema', field='RawFieldSpec', rule='RawRule',
             identity_binding='RawIdentitySpec', join='RawJoinSpec', encoding='RawEncodingSpec',
             unique_key='RawRecordKey',  # one key type: the compiler refuses `when` on `record_key`
             reference='RawReferenceDataDependency', expr='RawExpr', ref='RawRef')
# Shorter names for the inline objects of format 3.
POLICY = 'RawPersistence'
INLINE = {POLICY + 'NamespaceBindingsItem': 'RawNamespaceBinding',
          'RawNamespaceBindingComparison': 'RawNamespaceComparison',
          POLICY + 'CrossRunValidation': 'RawCrossRunValidation',
          'RawCrossRunValidationTracesItem': 'RawCrossRunTrace', 'RawCrossRunTraceMode': 'RawCrossRunMode',
          'RawCrossRunValidationContentIdentity': 'RawCrossRunContentIdentity',
          'RawAssertionDerivedCompareValue': 'RawDerivedOperand', 'RawDerivedOperandParameter': 'RawParameterRef'}
# Variant names of the untagged unions, in grammar order.
VARIANTS = {'RawRef': ('Local', 'External'), 'RawValue': ('Text', 'Integer'), 'RawDerivedOperand': ('Literal', 'Parameter')}
DEFINITIONS = []
ENUMS = {}
DERIVE = '#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]\n'


def pascal(s):
    operators = {'==': 'Eq', '!=': 'Ne', '<': 'Lt', '<=': 'Le', '>': 'Gt', '>=': 'Ge', '.': 'Dot'}
    return operators.get(s) or ''.join(x.title() for x in re.split(r'[^a-zA-Z0-9]+', s))


def field_name(s):
    return 'r#' + s if s in ('ref', 'type', 'match', 'const', 'in') else s


def string_enum(values, name):
    key = tuple(values)
    if key in ENUMS:
        return ENUMS[key]
    ENUMS[key] = name
    body = '\n'.join(f'    #[serde(rename = {json.dumps(v)})]\n    {pascal(v)},' for v in values)
    DEFINITIONS.append(DERIVE + f'pub enum {name} {{\n{body}\n}}\n')
    return name


def fields(node, name, exclude=()):
    lines = []
    required = node.get('required', [])
    for key, prop in node.get('properties', {}).items():
        if key in exclude:
            continue
        ty = rust_type(prop, name + pascal(key))
        if key == 'schema_format_version':
            ty = 'u32'
        if key not in required:
            lines.append('    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]')
            ty = f'Option<{ty}>'
        elif ty.startswith('Option<'):
            lines.append('    #[serde(deserialize_with = "required_option")]')
        elif ty.startswith('BTreeMap<'):
            lines.append('    #[serde(deserialize_with = "unique_map")]')
        lines.append(f'    pub {field_name(key)}: {ty},')
    if name == 'RawEncodingSpec':
        # Approved Rust-only runtime binding; not an authoring JSON property.
        lines.extend(['    /// Explicit adapter binding, never part of authoring JSON.', '    #[serde(skip)]', '    pub resolved: Option<RawResolvedEncoding>,'])
    return '\n'.join(lines)


def variant_fields(node, name, tag):
    # Enum fields inherit public accessibility, no visibility keyword allowed.
    return fields(node, name, (tag,)).replace('    pub ', '    ')


def alternatives(node):
    """Beside `properties`, `oneOf` only says which of them are required together: a linter duty."""
    return None if 'properties' in node else node.get('oneOf')


def emit(node, name):
    choices = alternatives(node)
    if choices:
        # Tagged kinds/types remain typed enums with strict per-variant fields.
        tag = next((key for key in ('kind', 'type') if all(
            isinstance(v.get('properties', {}).get(key, {}).get('const'), str) for v in choices)), None)
        if tag:
            body = []
            for choice in choices:
                value = choice['properties'][tag]['const']
                content = variant_fields(choice, name + pascal(value), tag)
                body.append(f'    #[serde(rename = "{value}")]\n    {pascal(value)} {{\n{content}\n    }},')
            DEFINITIONS.append(DERIVE + f'#[serde(tag = "{tag}", deny_unknown_fields)]\npub enum {name} {{\n' + '\n'.join(body) + '\n}\n')
        elif name in ('RawExpr', 'RawOperand'):
            body = []
            for choice in choices:
                key, prop = next(iter(choice['properties'].items()))
                body.append(f'    #[serde(rename = "{key}")]\n    {pascal(key)}({rust_type(prop, name + pascal(key))}),')
            DEFINITIONS.append(DERIVE + f'pub enum {name} {{\n' + '\n'.join(body) + '\n}\n')
        else:
            body = []
            for index, choice in enumerate(choices):
                if choice.get('type') == 'null':
                    continue
                label = VARIANTS[name][index] if name in VARIANTS else f'Variant{index + 1}'
                ty = rust_type(choice, name + label)
                body.append(f'    {label}({ty}),')
            DEFINITIONS.append(DERIVE + '#[serde(untagged)]\n' + f'pub enum {name} {{\n' + '\n'.join(body) + '\n}\n')
    elif node.get('type') == 'object' and 'properties' in node:
        content = fields(node, name)
        DEFINITIONS.append(DERIVE + '#[serde(deny_unknown_fields)]\n' + f'pub struct {name} {{\n{content}\n}}\n')
    else:
        ty = rust_type(node, name, inline=True)
        if ty != name:
            DEFINITIONS.append(f'pub type {name} = {ty};\n')
    return name


def rust_type(node, name, inline=False, in_array=False):
    if name == 'RawFlowSchemaEncoding':
        name = 'RawEncodingSpec'
    name = INLINE.get(name, name)
    if '$ref' in node:
        target = NAMES[node['$ref'].split('/')[-1]]
        return f'Box<{target}>' if target == 'RawExpr' and not in_array else target
    choices = alternatives(node)
    if choices:
        non_null = [v for v in choices if v.get('type') != 'null']
        if len(non_null) != len(choices):
            assert len(non_null) == 1
            return f'Option<{rust_type(non_null[0], name)}>'
        return emit(node, name)
    values = node.get('enum') or ([node['const']] if 'const' in node else None)
    if values and all(isinstance(v, str) for v in values):
        return string_enum(values, name)
    kind = node.get('type')
    if kind == 'string':
        return 'String'
    if kind == 'boolean' or isinstance(node.get('const'), bool):
        return 'bool'
    if kind == 'integer' or values and all(isinstance(v, int) for v in values):
        if node.get('maximum') == 255:
            return 'u8'
        if node.get('maximum') == 4294967295 or values:
            return 'u32'
        return 'RawInteger'
    if kind == 'array':
        return f'Vec<{rust_type(node["items"], name + "Item", in_array=True)}>'
    if kind == 'object':
        if 'properties' in node:
            return emit(node, name)
        extra = node.get('additionalProperties')
        return f'BTreeMap<String, {rust_type(extra, name + "Value")}>' if isinstance(extra, dict) else 'BTreeMap<String, Value>'
    raise ValueError((name, node))


HEADER = '''//! Raw format-1/2/3 DTO superset, generated from the approved flow-v3.schema.json.
//! Format-specific acceptance belongs to lint/compiler; raw data is not executable.
//! Not executable schemas: bounds, references and compatibility require lint/compile.
//! Regenerate using docs/verification/generate_raw_model.py --write.

use serde::{Deserialize, Deserializer, Serialize};
use serde::de::{Error, MapAccess, Visitor};
use serde_json::{Number, Value};
use std::{collections::BTreeMap, fmt, marker::PhantomData};

/// Adapter-supplied binding, excluded from authoring JSON and never inferred.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawResolvedEncoding {
    Utf8,
    Windows1252,
    Iso8859_1,
    Other(String),
}

/// Exact JSON integer, including values beyond i64/u64; no rounding via float.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Number", into = "Number")]
pub struct RawInteger(pub Number);

impl TryFrom<Number> for RawInteger {
    type Error = &'static str;
    fn try_from(number: Number) -> Result<Self, Self::Error> {
        let text = number.to_string();
        let digits = text.strip_prefix('-').unwrap_or(&text);
        if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
            Ok(Self(number))
        } else {
            Err("è richiesto un intero JSON senza decimali né esponente")
        }
    }
}
impl From<RawInteger> for Number {
    fn from(value: RawInteger) -> Self { value.0 }
}

fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}
fn required_option<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    Option::<T>::deserialize(d)
}
fn unique_map<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<BTreeMap<String, T>, D::Error> {
    struct Unique<T>(PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for Unique<T> {
        type Value = BTreeMap<String, T>;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str("un oggetto con chiavi uniche") }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut values = BTreeMap::new();
            while let Some((key, value)) = map.next_entry::<String, T>()? {
                if values.insert(key, value).is_some() { return Err(A::Error::custom("chiave duplicata")); }
            }
            Ok(values)
        }
    }
    d.deserialize_map(Unique(PhantomData))
}

/// A JSON object, never its positional form: the derived visitors would also
/// take an array of the right length, which the grammar forbids.
struct ObjectOnly<D>(D);
impl<'de, D: Deserializer<'de>> Deserializer<'de> for ObjectOnly<D> {
    type Error = D::Error;
    fn is_human_readable(&self) -> bool {
        self.0.is_human_readable()
    }
    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.0.deserialize_map(visitor)
    }
    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf
        option unit unit_struct newtype_struct seq tuple tuple_struct map struct enum
        identifier ignored_any
    }
}
/// The declared item, whose Deserialize goes through ObjectOnly.
macro_rules! object {
    ($(#[$attribute:meta])* pub $kind:ident $name:ident { $($body:tt)* }) => {
        #[derive(Debug, Clone, PartialEq, Eq, Serialize)]
        $(#[$attribute])*
        pub $kind $name { $($body)* }
        const _: () = {
            type Target = $name;
            #[derive(Deserialize)]
            #[serde(remote = "Target", expecting = "un oggetto JSON")]
            $(#[$attribute])*
            #[allow(dead_code)]
            $kind Object { $($body)* }
            impl<'de> Deserialize<'de> for $name {
                fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                    Object::deserialize(ObjectOnly(d))
                }
            }
        };
    };
}
'''


def objects(text):
    """Structs and tagged enums are JSON objects: wrap them once formatted."""
    return re.sub(
        r'^#\[derive\(Debug, Clone, PartialEq, Eq, Serialize, Deserialize\)\]\n'
        r'(#\[serde\((?:tag = "\w+", )?deny_unknown_fields\)\]\npub (?:struct|enum) \w+ \{\n.*?^\}\n)',
        r'object! {\n\1}\n', text, flags=re.M | re.S)


def main():
    referenced = set(re.findall(r'"\$ref": "#/\$defs/([^"]+)"', SOURCE))
    for key, node in GRAMMAR['$defs'].items():
        if key in referenced and key != 'record_key':  # contained in unique_key
            emit(node, NAMES[key])
    emit(GRAMMAR, 'RawFlowSchema')
    text = HEADER + '\n// Grammar SHA-256: ' + hashlib.sha256(SOURCE.encode()).hexdigest() + '\n\n' + '\n'.join(DEFINITIONS)
    text += '\n#[cfg(test)]\n#[path = "raw_tests.rs"]\nmod tests;\n'
    formatted = subprocess.run(['rustfmt', '--edition', '2024', '--emit', 'stdout'], input=text, encoding='utf-8', capture_output=True, check=True).stdout
    formatted = objects(formatted)
    output = ROOT / 'src/schema/raw.rs'
    if sys.argv[1:] == ['--write']:
        output.write_bytes(formatted.encode())
    else:
        assert sys.argv[1:] == ['--check']
        assert output.read_text(encoding='utf-8') == formatted, 'raw.rs differs from approved grammar generation'
    print('PASS: reproducible format-1/2/3 DTO superset; format acceptance remains in lint/compiler')


if __name__ == '__main__':
    main()
