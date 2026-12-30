//! Regional layout (D-17..19). An immutable preview binds coordinates and
//! operator choices to one workbook snapshot. No note becomes a DSL rule.
use super::{CoordinateFormulaPolicy, ImportError, Sheet};
use crate::SchemaCompiler;
use crate::schema::raw::*;
use calamine::{Data, Reader, Xlsx};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{Cursor, Read},
    path::Path,
};

const HEAD: [&str; 7] = [
    "N",
    "Chiave",
    "Descrizione Campo",
    "LUNGH.",
    "POS. INIZ.",
    "TIPO",
    "OBB",
];

#[derive(Debug)]
pub struct StructuralWorkbook {
    sheet: String,
    column: u32,
    sha256: crate::Sha256Digest,
    traces: Vec<StructuralTrace>,
    cached: Vec<(u32, u32)>,
}
#[derive(Debug)]
pub struct StructuralTrace {
    pub id: String,
    pub name: String,
    pub fields: Vec<StructuralField>,
    row: u32,
}
#[derive(Debug)]
pub struct StructuralField {
    pub row: u32,
    pub id: String,
    pub name: String,
    pub start: u32,
    pub length: u32,
    pub key: bool,
    pub required: bool,
    pub conditional: bool,
    pub kind: Option<String>,
}

impl StructuralField {
    /// Position of the last byte. `read` has checked that it is a u32.
    pub fn last_byte(&self) -> u32 {
        self.start - 1 + self.length
    }
}

fn cell(sheet: &str, row: u32, column: u32, reason: &'static str) -> ImportError {
    ImportError::Cell {
        sheet: sheet.into(),
        row,
        column,
        reason,
    }
}
fn text(data: &Data) -> &str {
    match data {
        Data::String(s) => s.trim(),
        _ => "",
    }
}
fn heading(s: &str) -> Option<&str> {
    let mut words = s.split_whitespace();
    let token = words.next()?;
    let n = token.strip_suffix('.').unwrap_or(token);
    (words.next()?.eq_ignore_ascii_case("TRACCIATO")
        && n.split('.')
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())))
    .then_some(n)
}

// Find the seven adjacent headings by content. The SDO workbook repeats
// the header inside each section, whereas SIOC puts it above all sections.
fn header(sheet: &Sheet<'_>) -> Result<Option<(u32, u32)>, ImportError> {
    let Some((r, c)) = sheet.values.start() else {
        return Ok(None);
    };
    for (i, row) in sheet.values.rows().enumerate() {
        // An incomplete header is still a candidate. Anchor it to Chiave
        // when N is missing so the operator sees the actual first column.
        if row.iter().filter(|v| HEAD.contains(&text(v))).count() < 4 {
            continue;
        }
        let (y, x) = if let Some(j) = row.iter().position(|v| text(v) == "N") {
            super::absolute((r, c), i, j)?
        } else if let Some(j) = row.iter().position(|v| text(v) == "Chiave") {
            let (y, x) = super::absolute((r, c), i, j)?;
            return Err(sheet.error(y, x.saturating_sub(1).max(1), "intestazione N mancante"));
        } else {
            continue;
        };
        check_header(sheet, y, x)?;
        return Ok(Some((y, x)));
    }
    Ok(None)
}
/// Every section has to sit in the seven columns being read: one beside them
/// would be dropped without a word.
fn check_beside(sheet: &Sheet<'_>, x: u32) -> Result<(), ImportError> {
    let Some(start) = sheet.values.start() else {
        return Ok(());
    };
    for (i, row) in sheet.values.rows().enumerate() {
        let mut labels = Vec::new();
        for (j, value) in row.iter().enumerate() {
            let (y, column) = super::absolute(start, i, j)?;
            if (x..x + HEAD.len() as u32).contains(&column) {
                continue;
            }
            if HEAD.contains(&text(value)) {
                labels.push(column);
            }
            if heading(text(value)).is_some() || labels.len() == 4 {
                return Err(sheet.error(
                    y,
                    *labels.first().unwrap_or(&column),
                    "tracciato fuori dalle colonne del primo",
                ));
            }
        }
    }
    Ok(())
}
fn check_header(sheet: &Sheet<'_>, y: u32, x: u32) -> Result<(), ImportError> {
    for (i, name) in HEAD.iter().enumerate() {
        let col = x + i as u32;
        if sheet.text(y, col)?.map(str::trim) != Some(*name) {
            return Err(sheet.error(y, col, "intestazione mancante o fuori posizione"));
        }
    }
    Ok(())
}

impl StructuralWorkbook {
    pub fn traces(&self) -> &[StructuralTrace] {
        &self.traces
    }
    pub fn sheet(&self) -> &str {
        &self.sheet
    }
    pub fn type_column(&self) -> u32 {
        self.column + 5
    }
    pub fn cached_coordinates(&self) -> &[(u32, u32)] {
        &self.cached
    }

    pub fn read(path: &Path) -> Result<Self, ImportError> {
        // Bound the snapshot even if the file grows during the read.
        const MAX: u64 = 64 * 1024 * 1024;
        let invalid = || cell("—", 1, 1, "file XLSX illeggibile o danneggiato");
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("xlsx"))
        {
            return Err(cell("—", 1, 1, "è richiesto un file .xlsx"));
        }
        let mut bytes = Vec::new();
        // Opening a FIFO waits for a writer, so the kind is asked first, and
        // again on what was opened.
        let regular = |metadata: std::fs::Metadata| {
            if metadata.is_file() {
                Ok(metadata)
            } else {
                Err(invalid())
            }
        };
        regular(std::fs::metadata(path).map_err(ImportError::Io)?)?;
        let input = File::open(path).map_err(ImportError::Io)?;
        let metadata = regular(input.metadata().map_err(ImportError::Io)?)?;
        if metadata.len() > MAX {
            return Err(cell("—", 1, 1, "file XLSX oltre 64 MiB"));
        }
        input
            .take(MAX + 1)
            .read_to_end(&mut bytes)
            .map_err(ImportError::Io)?;
        if bytes.len() as u64 > MAX {
            return Err(cell("—", 1, 1, "file XLSX oltre 64 MiB"));
        }
        let mut book = Xlsx::new(Cursor::new(&bytes)).map_err(|_| invalid())?;
        if book.vba_project().map_err(|_| invalid())?.is_some() {
            return Err(ImportError::MacroWorkbook);
        }
        let mut found = None;
        let names = book.sheet_names();
        for name in &names {
            let fail = || cell(name, 1, 1, "foglio XLSX illeggibile");
            let values = book.worksheet_range(name).map_err(|_| fail())?;
            let formulas = book.worksheet_formula(name).map_err(|_| fail())?;
            let sheet = Sheet {
                name,
                values: &values,
                formulas: &formulas,
            };
            if let Some((row, col)) = header(&sheet)? {
                if found.is_some() {
                    return Err(sheet.error(row, col, "più fogli con tracciati"));
                }
                let mut preview = Self {
                    sheet: name.clone(),
                    column: col,
                    sha256: crate::Sha256Digest(Sha256::digest(&bytes).into()),
                    traces: vec![],
                    cached: vec![],
                };
                check_beside(&sheet, col)?;
                preview.sections(&sheet, row)?;
                found = Some(preview);
            }
        }
        found.ok_or_else(|| {
            cell(
                names.first().map_or("—", String::as_str),
                1,
                1,
                "foglio con intestazione dei tracciati assente",
            )
        })
    }

    fn sections(&mut self, sheet: &Sheet<'_>, header: u32) -> Result<(), ImportError> {
        let x = self.column;
        let mut ids = BTreeSet::new();
        let mut names = BTreeSet::new();
        let mut sections = BTreeSet::new();
        // One past the last byte: it exceeds u32 when the last byte is u32::MAX.
        let mut next = 1_u64;
        let value = |y: u32, c: u32| {
            sheet
                .values
                .get_value((y - 1, c - 1))
                .unwrap_or(&Data::Empty)
        };
        for y in 1..=sheet
            .values
            .end()
            .ok_or_else(|| sheet.error(1, x, "foglio vuoto"))?
            .0
            + 1
        {
            let n = text(value(y, x));
            if n == "N" {
                check_header(sheet, y, x)?;
                continue;
            }
            if let Some(id) = heading(n) {
                sheet.required_text(y, x)?;
                if !sections.insert(id) {
                    return Err(sheet.error(y, x, "tracciato duplicato"));
                }
                self.traces.push(StructuralTrace {
                    id: id.into(),
                    name: n.into(),
                    fields: vec![],
                    row: y,
                });
                ids.clear();
                names.clear();
                next = 1;
                continue;
            }
            if y < header
                && self.traces.is_empty()
                && [3, 4]
                    .iter()
                    .all(|d| matches!(value(y, x + d), Data::Empty))
            {
                continue;
            }
            // Ignore blank spacers and the regional footer only. A partial
            // field, including one missing its ID, must not disappear.
            if [0, 1, 3, 4, 5, 6].iter().all(|d| {
                matches!(value(y, x + d), Data::Empty) && sheet.formula(y, x + d).is_none()
            }) && (matches!(value(y, x + 2), Data::Empty)
                || text(value(y, x + 2)).starts_with("Ultimo aggiornamento:"))
            {
                continue;
            }
            let trace = self
                .traces
                .last_mut()
                .ok_or_else(|| sheet.error(y, x, "sezione TRACCIATO mancante"))?;
            let id = match value(y, x) {
                Data::String(_) => sheet.required_text(y, x)?.trim().to_owned(),
                Data::Float(v) if v.fract() == 0.0 && *v > 0.0 && *v <= u32::MAX as f64 => {
                    v.to_string()
                }
                Data::Int(v) if *v > 0 => v.to_string(),
                _ => return Err(sheet.error(y, x, "numero campo mancante o non valido")),
            };
            if id.is_empty() || sheet.formula(y, x).is_some() || !ids.insert(id.clone()) {
                return Err(sheet.error(y, x, "numero campo non valido o duplicato"));
            }
            let name = sheet.required_text(y, x + 2)?.trim();
            if name.is_empty() || !names.insert(name.to_lowercase()) {
                return Err(sheet.error(y, x + 2, "nome campo vuoto o duplicato"));
            }
            let key = match sheet.text(y, x + 1)?.map(str::trim) {
                None | Some("") => false,
                Some("X") => true,
                _ => return Err(sheet.error(y, x + 1, "Chiave richiede X o una cella vuota")),
            };
            let length = sheet
                .coordinate(y, x + 3, CoordinateFormulaPolicy::UseCachedValues)
                .map_err(|_| sheet.error(y, x + 3, "lunghezza non numerica o non intera"))?;
            let start = sheet
                .coordinate(y, x + 4, CoordinateFormulaPolicy::UseCachedValues)
                .map_err(|_| sheet.error(y, x + 4, "posizione non numerica o non intera"))?;
            if length == 0 {
                return Err(sheet.error(y, x + 3, "lunghezza nulla"));
            }
            let start_byte = u64::from(start);
            if start_byte != next {
                return Err(sheet.error(
                    y,
                    x + 4,
                    if start_byte < next {
                        "posizioni sovrapposte"
                    } else {
                        "buco tra posizioni"
                    },
                ));
            }
            next += u64::from(length);
            if next > u64::from(u32::MAX) + 1 {
                return Err(sheet.error(y, x + 3, "lunghezza eccessiva"));
            }
            for c in [x + 3, x + 4] {
                if sheet.formula(y, c).is_some() {
                    self.cached.push((y, c))
                }
            }
            let kind = match sheet.text(y, x + 5)?.map(str::trim) {
                None | Some("") => None,
                Some("AN" | "A") => Some("AN".into()),
                Some("N") => Some("N".into()),
                Some("Data" | "D") => Some("D".into()),
                _ => return Err(sheet.error(y, x + 5, "tipo non supportato")),
            };
            let presence = sheet.required_text(y, x + 6)?.trim();
            let required = match presence {
                "OBB" | "O" => true,
                "FAC" | "F" | "NBB" => false,
                _ => return Err(sheet.error(y, x + 6, "obbligatorietà non riconosciuta")),
            };
            trace.fields.push(StructuralField {
                row: y,
                id,
                name: name.into(),
                start,
                length,
                key,
                required,
                kind,
                conditional: presence == "NBB",
            });
        }
        if self.traces.is_empty() {
            return Err(sheet.error(header, x, "sezione TRACCIATO assente"));
        }
        for t in &self.traces {
            if !t.fields.iter().any(|f| f.key) {
                return Err(sheet.error(t.row, x + 1, "tracciato senza chiave X"));
            }
        }
        Ok(())
    }
}

impl StructuralWorkbook {
    /// Resolve only empty TIPO cells. Explicit workbook values cannot be
    /// replaced. The version is chosen against the caller's catalog snapshot.
    pub fn compile(
        &self,
        flow: &str,
        date: &str,
        versions: &[String],
        choices: &BTreeMap<u32, String>,
    ) -> Result<RawFlowSchema, ImportError> {
        let fail = |reason| cell(&self.sheet, 1, self.column, reason);
        if flow.is_empty()
            || flow.len() > 255
            || flow.trim() != flow
            || !crate::schema::repository::portable_component(flow)
        {
            return Err(fail("codice del flusso non valido"));
        }
        let Some(((year, month, day), "struttura", 1)) =
            crate::bundle_acquisition::convention(&format!("{date}.struttura.1"))
        else {
            return Err(fail("data normativa non valida"));
        };
        if year == 0
            || chrono::NaiveDate::from_ymd_opt(year.into(), month.into(), day.max(1).into())
                .is_none()
        {
            return Err(fail("data normativa non valida"));
        }
        let used: BTreeSet<_> = versions.iter().collect();
        let version = (1..=used.len() + 1)
            .map(|i| format!("{date}.struttura.{i}"))
            .find(|v| !used.contains(v))
            .ok_or_else(|| fail("versione non disponibile"))?;
        let mut remaining = choices.clone();
        let mut traces = Vec::new();
        for t in &self.traces {
            let mut fields = Vec::new();
            let mut keys = Vec::new();
            let mut record_length = 0;
            for f in &t.fields {
                let kind = match &f.kind {
                    Some(k) => k.clone(),
                    None => remaining.remove(&f.row).ok_or_else(|| {
                        cell(
                            &self.sheet,
                            f.row,
                            self.type_column(),
                            "indica il tipo mancante (AN, N o D)",
                        )
                    })?,
                };
                let start = f.start;
                let length = f.length;
                record_length = f.last_byte(); // checked while reading geometry
                let physical = match kind.as_str() {
                    "AN" => RawPhysical::Alphanumeric {
                        start,
                        length,
                        alignment: RawAlignment::RightPad {
                            fill_byte: b' ',
                            content_policy: RawAlignmentRightPadContentPolicy::StripTrailingFill,
                        },
                        lexical: RawLexical::EncodedText {},
                    },
                    "N" => RawPhysical::Numeric {
                        start,
                        length,
                        alignment: RawAlignment::LeftPad {
                            fill_byte: b'0',
                            content_policy: RawAlignmentLeftPadContentPolicy::PreserveWidth,
                        },
                        lexical: RawLexical::ByteSet {
                            allowed_bytes: (b'0'..=b'9').collect(),
                            lowercase_bytes: vec![],
                        },
                    },
                    "D" if length == 8 => RawPhysical::Date {
                        start,
                        length,
                        format: RawPhysicalDateFormat::Ddmmyyyy,
                        alignment: RawPhysicalDateAlignment {
                            kind: RawPhysicalDateAlignmentKind::Exact,
                        },
                    },
                    "D" => {
                        return Err(cell(
                            &self.sheet,
                            f.row,
                            self.column + 3,
                            "una data richiede 8 byte",
                        ));
                    }
                    _ => {
                        return Err(cell(
                            &self.sheet,
                            f.row,
                            self.type_column(),
                            "scegli AN, N o D",
                        ));
                    }
                };
                if f.key {
                    keys.push(f.id.clone())
                }
                fields.push(RawFieldSpec {
                    id: f.id.clone(),
                    name: f.name.clone(),
                    physical,
                    missing_value: RawMissing::Spaces {},
                    presence: RawPresence {
                        base: if f.required {
                            RawPresenceBase::Required
                        } else {
                            RawPresenceBase::Optional
                        },
                        required_if: vec![],
                        forbidden_if: vec![],
                    },
                    constraints: vec![],
                    regulatory_metadata: None,
                });
            }
            traces.push(RawRecordSchema {
                id: t.id.clone(),
                name: t.name.clone(),
                record_length,
                fields,
                record_key: RawRecordKey {
                    fields: keys,
                    uniqueness_scope: RawRecordKeyUniquenessScope::Trace,
                    error_code: "E_DUPLICATE_RECORD_KEY".into(),
                    when: None,
                },
                unique_keys: None,
                joins: vec![],
                identity: vec![],
                named_conditions: BTreeMap::new(),
                derived_values: BTreeMap::new(),
                repeated_groups: vec![],
                rules: vec![],
                documented_non_executable_rules: vec![],
            });
        }
        if let Some((&row, _)) = remaining.first_key_value() {
            return Err(cell(
                &self.sheet,
                row,
                self.type_column(),
                "la scelta è ammessa solo per un tipo mancante",
            ));
        }
        let conditional: Vec<_> = self
            .traces
            .iter()
            .flat_map(|t| &t.fields)
            .filter(|f| f.conditional)
            .map(|f| f.row)
            .collect();
        let mut raw = RawFlowSchema {
            schema_format_version: 1,
            flow_id: flow.into(),
            schema_version: version,
            regulatory_version: date.into(),
            source: BTreeMap::from([(
                "structural_xlsx".into(),
                json!({
                    "sha256":self.sha256, "sheet":self.sheet, "operator_types":choices,
                    "unverified_cached_coordinates":self.cached,
                    "conditional_presence_unchecked":conditional
                }),
            )]),
            encoding: RawEncodingSpec {
                mode: RawEncodingSpecMode::RuntimeRequired,
                position_unit: RawEncodingSpecPositionUnit::Byte,
                resolved: Some(RawResolvedEncoding::Utf8),
            },
            required_capabilities: vec![RawFlowSchemaRequiredCapabilitiesItem::LocalV1],
            parameters: vec![],
            reference_data: vec![],
            traces,
            persistence_policy: None,
        };
        // Compilation runs lint too. The transient adapter binding is never
        // serialized or carried into a later validation run.
        if let Err(error) = SchemaCompiler.compile(raw.clone()) {
            let issue = error
                .issues
                .iter()
                .find(|i| i.severity == crate::SchemaIssueSeverity::Error);
            let trace = issue
                .and_then(|i| i.trace_id.as_ref())
                .and_then(|id| self.traces.iter().find(|t| t.id == id.0));
            let row = trace.map_or(1, |t| {
                issue
                    .and_then(|i| i.field_id.as_ref())
                    .and_then(|id| t.fields.iter().find(|f| f.id == id.0))
                    .map_or(t.row, |f| f.row)
            });
            return Err(cell(
                &self.sheet,
                row,
                self.column,
                "schema non compilabile",
            ));
        }
        raw.encoding.resolved = None;
        Ok(raw)
    }
}
