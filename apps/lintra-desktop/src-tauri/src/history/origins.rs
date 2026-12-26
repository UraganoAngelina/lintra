//! C1 origins, trace omissions and PROCEED consent of the next historical
//! snapshot run (U-CAD-04, G-CADUI1; contract `docs/migration/ipc-v1/HISTORY.md`).
//!
//! The list of origins to attest is a by-product of a snapshot run
//! (`validate_snapshot_with_missing_origins`): the run publishes it here with
//! the traces it found absent, and the next run takes back the attestations
//! and the consent. The run is `history/run.rs` (U-CAD-05); before a run on
//! the verified archive every list is empty.
//!
//! Invariants:
//! - correlation values never cross the IPC: the renderer sees an opaque
//!   `origin_ref`, the join and source trace IDs of the schema and the input
//!   lines that cite the event. The values appear only in the native
//!   confirmation Rust opens before an attestation (author decision, 7
//!   December 2026);
//! - an attestation is built by the core from the listed entity's own
//!   correlation (`MissingHistoricalOrigin::attest`), never from renderer
//!   values: it cannot name another event. The evidence document is chosen
//!   in a native dialog, read by Rust and must match the SHA-256 the operator
//!   declared; no file loaded as key is ever read as evidence;
//! - everything is bound to the verified archive and to the run scope
//!   (namespace, period) the run published; another archive, key or scope
//!   drops every attestation and consent;
//! - an origin after the run's period is refused before any dialog;
//! - the PROCEED consent names exactly the traces the run found absent, as
//!   Rust computed them, and requires the literal confirmation `PROCEED`.
//!   It never makes a run Complete: the core keeps such a run Partial and
//!   Unknown rules never approvable.
use super::hex32;
use crate::configuration::fields;
use crate::ipc::{self, ErrorCode};
use lintra::{
    HistoricalOriginAttestation, MissingHistoricalOrigin, MissingTraceProceedConsent, Sha256Digest,
    TraceId,
};
use serde_json::{Map, Value, json};
use std::{
    io::Read,
    path::{Path, PathBuf},
    time::SystemTime,
};

/// Entries per page, as the diagnostic detail pages.
const PAGE: usize = 64;
/// Input lines shown per event; `line_count` gives the total.
const SHOWN_LINES: usize = 8;
/// Longest evidence reference or responsible accepted on the wire.
const MAX_TEXT: usize = 256;
/// Largest evidence document read to verify its hash; bounds memory only.
const MAX_DOCUMENT: u64 = 64 * 1024 * 1024;
/// Exact confirmation of the omission consent.
const PROCEED: &str = "PROCEED";

/// Native dialogs of an attestation, opened by Rust on the GUI thread.
pub(crate) trait EvidenceDialogs {
    fn evidence_document(&self) -> Result<Option<PathBuf>, ErrorCode>;
    /// `Ok(true)` only on an explicit confirmation; Annulla is the default.
    fn confirm_origin(&self, title: &str, message: &str) -> Result<bool, ErrorCode>;
}

fn text(payload: &Map<String, Value>, name: &str) -> Result<String, ErrorCode> {
    payload
        .get(name)
        .and_then(Value::as_str)
        .filter(|t| !t.trim().is_empty() && t.len() <= MAX_TEXT && !t.chars().any(char::is_control))
        .map(str::to_owned)
        .ok_or(ErrorCode::InvalidMessage)
}

fn number(payload: &Map<String, Value>, name: &str, range: (u64, u64)) -> Result<u64, ErrorCode> {
    payload
        .get(name)
        .and_then(Value::as_u64)
        .filter(|n| (range.0..=range.1).contains(n))
        .ok_or(ErrorCode::InvalidMessage)
}

fn sha256(value: &Value) -> Result<Sha256Digest, ErrorCode> {
    let text = value
        .as_str()
        .filter(|s| s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
        .ok_or(ErrorCode::InvalidMessage)?;
    let mut digest = [0u8; 32];
    for (byte, pair) in digest.iter_mut().zip(text.as_bytes().chunks(2)) {
        let pair = std::str::from_utf8(pair).map_err(|_| ErrorCode::InvalidMessage)?;
        *byte = u8::from_str_radix(pair, 16).map_err(|_| ErrorCode::InvalidMessage)?;
    }
    Ok(Sha256Digest(digest))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn nonce() -> Result<String, ErrorCode> {
    let mut nonce = [0u8; 16];
    getrandom::fill(&mut nonce).map_err(|_| ErrorCode::TechnicalFailure)?;
    Ok(hex(&nonce))
}

pub(crate) enum OriginsRequest {
    Page {
        archive_ref: String,
        offset: usize,
    },
    Attest {
        archive_ref: String,
        origin_ref: String,
        year: u16,
        quarter: u8,
        reference: String,
        responsible: String,
        evidence: Sha256Digest,
    },
    Withdraw {
        archive_ref: String,
        origin_ref: String,
    },
    Omissions {
        archive_ref: String,
    },
    Consent {
        archive_ref: String,
        omission_ref: String,
        confirmation: String,
    },
}
impl OriginsRequest {
    pub(crate) fn decode(operation: &str, payload: &Map<String, Value>) -> Result<Self, ErrorCode> {
        ipc::version(payload)?;
        let archive_ref = || hex32(&payload["archive_ref"]);
        match operation {
            "history_origins_page" => {
                fields(payload, &["archive_ref", "offset"])?;
                let offset = payload["offset"]
                    .as_str()
                    .filter(|s| {
                        // Canonical decimal, as the client sends it.
                        (*s == "0" || !s.starts_with('0')) && s.bytes().all(|b| b.is_ascii_digit())
                    })
                    .and_then(|s| s.parse().ok())
                    .ok_or(ErrorCode::InvalidMessage)?;
                Ok(Self::Page {
                    archive_ref: archive_ref()?,
                    offset,
                })
            }
            "history_origin_attest" => {
                fields(
                    payload,
                    &[
                        "archive_ref",
                        "origin_ref",
                        "year",
                        "quarter",
                        "reference",
                        "responsible",
                        "evidence_sha256",
                    ],
                )?;
                Ok(Self::Attest {
                    archive_ref: archive_ref()?,
                    origin_ref: hex32(&payload["origin_ref"])?,
                    // The core's period domain, refused here as a malformed DTO.
                    year: number(payload, "year", (1, 9999))? as u16,
                    quarter: number(payload, "quarter", (1, 4))? as u8,
                    reference: text(payload, "reference")?,
                    responsible: text(payload, "responsible")?,
                    evidence: sha256(&payload["evidence_sha256"])?,
                })
            }
            "history_origin_withdraw" => {
                fields(payload, &["archive_ref", "origin_ref"])?;
                Ok(Self::Withdraw {
                    archive_ref: archive_ref()?,
                    origin_ref: hex32(&payload["origin_ref"])?,
                })
            }
            "history_omissions_state" => {
                fields(payload, &["archive_ref"])?;
                Ok(Self::Omissions {
                    archive_ref: archive_ref()?,
                })
            }
            "history_omissions_consent" => {
                fields(payload, &["archive_ref", "omission_ref", "confirmation"])?;
                Ok(Self::Consent {
                    archive_ref: archive_ref()?,
                    omission_ref: hex32(&payload["omission_ref"])?,
                    confirmation: payload["confirmation"]
                        .as_str()
                        .filter(|c| c.len() <= MAX_TEXT)
                        .map(str::to_owned)
                        .ok_or(ErrorCode::InvalidMessage)?,
                })
            }
            _ => Err(ErrorCode::UnknownOperation),
        }
    }
    fn archive_ref(&self) -> &str {
        match self {
            Self::Page { archive_ref, .. }
            | Self::Attest { archive_ref, .. }
            | Self::Withdraw { archive_ref, .. }
            | Self::Omissions { archive_ref }
            | Self::Consent { archive_ref, .. } => archive_ref,
        }
    }
}

struct Attested {
    attestation: HistoricalOriginAttestation,
    year: u16,
    quarter: u8,
    reference: String,
    responsible: String,
    evidence: String,
}
struct Entry {
    origin_ref: String,
    missing: MissingHistoricalOrigin,
    attested: Option<Attested>,
}
struct Omissions {
    omission_ref: String,
    traces: Vec<TraceId>,
    consent: Option<MissingTraceProceedConsent>,
}
/// What one run published, for the archive and scope it ran on.
struct Run {
    archive_ref: String,
    scope: String,
    year: u16,
    quarter: u8,
    entries: Vec<Entry>,
    omissions: Option<Omissions>,
}

/// Origins and consent of the next run in this instance. `Preflight` drops
/// it with the archive, so a new key or archive starts empty.
#[derive(Default)]
pub(crate) struct Origins {
    run: Option<Run>,
    /// Documents attested since the last `take_documents`, captured as the
    /// file read: an approval never writes over one (Codex U-CAD-06 R1-01).
    documents: Vec<lintra::ProtectedInput>,
}

impl Origins {
    /// Hands over the documents attested since the last call; the preflight
    /// keeps them for the whole instance, as it keeps the key files.
    pub(crate) fn take_documents(&mut self) -> Vec<lintra::ProtectedInput> {
        std::mem::take(&mut self.documents)
    }
    /// Publishes what a run on `archive_ref` and `scope` (namespace and
    /// period, as the run binds them) left open. Another archive or scope
    /// drops every attestation and consent first. Attestations of the same
    /// scope stay, since the run used them; a consent stays only while the
    /// absent traces are exactly the same. Every reference is minted anew,
    /// kept data included: a reference of an earlier publication is stale
    /// (Codex U-CAD-04 R1-03).
    pub(crate) fn publish(
        &mut self,
        archive_ref: &str,
        scope: &str,
        period: (u16, u8),
        missing: Vec<MissingHistoricalOrigin>,
        mut absent: Vec<TraceId>,
    ) -> Result<(), ErrorCode> {
        absent.sort_by(|a, b| a.0.cmp(&b.0));
        absent.dedup();
        let same = |run: &Run| {
            run.archive_ref == archive_ref
                && run.scope == scope
                && (run.year, run.quarter) == period
        };
        let (mut entries, omissions) = match self.run.take().filter(same) {
            Some(run) => (run.entries, run.omissions),
            None => (Vec::new(), None),
        };
        entries.retain(|e| e.attested.is_some());
        for entry in &mut entries {
            entry.origin_ref = nonce()?;
        }
        for missing in missing {
            entries.push(Entry {
                origin_ref: nonce()?,
                missing,
                attested: None,
            });
        }
        let omissions = match omissions.filter(|o| o.traces == absent) {
            Some(kept) => Some(Omissions {
                omission_ref: nonce()?,
                ..kept
            }),
            None if absent.is_empty() => None,
            None => Some(Omissions {
                omission_ref: nonce()?,
                traces: absent,
                consent: None,
            }),
        };
        self.run = Some(Run {
            archive_ref: archive_ref.to_owned(),
            scope: scope.to_owned(),
            year: period.0,
            quarter: period.1,
            entries,
            omissions,
        });
        Ok(())
    }

    fn bound(&self, archive_ref: &str, scope: &str) -> Option<&Run> {
        self.run
            .as_ref()
            .filter(|r| r.archive_ref == archive_ref && r.scope == scope)
    }

    /// Attestations the next run of this archive and scope must carry.
    pub(crate) fn attestations(
        &self,
        archive_ref: &str,
        scope: &str,
    ) -> Vec<HistoricalOriginAttestation> {
        self.bound(archive_ref, scope)
            .into_iter()
            .flat_map(|r| &r.entries)
            .filter_map(|e| e.attested.as_ref().map(|a| a.attestation.clone()))
            .collect()
    }

    /// The PROCEED consent for the absent traces of that run, if given.
    pub(crate) fn consent(
        &self,
        archive_ref: &str,
        scope: &str,
    ) -> Option<MissingTraceProceedConsent> {
        self.bound(archive_ref, scope)?
            .omissions
            .as_ref()?
            .consent
            .clone()
    }

    /// `current` is the reference of the verified archive, if any: a request
    /// naming another one is stale, whatever was published.
    pub(crate) fn dispatch(
        &mut self,
        request: OriginsRequest,
        request_id: &str,
        current: Option<&str>,
        dialogs: &dyn EvidenceDialogs,
        is_key: &dyn Fn(&Path) -> bool,
        now: SystemTime,
    ) -> Result<Vec<u8>, ErrorCode> {
        let archive_ref = request.archive_ref().to_owned();
        if current != Some(archive_ref.as_str()) {
            return Err(ErrorCode::StaleContext);
        }
        let run = self.run.as_mut().filter(|r| r.archive_ref == archive_ref);
        let payload = match request {
            OriginsRequest::Page { offset, .. } => page(run.as_deref(), &archive_ref, offset),
            OriginsRequest::Omissions { .. } => omissions_dto(run.as_deref(), &archive_ref),
            OriginsRequest::Consent {
                omission_ref,
                confirmation,
                ..
            } => {
                let run = run.ok_or(ErrorCode::StaleContext)?;
                let omissions = run
                    .omissions
                    .as_mut()
                    .filter(|o| o.omission_ref == omission_ref)
                    .ok_or(ErrorCode::StaleContext)?;
                if confirmation != PROCEED {
                    let mut answer = omissions_dto(Some(run), &archive_ref);
                    answer["rejection"] = json!("confirmation_mismatch");
                    return ipc::response(request_id, answer);
                }
                omissions.consent = Some(
                    MissingTraceProceedConsent::new(omissions.traces.clone(), now.into())
                        .map_err(|_| ErrorCode::TechnicalFailure)?,
                );
                omissions_dto(Some(run), &archive_ref)
            }
            OriginsRequest::Withdraw { origin_ref, .. } => {
                let entry = entry(run, &origin_ref)?;
                if entry.attested.take().is_none() {
                    return Err(ErrorCode::InvalidState);
                }
                json!({"schemaVersion":1,"origin_ref":origin_ref,"outcome":"withdrawn","rejection":null})
            }
            OriginsRequest::Attest {
                origin_ref,
                year,
                quarter,
                reference,
                responsible,
                evidence,
                ..
            } => {
                let run = run.ok_or(ErrorCode::StaleContext)?;
                let period = (run.year, run.quarter);
                let entry = entry(Some(run), &origin_ref)?;
                if entry.attested.is_some() {
                    return Err(ErrorCode::InvalidState);
                }
                let answer = |outcome: &str, rejection: Option<&str>| {
                    json!({"schemaVersion":1,"origin_ref":origin_ref,"outcome":outcome,
                        "rejection":rejection})
                };
                if (year, quarter) > period {
                    return ipc::response(request_id, answer("rejected", Some("period_after_run")));
                }
                let Some(path) = dialogs.evidence_document()? else {
                    return ipc::response(request_id, answer("cancelled", None));
                };
                let (document, identity) = match read_evidence(&path, is_key) {
                    Ok(read) => read,
                    Err(reason) => {
                        return ipc::response(request_id, answer("rejected", Some(reason)));
                    }
                };
                let Ok(attestation) = entry.missing.attest(
                    year,
                    quarter,
                    reference.clone(),
                    responsible.clone(),
                    now,
                    &document,
                    evidence.clone(),
                ) else {
                    // Period, texts and size were checked above: what is
                    // left is a document whose hash is not the declared one.
                    return ipc::response(
                        request_id,
                        answer("rejected", Some("evidence_mismatch")),
                    );
                };
                let attested = Attested {
                    attestation,
                    year,
                    quarter,
                    reference,
                    responsible,
                    evidence: hex(&evidence.0),
                };
                if !dialogs.confirm_origin(
                    "Conferma l'origine C1",
                    &confirmation(&entry.missing, &attested),
                )? {
                    return ipc::response(request_id, answer("cancelled", None));
                }
                entry.attested = Some(attested);
                // The identity of the file read, captured before the dialog:
                // never the path again, which may name another file by now
                // (Codex U-CAD-06 R2-01).
                self.documents.push(identity);
                answer("attested", None)
            }
        };
        ipc::response(request_id, payload)
    }
}

fn entry<'a>(run: Option<&'a mut Run>, origin_ref: &str) -> Result<&'a mut Entry, ErrorCode> {
    run.and_then(|r| r.entries.iter_mut().find(|e| e.origin_ref == origin_ref))
        .ok_or(ErrorCode::StaleContext)
}

/// Bytes of the evidence document and the identity of the file they came
/// from, or the reason it cannot be one. The identity is captured before the
/// open and again after the read; a path that named another file in between
/// is refused, so the identity kept for protection (U-CAD-06 R2-01) is the
/// document's.
fn read_evidence(
    path: &Path,
    is_key: &dyn Fn(&Path) -> bool,
) -> Result<(Vec<u8>, lintra::ProtectedInput), &'static str> {
    // Before any read: a key's bytes are never hashed against a guess.
    if is_key(path) {
        return Err("document_is_key");
    }
    // Before any open, which blocks on a FIFO without a writer and may on a
    // device, on the GUI thread holding the IPC gate (Codex U-CAD-04 R1-02).
    // A file swapped in after this check needs the operator's own account,
    // which can stop the application anyway; the opened handle is checked
    // again below.
    if !std::fs::metadata(path)
        .map_err(|_| "document_unavailable")?
        .is_file()
    {
        return Err("document_unavailable");
    }
    let identity = lintra::ProtectedInput::capture(path);
    let file = std::fs::File::open(path).map_err(|_| "document_unavailable")?;
    if !file
        .metadata()
        .map_err(|_| "document_unavailable")?
        .is_file()
    {
        return Err("document_unavailable");
    }
    let mut document = Vec::new();
    file.take(MAX_DOCUMENT + 1)
        .read_to_end(&mut document)
        .map_err(|_| "document_unavailable")?;
    if lintra::ProtectedInput::capture(path) != identity {
        return Err("document_unavailable");
    }
    match document.len() as u64 {
        0 => Err("document_empty"),
        n if n > MAX_DOCUMENT => Err("document_too_large"),
        _ => Ok((document, identity)),
    }
}

/// Text of the native confirmation: the only place correlation values are
/// shown. Never logged, never sent to the renderer.
fn confirmation(missing: &MissingHistoricalOrigin, attested: &Attested) -> String {
    let lines: Vec<String> = missing.lines().iter().map(u64::to_string).collect();
    let mut text = format!(
        "Evento del collegamento {} citato dal tracciato {} alle righe {}:\n",
        missing.join_id().0,
        missing.trace_id().0,
        lines.join(", ")
    );
    // Escaped by the core: no control character, NUL included, reaches the
    // native text API, which would truncate or hide the rest (R1-01).
    for (field, value) in missing.correlation_display() {
        text.push_str(&format!("  {}: {}", field.0, value.display));
        if let Some(hex) = value.raw_hex {
            text.push_str(&format!(" (byte esadecimali: {hex})"));
        }
        text.push('\n');
    }
    text.push_str(&format!(
        "\nOrigine dal {} trimestre {}\nRiferimento: {}\nResponsabile: {}\nDocumento SHA-256: {}\n\n\
         L'attestazione vale per tutte le prossime validazioni con lo stesso archivio, schema, \
         namespace e periodo. Decade se la ritiri, se validi con altri valori, se cambi chiave o \
         archivio e alla chiusura di Lintra.",
        attested.year, attested.quarter, attested.reference, attested.responsible, attested.evidence
    ));
    text
}

fn page(run: Option<&Run>, archive_ref: &str, offset: usize) -> Value {
    let entries = run.map(|r| r.entries.as_slice()).unwrap_or_default();
    let shown: Vec<Value> = entries
        .iter()
        .skip(offset)
        .take(PAGE)
        .map(|e| {
            json!({"schemaVersion":1,"origin_ref":e.origin_ref,"join_id":e.missing.join_id().0,
                "trace_id":e.missing.trace_id().0,
                "lines":e.missing.lines().iter().take(SHOWN_LINES).map(u64::to_string).collect::<Vec<_>>(),
                "line_count":e.missing.lines().len().to_string(),
                "attestation":e.attested.as_ref().map(|a| json!({"schemaVersion":1,"year":a.year,
                    "quarter":a.quarter,"reference":a.reference,"responsible":a.responsible,
                    "evidence_sha256":a.evidence}))})
        })
        .collect();
    let next = offset.saturating_add(shown.len());
    json!({"schemaVersion":1,"archive_ref":archive_ref,
        "period":run.map(|r| json!({"schemaVersion":1,"year":r.year,"quarter":r.quarter})),
        "offset":offset.to_string(),"entries":shown,"next_offset":next.to_string(),
        "has_more":next < entries.len()})
}

fn omissions_dto(run: Option<&Run>, archive_ref: &str) -> Value {
    json!({"schemaVersion":1,"archive_ref":archive_ref,
        "omission":run.and_then(|r| r.omissions.as_ref()).map(|o| json!({"schemaVersion":1,
            "omission_ref":o.omission_ref,
            "traces":o.traces.iter().map(|t| t.0.as_str()).collect::<Vec<_>>(),
            "consent":o.consent.is_some()})),
        "rejection":null})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::preflight::fixture::{Files, KEY_ID, files};
    use lintra::*;
    use std::{
        cell::{Cell, RefCell},
        collections::BTreeMap,
        sync::Arc,
        time::UNIX_EPOCH,
    };

    mod history_schema {
        include!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../tests/support/history_schema.rs"
        ));
    }

    const ARCHIVE: &str = "0123456789abcdef0123456789abcdef";
    const SCOPE: &str = "synthetic-scope-501-2026-1";
    const DOCUMENT: &[u8] = b"Public synthetic origin evidence, no patient data.";
    /// SHA-256 of DOCUMENT (`sha256sum`); the core checks it at attestation.
    fn digest() -> String {
        "0c5dc3d5700f4a8c7df921d75e45f5a68a4313553fd4f5925afc6e3fd9176f51".into()
    }

    /// A real snapshot run on the synthetic history schema: `T` holds no
    /// initial for event E01, so the owner record leaves it without origin.
    struct Run {
        files: Files,
        repository: SQLitePersistenceAdapter,
        service: ValidationService,
    }
    impl Run {
        fn new() -> Self {
            Self::with_schema(history_schema::raw())
        }
        fn with_schema(schema: Value) -> Self {
            let files = files();
            let provider = FilePersistenceKeyProvider::load(KEY_ID, &files.key).unwrap();
            let repository =
                SQLitePersistenceAdapter::open(&files.archive, Some(KEY_ID), &provider).unwrap();
            let mut raw: RawFlowSchema = serde_json::from_value(schema).unwrap();
            raw.encoding.resolved = Some(RawResolvedEncoding::Utf8);
            let mut schemas = InMemorySchemaRepository::new();
            schemas.insert(raw).unwrap();
            let service = ValidationService::new(Arc::new(SchemaRegistry::new(
                Arc::new(schemas),
                SchemaCompiler,
                RawResolvedEncoding::Utf8,
            )));
            Self {
                files,
                repository,
                service,
            }
        }
        fn run(
            &self,
            target: Option<&str>,
            origins: Vec<HistoricalOriginAttestation>,
            proceed_consent: Option<MissingTraceProceedConsent>,
        ) -> (ValidationCompleteness, Vec<MissingHistoricalOrigin>) {
            self.run_owner(b"E01\n", target, origins, proceed_consent)
        }
        fn run_owner(
            &self,
            owner: &[u8],
            target: Option<&str>,
            origins: Vec<HistoricalOriginAttestation>,
            proceed_consent: Option<MissingTraceProceedConsent>,
        ) -> (ValidationCompleteness, Vec<MissingHistoricalOrigin>) {
            let mut traces = Vec::new();
            for (trace, data) in [("O", Some(owner)), ("T", target.map(str::as_bytes))] {
                if let Some(data) = data {
                    let path = self.files.dir.path().join(format!("{trace}.dat"));
                    std::fs::write(&path, data).unwrap();
                    traces.push(TraceValidationInput {
                        trace_id: TraceId(trace.into()),
                        source: InputSource::Path(path),
                    });
                }
            }
            let request = HistoricalSnapshotValidationRequest {
                validation: HistoricalValidationRequest {
                    validation: ValidationRequest {
                        schema_key: SchemaKey {
                            flow_id: FlowId("HISTORY-SYNTHETIC".into()),
                            version: SchemaVersion("v1".into()),
                        },
                        scope: ValidationScope::Flow(FlowValidationInput { traces }),
                        mode: ValidationMode::Full,
                        options: ValidationOptions {
                            record_length_policy: RecordLengthPolicy::StrictSkipRecord,
                            newline_policy: NewlinePolicy::AutoLfOrCrlf,
                            max_errors: None,
                        },
                    },
                    parameters: BTreeMap::from([
                        ("sending_ulss".into(), NamespaceValue::String("501".into())),
                        ("year".into(), NamespaceValue::Integer(2026)),
                        ("quarter".into(), NamespaceValue::Integer(1)),
                    ]),
                    submission_id: "T1".into(),
                },
                proceed_consent,
                origins,
            };
            let mut missing = Vec::new();
            let outcome = HistoricalValidationService::new(
                &self.service,
                &self.repository,
                self.repository.protector(),
            )
            .validate_snapshot_with_missing_origins(
                request,
                &mut VecSink::default(),
                &mut NoAudit,
                &mut |_| {},
                &CancellationToken::default(),
                &mut missing,
            )
            .unwrap();
            let completeness = match &outcome {
                HistoricalValidationOutcome::Preview(p) => p.outcome().summary.completeness(),
                HistoricalValidationOutcome::ValidationOnly(o) => o.summary.completeness(),
            };
            (completeness, missing)
        }
    }
    struct NoAudit;
    impl HistoricalAuditSink for NoAudit {
        fn on_diff(&mut self, _: &HistoricalDiff) -> Result<(), ReportError> {
            Ok(())
        }
        fn on_summary(&mut self, _: &HistoricalAuditSummary) -> Result<(), ReportError> {
            Ok(())
        }
    }

    /// What the native dialogs answer, and what they were shown.
    #[derive(Default)]
    struct Dialogs {
        document: Option<PathBuf>,
        confirm: bool,
        opened: Cell<u32>,
        shown: RefCell<Vec<String>>,
    }
    impl EvidenceDialogs for Dialogs {
        fn evidence_document(&self) -> Result<Option<PathBuf>, ErrorCode> {
            self.opened.set(self.opened.get() + 1);
            Ok(self.document.clone())
        }
        fn confirm_origin(&self, _: &str, message: &str) -> Result<bool, ErrorCode> {
            self.shown.borrow_mut().push(message.to_owned());
            Ok(self.confirm)
        }
    }

    fn call(
        origins: &mut Origins,
        operation: &str,
        mut payload: Value,
        dialogs: &Dialogs,
        key: Option<&Path>,
    ) -> Result<Value, ErrorCode> {
        payload["schemaVersion"] = json!(1);
        let request = OriginsRequest::decode(operation, payload.as_object().unwrap())?;
        let is_key = |path: &Path| key == Some(path);
        let bytes = origins.dispatch(request, "t", Some(ARCHIVE), dialogs, &is_key, UNIX_EPOCH)?;
        Ok(serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone())
    }
    fn attest(origin_ref: &str, quarter: u8, sha: &str) -> Value {
        json!({"archive_ref":ARCHIVE,"origin_ref":origin_ref,"year":2026,"quarter":quarter,
            "reference":"public-synthetic-origin","responsible":"synthetic-reviewer",
            "evidence_sha256":sha})
    }

    #[test]
    fn decode_accepts_only_exact_versioned_dtos() {
        let decode = |op: &str, payload: Value| {
            OriginsRequest::decode(op, payload.as_object().unwrap()).map(|_| ())
        };
        let good = json!({"schemaVersion":1,"archive_ref":ARCHIVE,"origin_ref":ARCHIVE,
            "year":2026,"quarter":1,"reference":"r","responsible":"p","evidence_sha256":"a".repeat(64)});
        assert!(decode("history_origin_attest", good.clone()).is_ok());
        assert!(
            decode(
                "history_origins_page",
                json!({"schemaVersion":1,"archive_ref":ARCHIVE,"offset":"0"})
            )
            .is_ok()
        );
        assert!(decode(
            "history_omissions_consent",
            json!({"schemaVersion":1,"archive_ref":ARCHIVE,"omission_ref":ARCHIVE,"confirmation":"no"})
        )
        .is_ok());
        let with = |name: &str, value: Value| {
            let mut payload = good.clone();
            payload[name] = value;
            payload
        };
        for (payload, code) in [
            (
                with("correlation", json!(["E01"])),
                ErrorCode::InvalidMessage,
            ),
            (with("year", json!(0)), ErrorCode::InvalidMessage),
            (with("year", json!(10000)), ErrorCode::InvalidMessage),
            (with("quarter", json!(5)), ErrorCode::InvalidMessage),
            (with("quarter", json!("1")), ErrorCode::InvalidMessage),
            (with("reference", json!("  ")), ErrorCode::InvalidMessage),
            (with("reference", json!("a\nb")), ErrorCode::InvalidMessage),
            (
                with("responsible", json!("p".repeat(257))),
                ErrorCode::InvalidMessage,
            ),
            (
                with("evidence_sha256", json!("A".repeat(64))),
                ErrorCode::InvalidMessage,
            ),
            (
                with("evidence_sha256", json!("a".repeat(63))),
                ErrorCode::InvalidMessage,
            ),
            (with("origin_ref", json!("x")), ErrorCode::InvalidMessage),
            (
                with("schemaVersion", json!(2)),
                ErrorCode::UnsupportedVersion,
            ),
        ] {
            assert_eq!(decode("history_origin_attest", payload), Err(code));
        }
        assert_eq!(
            decode(
                "history_origins_page",
                json!({"schemaVersion":1,"archive_ref":ARCHIVE,"offset":"007"})
            ),
            Err(ErrorCode::InvalidMessage)
        );
        assert_eq!(
            decode("history_origins_drop", json!({"schemaVersion":1})),
            Err(ErrorCode::UnknownOperation)
        );
    }

    #[test]
    fn an_origin_is_attested_only_for_the_listed_event_after_native_checks() {
        let run = Run::new();
        let (_, missing) = run.run(Some("E01012A\n"), Vec::new(), None);
        assert_eq!(missing.len(), 1);
        let mut origins = Origins::default();
        origins
            .publish(ARCHIVE, SCOPE, (2026, 1), missing, Vec::new())
            .unwrap();
        let none = Dialogs::default();
        let page = |origins: &mut Origins| {
            call(
                origins,
                "history_origins_page",
                json!({"archive_ref":ARCHIVE,"offset":"0"}),
                &none,
                None,
            )
            .unwrap()
        };
        let listed = page(&mut origins);
        assert_eq!(
            listed["period"],
            json!({"schemaVersion":1,"year":2026,"quarter":1})
        );
        let entry = &listed["entries"][0];
        assert_eq!(entry["join_id"], "initial");
        assert_eq!(entry["lines"], json!(["1"]));
        assert_eq!(entry["attestation"], Value::Null);
        // The event identifier never reaches the renderer.
        assert!(!listed.to_string().contains("E01"), "{listed}");
        let origin_ref = entry["origin_ref"].as_str().unwrap().to_owned();

        // Another archive, or an origin_ref never listed, is stale.
        let request = OriginsRequest::decode(
            "history_origins_page",
            json!({"schemaVersion":1,"archive_ref":ARCHIVE,"offset":"0"})
                .as_object()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            origins
                .dispatch(
                    request,
                    "t",
                    Some(&"f".repeat(32)),
                    &none,
                    &|_| false,
                    UNIX_EPOCH
                )
                .err(),
            Some(ErrorCode::StaleContext)
        );
        let sha = digest();
        assert_eq!(
            call(
                &mut origins,
                "history_origin_attest",
                attest(&"e".repeat(32), 1, &sha),
                &none,
                None
            )
            .err(),
            Some(ErrorCode::StaleContext)
        );

        // An origin after the run's period is refused before any dialog.
        let answer = call(
            &mut origins,
            "history_origin_attest",
            attest(&origin_ref, 2, &sha),
            &none,
            None,
        )
        .unwrap();
        assert_eq!(answer["rejection"], "period_after_run");
        assert_eq!(none.opened.get(), 0);
        // No document chosen.
        let answer = call(
            &mut origins,
            "history_origin_attest",
            attest(&origin_ref, 1, &sha),
            &none,
            None,
        )
        .unwrap();
        assert_eq!(answer["outcome"], "cancelled");

        let document = run.files.dir.path().join("evidence.txt");
        std::fs::write(&document, DOCUMENT).unwrap();
        let empty = run.files.dir.path().join("empty.txt");
        std::fs::write(&empty, b"").unwrap();
        let picks = |path: &Path, confirm: bool| Dialogs {
            document: Some(path.to_owned()),
            confirm,
            ..Dialogs::default()
        };
        for (dialogs, key, sha, reason) in [
            (
                picks(&document, true),
                Some(document.as_path()),
                sha.clone(),
                "document_is_key",
            ),
            (picks(&empty, true), None, sha.clone(), "document_empty"),
            (
                picks(&document, true),
                None,
                "0".repeat(64),
                "evidence_mismatch",
            ),
        ] {
            let answer = call(
                &mut origins,
                "history_origin_attest",
                attest(&origin_ref, 1, &sha),
                &dialogs,
                key,
            )
            .unwrap();
            assert_eq!(answer["rejection"], reason);
            assert!(dialogs.shown.borrow().is_empty());
        }
        // Declined in the native confirmation: nothing attested. The values
        // the operator recognizes the event by appear there, and only there.
        let declined = picks(&document, false);
        let answer = call(
            &mut origins,
            "history_origin_attest",
            attest(&origin_ref, 1, &sha),
            &declined,
            None,
        )
        .unwrap();
        assert_eq!(answer["outcome"], "cancelled");
        let shown = declined.shown.borrow()[0].clone();
        for part in ["E01", "initial", "righe 1", &sha, "synthetic-reviewer"] {
            assert!(shown.contains(part), "{shown}");
        }
        assert!(origins.attestations(ARCHIVE, SCOPE).is_empty());

        let confirmed = picks(&document, true);
        let answer = call(
            &mut origins,
            "history_origin_attest",
            attest(&origin_ref, 1, &sha),
            &confirmed,
            None,
        )
        .unwrap();
        assert_eq!(answer["outcome"], "attested");
        let listed = page(&mut origins);
        assert_eq!(
            listed["entries"][0]["attestation"]["evidence_sha256"],
            sha.as_str()
        );
        assert_eq!(
            call(
                &mut origins,
                "history_origin_attest",
                attest(&origin_ref, 1, &sha),
                &confirmed,
                None
            )
            .err(),
            Some(ErrorCode::InvalidState)
        );
        assert_eq!(origins.attestations(ARCHIVE, SCOPE).len(), 1);
        assert!(origins.attestations(ARCHIVE, "another-scope").is_empty());

        // The next run of the same scope carries it: the event is resolved.
        let (_, missing) = run.run(
            Some("E01012A\n"),
            origins.attestations(ARCHIVE, SCOPE),
            None,
        );
        assert!(missing.is_empty());
        origins
            .publish(ARCHIVE, SCOPE, (2026, 1), missing, Vec::new())
            .unwrap();
        assert_eq!(origins.attestations(ARCHIVE, SCOPE).len(), 1);
        // The attestation is kept under a new reference: the one of the
        // earlier publication is stale (R1-03).
        let stale = json!({"archive_ref":ARCHIVE,"origin_ref":origin_ref});
        assert_eq!(
            call(&mut origins, "history_origin_withdraw", stale, &none, None).err(),
            Some(ErrorCode::StaleContext)
        );
        let listed = page(&mut origins);
        assert_eq!(
            listed["entries"][0]["attestation"]["evidence_sha256"],
            sha.as_str()
        );
        let origin_ref = listed["entries"][0]["origin_ref"]
            .as_str()
            .unwrap()
            .to_owned();

        // Withdrawn once; a second withdrawal has nothing to withdraw.
        let withdraw = json!({"archive_ref":ARCHIVE,"origin_ref":origin_ref});
        let answer = call(
            &mut origins,
            "history_origin_withdraw",
            withdraw.clone(),
            &none,
            None,
        )
        .unwrap();
        assert_eq!(answer["outcome"], "withdrawn");
        assert_eq!(
            call(
                &mut origins,
                "history_origin_withdraw",
                withdraw,
                &none,
                None
            )
            .err(),
            Some(ErrorCode::InvalidState)
        );
        // Another scope drops every attestation.
        let (_, missing) = run.run(Some("E01012A\n"), Vec::new(), None);
        origins
            .publish(ARCHIVE, SCOPE, (2026, 1), missing, Vec::new())
            .unwrap();
        let origin_ref = page(&mut origins)["entries"][0]["origin_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        call(
            &mut origins,
            "history_origin_attest",
            attest(&origin_ref, 1, &sha),
            &confirmed,
            None,
        )
        .unwrap();
        origins
            .publish(ARCHIVE, "another-scope", (2026, 1), Vec::new(), Vec::new())
            .unwrap();
        assert!(origins.attestations(ARCHIVE, SCOPE).is_empty());
        assert_eq!(page(&mut origins)["entries"], json!([]));
    }

    #[test]
    fn consent_names_exactly_the_absent_traces_and_proceed_stays_partial() {
        let run = Run::new();
        let mut origins = Origins::default();
        let none = Dialogs::default();
        let state = |origins: &mut Origins| {
            call(
                origins,
                "history_omissions_state",
                json!({"archive_ref":ARCHIVE}),
                &none,
                None,
            )
            .unwrap()
        };
        assert_eq!(state(&mut origins)["omission"], Value::Null);
        origins
            .publish(
                ARCHIVE,
                SCOPE,
                (2026, 1),
                Vec::new(),
                vec![TraceId("T".into())],
            )
            .unwrap();
        let omission = state(&mut origins)["omission"].clone();
        assert_eq!(omission["traces"], json!(["T"]));
        assert_eq!(omission["consent"], false);
        let omission_ref = omission["omission_ref"].as_str().unwrap().to_owned();
        let consent = |origins: &mut Origins, reference: &str, confirmation: &str| {
            call(
                origins,
                "history_omissions_consent",
                json!({"archive_ref":ARCHIVE,"omission_ref":reference,"confirmation":confirmation}),
                &none,
                None,
            )
        };
        for wrong in ["proceed", "PROCEED ", "ABORT", ""] {
            let answer = consent(&mut origins, &omission_ref, wrong).unwrap();
            assert_eq!(answer["rejection"], "confirmation_mismatch");
            assert_eq!(answer["omission"]["consent"], false);
        }
        assert_eq!(
            consent(&mut origins, &"e".repeat(32), "PROCEED").err(),
            Some(ErrorCode::StaleContext)
        );
        assert!(origins.consent(ARCHIVE, SCOPE).is_none());
        let answer = consent(&mut origins, &omission_ref, "PROCEED").unwrap();
        assert_eq!(answer["omission"]["consent"], true);
        assert_eq!(answer["rejection"], Value::Null);

        // The run without T, with exactly this consent: accepted, Partial.
        let given = origins.consent(ARCHIVE, SCOPE).unwrap();
        assert_eq!(given.traces(), [TraceId("T".into())]);
        let (completeness, _) = run.run(None, Vec::new(), Some(given));
        assert_eq!(completeness, ValidationCompleteness::Partial);

        // Same absent traces keep the consent; other ones need a new one.
        origins
            .publish(
                ARCHIVE,
                SCOPE,
                (2026, 1),
                Vec::new(),
                vec![TraceId("T".into())],
            )
            .unwrap();
        assert!(origins.consent(ARCHIVE, SCOPE).is_some());
        // Kept under a new reference; the earlier one is stale (R1-03).
        let renewed = state(&mut origins)["omission"].clone();
        assert_eq!(renewed["consent"], true);
        assert_ne!(renewed["omission_ref"], omission_ref.as_str());
        assert_eq!(
            consent(&mut origins, &omission_ref, "PROCEED").err(),
            Some(ErrorCode::StaleContext)
        );
        origins
            .publish(
                ARCHIVE,
                SCOPE,
                (2026, 1),
                Vec::new(),
                vec![TraceId("O".into())],
            )
            .unwrap();
        assert!(origins.consent(ARCHIVE, SCOPE).is_none());
        origins
            .publish(ARCHIVE, SCOPE, (2026, 1), Vec::new(), Vec::new())
            .unwrap();
        assert_eq!(state(&mut origins)["omission"], Value::Null);
    }

    /// R1-01: a valid event whose correlation holds a NUL and other controls
    /// reaches the native confirmation escaped and complete, with its exact
    /// bytes in hex; the attestation still uses the raw value.
    #[test]
    fn controls_in_the_event_are_escaped_in_the_native_confirmation() {
        let mut schema = history_schema::raw();
        // As Codex's probe: owner and target correlation without lexical
        // constraint, so the UTF-8 value `A\0B` is a valid event.
        schema["traces"][0]["fields"][0]["constraints"] = json!([]);
        schema["traces"][1]["fields"][0]["constraints"] = json!([]);
        let run = Run::with_schema(schema);
        let (_, missing) = run.run_owner(b"A\0B\n", Some(""), Vec::new(), None);
        assert_eq!(missing.len(), 1, "{missing:?}");
        let mut origins = Origins::default();
        origins
            .publish(ARCHIVE, SCOPE, (2026, 1), missing, Vec::new())
            .unwrap();
        let none = Dialogs::default();
        let listed = call(
            &mut origins,
            "history_origins_page",
            json!({"archive_ref":ARCHIVE,"offset":"0"}),
            &none,
            None,
        )
        .unwrap();
        let origin_ref = listed["entries"][0]["origin_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        let document = run.files.dir.path().join("evidence.txt");
        std::fs::write(&document, DOCUMENT).unwrap();
        let dialogs = Dialogs {
            document: Some(document),
            confirm: true,
            ..Dialogs::default()
        };
        let sha = digest();
        let answer = call(
            &mut origins,
            "history_origin_attest",
            attest(&origin_ref, 1, &sha),
            &dialogs,
            None,
        )
        .unwrap();
        assert_eq!(answer["outcome"], "attested");
        let shown = dialogs.shown.borrow()[0].clone();
        assert!(!shown.contains('\0'), "{shown:?}");
        // T-UR-128: the scope and the real duration, as `publish` keeps it.
        assert!(shown.contains("tutte le prossime validazioni"), "{shown}");
        assert!(!shown.contains("solo per la prossima"), "{shown}");
        assert!(
            !shown.chars().any(|c| c.is_control() && c != '\n'),
            "{shown:?}"
        );
        for part in [
            "A\\0B",
            "41 00 42",
            "Responsabile: synthetic-reviewer",
            &format!("Documento SHA-256: {sha}"),
        ] {
            assert!(shown.contains(part), "{part} missing in {shown:?}");
        }
        // The attestation carried the raw bytes: the event is resolved.
        let (_, missing) = run.run_owner(
            b"A\0B\n",
            Some(""),
            origins.attestations(ARCHIVE, SCOPE),
            None,
        );
        assert!(missing.is_empty(), "{missing:?}");
    }

    /// R1-02: a FIFO without a writer is refused at once, before any open
    /// that would block the GUI thread. Bounded wait; a writer releases a
    /// regression's blocked open so no thread is left behind.
    #[cfg(unix)]
    #[test]
    fn a_non_regular_document_is_refused_without_blocking() {
        use std::{sync::mpsc, time::Duration};
        let run = Run::new();
        let (_, missing) = run.run(Some("E01012A\n"), Vec::new(), None);
        let mut origins = Origins::default();
        origins
            .publish(ARCHIVE, SCOPE, (2026, 1), missing, Vec::new())
            .unwrap();
        let listed = call(
            &mut origins,
            "history_origins_page",
            json!({"archive_ref":ARCHIVE,"offset":"0"}),
            &Dialogs::default(),
            None,
        )
        .unwrap();
        let origin_ref = listed["entries"][0]["origin_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        let fifo = run.files.dir.path().join("evidence-fifo");
        assert!(
            std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success()
        );
        let (done, answer) = mpsc::channel();
        let picked = fifo.clone();
        let worker = std::thread::spawn(move || {
            let dialogs = Dialogs {
                document: Some(picked),
                confirm: true,
                ..Dialogs::default()
            };
            let result = call(
                &mut origins,
                "history_origin_attest",
                attest(&origin_ref, 1, &digest()),
                &dialogs,
                None,
            );
            done.send((result, dialogs.shown.borrow().len())).unwrap();
        });
        let received = answer.recv_timeout(Duration::from_secs(5));
        if received.is_err() {
            // Release the blocked open so the failure leaves no thread.
            drop(std::fs::OpenOptions::new().write(true).open(&fifo));
        }
        worker.join().unwrap();
        let (result, confirmations) = received.expect("a FIFO blocked the attestation");
        assert_eq!(result.unwrap()["rejection"], "document_unavailable");
        assert_eq!(confirmations, 0);
    }
}
