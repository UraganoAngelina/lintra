// U-CAD-05/U-CAD-06: the «Storico» section. Gating is shown exactly as Rust
// reported it, approval only for a candidate awaiting a decision, its
// outcome as Rust settled it, and the reference policy has no default.
// Every render also goes through the a11y oracle.
import assert from "node:assert/strict";
import { test } from "node:test";
import { readFileSync } from "node:fs";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { loadComponent } from "./tsx.mjs";
import { attestProblem, blockingFacts, identifierProblem, runActive } from "../src/historical.ts";

const { HistoryView, INITIAL_HISTORY, archiveNameProblem, lineKeyOf, missingForStart, namespaceProblem, readProblem } = await loadComponent("History");
const archiveRef = "c".repeat(32);
const run = { schemaVersion: 1, instance_id: "a".repeat(32), run_id: "2" };
const audit = { schemaVersion: 1, inserted: "1", updated: "0", disappeared: "0", reactivated: "0", unchanged: "4" };
const admissible = { schemaVersion: 1, approvable: true, status: "completed_valid", completeness: "complete", truncated: false, non_definitive: false,
  unknown_evaluations: "0", skipped_evaluations: "0", reference_completeness: "complete", missing_origins: "0", cross_run: null,
  traces: [{ schemaVersion: 1, trace_id: "A", presence: "present", records: "5" }],
  candidate: { schemaVersion: 1, state: "validated", audit, origins: [] } };
const partial = { ...admissible, approvable: false, completeness: "partial", unknown_evaluations: "3", missing_origins: "2", candidate: null,
  traces: [...admissible.traces, { schemaVersion: 1, trace_id: "B1", presence: "absent", records: null }] };
const valid = { schemaVersion: 1, kind: "validation", status: "completed_valid", completeness: "complete", truncated: false, report_available: true };
const technical = { schemaVersion: 1, kind: "technical_failure", error: { schemaVersion: 1, category: "technical", code: "IPC_TECHNICAL_FAILURE" } };
const parameters = [{ schemaVersion: 1, parameter_id: "sending_ulss", value_kind: "text", namespace: true }, { schemaVersion: 1, parameter_id: "year", value_kind: "integer", namespace: false }];
const preview = { schemaVersion: 1, file_size: "8", sampled_bytes: "8", lf: "1", crlf: "0", lone_cr: "0", reached_eof: true };
const base = {
  archive: { schemaVersion: 1, key: { schemaVersion: 1, key_id: "synthetic-key" }, archive: { schemaVersion: 1, archive_ref: archiveRef, storage_format: "3", name: "storico-cad" }, rejection: null },
  keyId: "synthetic-key", archiveName: "", schemas: [{ schemaVersion: 1, schema_ref: "i_schema_0", flow_id: "CAD", schema_version: "1", trace_count: "5" }],
  schemaRef: "i_schema_0", parameters, kind: "snapshot", traces: [{ schemaVersion: 1, trace_id: "A", input: preview }, { schemaVersion: 1, trace_id: "B1", input: null }],
  notHistorical: false, values: { sending_ulss: "501", year: "2026" }, submissionId: "T1", preflight: null, policy: null, startRejection: null,
  run: null, gate: null, candidate: null, origins: null, omissions: null, history: null, diff: null, diffLine: null, readNote: null, message: null, pending: false,
};
const actions = new Proxy({}, { get: () => () => {} });
const render = model => renderToStaticMarkup(createElement(HistoryView, { model: { ...base, ...model }, actions }));
const buttons = html => [...html.matchAll(/<button\b[^>]*>(.*?)<\/button>/g)].map(match => match[1].replace(/<[^>]+>/g, ""));
const review = { schemaVersion: 1, base_generation: null, candidate_revision: "1", confirmation: `APPROVE 1 ${"0f".repeat(32)}` };
const candidate = { schemaVersion: 1, candidate: { schemaVersion: 1, instance_id: "a".repeat(32), candidate_id: "b".repeat(32) }, state: "awaiting_decision", review };

// U-OPS-03: a new archive by a plain name, with the loaded key.
test("a new archive is offered only with a key and a plain name", () => {
  const create = html => html.match(/<button\b[^>]*>Crea l’archivio<\/button>/)[0];
  const keyOnly = { archive: { ...base.archive, archive: null } };
  assert.equal(INITIAL_HISTORY.archiveName, "");
  const empty = render(keyOnly);
  assert.match(empty, /<label for="history-archive-name">Nuovo archivio<\/label>/);
  assert.match(empty, /aria-describedby="history-archive-name-note"/);
  assert.match(empty, /cartella dati del tuo account/);
  assert.match(create(empty), /aria-disabled="true"/);
  assert.match(create(render({ ...keyOnly, archiveName: "cad-2026" })), /aria-disabled="false"/);
  assert.match(create(render({ archive: null, archiveName: "cad-2026" })), /aria-disabled="true"/);
  for (const [name, message] of [["../cad", /Da 1 a 64 caratteri/], ["città", /Da 1 a 64 caratteri/], ["con", /nomi riservati da Windows/]]) {
    const html = render({ ...keyOnly, archiveName: name });
    assert.match(html, message, name);
    assert.match(create(html), /aria-disabled="true"/, name);
  }
  assert.equal(archiveNameProblem("COM10"), null);
  assert.equal(archiveNameProblem(""), null);
});

// U-OPS-06: «Crea un backup» only on the verified archive, never during a run.
test("a backup is offered only for the verified archive", () => {
  const button = html => html.match(/<button\b[^>]*>Crea un backup<\/button>/)[0];
  const html = render({});
  assert.match(button(html), /aria-disabled="false"/);
  assert.match(button(html), /aria-describedby="history-backup-note"/);
  assert.match(html, /id="history-backup-note"[^>]*>Copia verificata dell’archivio scelto/);
  assert.match(button(render({ archive: { ...base.archive, archive: null } })), /aria-disabled="true"/);
  assert.match(button(render({ archive: null })), /aria-disabled="true"/);
  assert.match(button(render({ pending: true })), /aria-disabled="true"/);
});

// U-OPS-08: «Ripristina un backup» needs only the key, never during a request.
test("a restore is offered with the key loaded", () => {
  const button = html => html.match(/<button\b[^>]*>Ripristina un backup<\/button>/)[0];
  assert.match(button(render({})), /aria-disabled="false"/);
  assert.match(button(render({ archive: { ...base.archive, archive: null } })), /aria-disabled="false"/);
  assert.match(button(render({ archive: null })), /aria-disabled="true"/);
  assert.match(button(render({ pending: true })), /aria-disabled="true"/);
  assert.match(render({}), /Il ripristino copia il backup scelto in un archivio nuovo/);
});

test("the reference policy has no default and gates the start", () => {
  assert.equal(INITIAL_HISTORY.policy, null);
  const html = render({});
  assert.equal((html.match(/name="history-policy"/g) ?? []).length, 2);
  assert.doesNotMatch(html, /name="history-policy"[^>]*checked/);
  assert.match(html, /aria-disabled="true"[^>]*>Avvia run storica/);
  assert.match(html, /Scegli la politica per i dati di riferimento di questa run\./);
  assert.match(render({ policy: "strict" }), /aria-disabled="false"[^>]*>Avvia run storica/);
  assert.match(render({ policy: "strict", archive: null }), /Scegli chiave e archivio\./);
});

test("an admissible candidate is shown exactly with approve and abandon", () => {
  const html = render({ run: { schemaVersion: 1, run, archive_ref: archiveRef, phase: "awaiting_decision", rejection: null, outcome: admissible, decision: null, approval: null, terminal: null }, candidate });
  assert.match(html, /Candidato ammissibile/);
  assert.match(html, /<dt>Inseriti<\/dt><dd>1<\/dd>/);
  assert.match(html, /<dt>Invariati<\/dt><dd>4<\/dd>/);
  assert.match(html, /<dt>Revisione<\/dt><dd>1 \(base nessuna\)<\/dd>/);
  assert.ok(buttons(html).includes("Abbandona candidato"));
  // U-CAD-06: one approval button and a format; the confirmation and the
  // destination are native (Rust), the APPROVE token is never shown.
  assert.deepEqual(buttons(html).filter(text => /approv/i.test(text)), ["Approva…"]);
  assert.match(html, /aria-disabled="false"[^>]*>Approva…/);
  assert.equal((html.match(/name="history-approve-format"/g) ?? []).length, 3);
  assert.match(html, /checked="" value="jsonl"/);
  assert.match(html, /scrive l’archivio solo se tutti e quattro sono salvati/);
  assert.doesNotMatch(html, /APPROVE/);
  // No candidate shown yet: nothing to decide on.
  const unloaded = render({ run: { schemaVersion: 1, run, archive_ref: archiveRef, phase: "awaiting_decision", rejection: null, outcome: admissible, decision: null, approval: null, terminal: null } });
  assert.match(unloaded, /aria-disabled="true"[^>]*>Approva…/);
  // While a decision is awaited the set-up is locked.
  assert.match(html, /aria-disabled="true"[^>]*>Avvia run storica/);
  assert.match(html, /<select id="history-schema" disabled=""/);
});

test("an inadmissible outcome says why, from Rust's facts, and offers no decision", () => {
  const html = render({ run: { schemaVersion: 1, run, archive_ref: archiveRef, phase: "finished", rejection: null, outcome: partial, decision: null, approval: null, terminal: valid } });
  assert.match(html, /Non approvabile/);
  for (const fact of ["La run è parziale.", "Tracciati assenti: B1.", "Valutazioni Unknown: 3.", "Eventi senza origine: 2."]) assert.ok(html.includes(fact), fact);
  assert.doesNotMatch(html, /Candidato ammissibile|Abbandona candidato/);
  assert.match(html, /<td>B1<\/td><td><span[^>]*>Assente<\/span><\/td><td>—<\/td>/);
  // The verdict is the core's flag, not a completeness the view infers.
  const complete = render({ run: { schemaVersion: 1, run, archive_ref: archiveRef, phase: "finished", rejection: null,
    outcome: { ...admissible, approvable: false, candidate: null, missing_origins: "1" }, decision: null, approval: null, terminal: valid } });
  assert.match(complete, /Non approvabile/);
  assert.doesNotMatch(complete, /Candidato ammissibile/);
  assert.ok(complete.includes("Eventi senza origine: 1."));
  const failed = render({ run: { schemaVersion: 1, run, archive_ref: archiveRef, phase: "finished", rejection: "generation_conflict", outcome: null, decision: null, approval: null, terminal: technical } });
  assert.match(failed, /role="alert"[^>]*>L’archivio è cambiato durante la run/);
  // The specific rejection says more than the generic technical end.
  assert.doesNotMatch(failed, /La run si è fermata/);
  const closed = render({ run: { schemaVersion: 1, run, archive_ref: archiveRef, phase: "finished", rejection: null, outcome: admissible, decision: "abandoned", approval: null, terminal: valid } });
  assert.match(closed, /Candidato abbandonato: l’archivio non è stato modificato\./);
  assert.doesNotMatch(closed, /Abbandona candidato/);
});

test("a job that ended without facts says so, never as an empty panel", () => {
  // R1-03: Strict without full reference evidence, a technical end.
  const ended = { schemaVersion: 1, run, archive_ref: archiveRef, phase: "finished", rejection: null, outcome: null, decision: null, approval: null };
  const html = render({ run: { ...ended, terminal: technical } });
  assert.match(html, /role="alert"[^>]*>La run si è fermata per un errore tecnico: nessun esito e nessun candidato\./);
  assert.ok(html.includes("Con la politica «Rigorosa» succede anche quando le evidenze di riferimento non sono complete."));
  assert.ok(html.includes("Il report precedente, se c’è, resta in Risultati."));
  assert.doesNotMatch(html, /Candidato ammissibile|Non approvabile|Abbandona candidato/);
  // R1-01: cancelled before the evaluation.
  const cancelled = render({ run: { ...ended, terminal: { schemaVersion: 1, kind: "not_started", reason: "cancelled" } } });
  assert.match(cancelled, /role="status"[^>]*>Run annullata prima della valutazione: nessun esito e nessun candidato\./);
  // An evaluation that reached the core carries its facts, not the generic text.
  assert.doesNotMatch(render({ run: { ...ended, outcome: partial, terminal: valid } }), /La run si è fermata|Run annullata/);
});

test("an over-budget historical run asks the D09 choice, with Rust's counters", () => {
  // R1-02: the worker waits at the gate before any evaluation.
  const running = { schemaVersion: 1, run, archive_ref: archiveRef, phase: "running", rejection: null, outcome: null, decision: null, approval: null, terminal: null };
  const audit = { schemaVersion: 1, input_bytes: "12", reference_bytes: "0", missing_reference_files: "0", input_budget: "1", reference_budget: "1",
    input_budget_exceeded: true, reference_budget_exceeded: false };
  const gate = { schemaVersion: 1, run, state: "confirmation_required", audit, confirmation_ref: "g".repeat(32) };
  const html = render({ run: running, gate });
  assert.match(html, /<dialog[^>]*aria-labelledby="budget-title"/);
  assert.ok(buttons(html).includes("Annulla") && buttons(html).includes("Procedi comunque"));
  assert.match(html, /<dt>Input<\/dt><dd>12 byte \(soglia 1 byte\), superata<\/dd>/);
  // Decided or within budget: no dialog.
  assert.doesNotMatch(render({ run: running, gate: { ...gate, state: "proceeded", confirmation_ref: null } }), /<dialog/);
});

test("absent traces ask PROCEED and origins are cited by references only", () => {
  const omission = { schemaVersion: 1, omission_ref: "f".repeat(32), traces: ["B1", "C"], consent: false };
  const origins = { schemaVersion: 1, archive_ref: archiveRef, period: { schemaVersion: 1, year: 2026, quarter: 1 }, offset: "0", next_offset: "2", has_more: false,
    entries: [{ schemaVersion: 1, origin_ref: "e".repeat(32), join_id: "initial", trace_id: "A", lines: ["1", "7"], line_count: "9", attestation: null },
      { schemaVersion: 1, origin_ref: "d".repeat(32), join_id: "initial", trace_id: "A", lines: ["3"], line_count: "1",
        attestation: { schemaVersion: 1, year: 2025, quarter: 4, reference: "protocol-1", responsible: "synthetic-reviewer", evidence_sha256: "0".repeat(64) } }] };
  const html = render({ omissions: { schemaVersion: 1, archive_ref: archiveRef, omission, rejection: null }, origins });
  assert.match(html, /<strong>B1, C<\/strong>/);
  assert.match(html, /<label for="history-proceed">Scrivi PROCEED per confermare<\/label>/);
  assert.match(html, /<td>1, 7 \(9 in tutto\)<\/td>/);
  assert.ok(buttons(html).includes("Attesta") && buttons(html).includes("Ritira"));
  assert.doesNotMatch(html, /e{32}|d{32}/);
  const given = render({ omissions: { schemaVersion: 1, archive_ref: archiveRef, omission: { ...omission, consent: true }, rejection: null } });
  assert.match(given, /Consenso registrato/);
  assert.doesNotMatch(given, /history-proceed/);
});

test("form syntax is checked next to the field; domains stay Rust's", () => {
  assert.equal(namespaceProblem(parameters, { sending_ulss: "501", year: "2026" }, "T1"), null);
  assert.match(namespaceProblem(parameters, { sending_ulss: "501", year: "2026.0" }, "T1"), /«year» deve essere un numero intero/);
  assert.match(namespaceProblem(parameters, { sending_ulss: "", year: "2026" }, "T1"), /Compila tutti i parametri/);
  assert.match(namespaceProblem(parameters, { sending_ulss: "501", year: "2026" }, "x".repeat(129)), /supera 128 byte/);
  // Out-of-domain values are Rust's to refuse: the form sends them.
  assert.equal(namespaceProblem(parameters, { sending_ulss: "999999", year: "-1" }, "T1"), null);
  assert.equal(identifierProblem("", "il Key ID"), "Indica il Key ID.");
  assert.match(identifierProblem("a\nb", "il Key ID"), /^Il Key ID supera/);
  const claim = { year: "2026", quarter: "1", reference: "protocol-1", responsible: "r", evidence_sha256: "0".repeat(64) };
  assert.equal(attestProblem(claim), null);
  for (const changed of [{ year: "0" }, { year: "10000" }, { year: "2026.5" }, { quarter: "5" }, { reference: " " }, { responsible: "a\nb" }, { evidence_sha256: "A".repeat(64) }]) {
    assert.notEqual(attestProblem({ ...claim, ...changed }), null, JSON.stringify(changed));
  }
  assert.equal(missingForStart({ archiveRef, parameters, values: { sending_ulss: "501", year: "2026" }, submissionId: "T1",
    traces: [{ schemaVersion: 1, trace_id: "A", input: null }], policy: "strict" }), "Scegli almeno un file di input.");
  assert.deepEqual(blockingFacts({ ...admissible, approvable: false, candidate: null }), ["Il core non ha prodotto un candidato per questa run."]);
  assert.equal(runActive(null), false);
  assert.equal(runActive({ schemaVersion: 1, run, archive_ref: archiveRef, phase: "awaiting_decision", rejection: null, outcome: admissible, decision: null, approval: null, terminal: null }), true);
});

const awaitingRun = { schemaVersion: 1, run, archive_ref: archiveRef, phase: "awaiting_decision", rejection: null, outcome: admissible, decision: null, approval: null, terminal: null };
const files = roles => ({ schemaVersion: 1, published_roles: roles,
  destination: { schemaVersion: 1, local_files: "4", remote_files: "0", undetermined_files: "0", warning_acknowledged: false } });
const all = files(["report", "summary", "audit", "audit_summary"]);

test("a requested approval shows progress and offers no second decision", () => {
  const html = render({ run: awaitingRun, candidate: { ...candidate, state: "approve_requested" } });
  assert.match(html, /role="status"[^>]*>Approvazione in corso/);
  assert.doesNotMatch(html, /Approva…|Abbandona candidato/);
});

test("approval outcomes restate Rust's settlement, never more", () => {
  const finished = (decision, approval) => render({ run: { ...awaitingRun, phase: "finished", decision, approval,
    terminal: decision === "approved" ? valid : technical } });
  const committed = finished("approved", { schemaVersion: 1, outcome: "committed", revision: "1", resolution: null, files: all });
  assert.match(committed, /role="status"[^>]*><p>Candidato approvato: l’archivio è alla revisione 1\.<\/p>/);
  assert.match(committed, /File salvati: report, riepilogo, diff di audit, riepilogo dell’audit\./);
  assert.doesNotMatch(committed, /Approva…|Abbandona candidato/);
  const failed = finished("not_approved", { schemaVersion: 1, outcome: "publication_failed", revision: null, resolution: null, files: files([]) });
  assert.match(failed, /role="alert"[^>]*><p>Non tutti i file dell’approvazione sono stati salvati: l’archivio non è stato modificato\./);
  assert.match(failed, /Nessun file dell’approvazione è stato salvato\./);
  const conflict = finished("not_approved", { schemaVersion: 1, outcome: "generation_conflict", revision: null, resolution: null, files: all });
  assert.match(conflict, /L’archivio è cambiato dopo la revisione: il candidato non è stato scritto\./);
  // A conflict after the files were saved says so: they are not hidden.
  assert.match(conflict, /File salvati: report/);
  const unknown = finished("outcome_unknown", { schemaVersion: 1, outcome: "commit_outcome_unknown", revision: null, resolution: "unavailable", files: all });
  assert.match(unknown, /role="alert"[^>]*><p>Esito della scrittura incerto e verifica non riuscita: l’archivio potrebbe contenere il candidato\./);
  assert.doesNotMatch(unknown, /approvato|non è stato modificato/);
  // R1-03: the technical end of the job is the approval's, not the generic «no outcome» text.
  assert.doesNotMatch(unknown + conflict + failed, /La run si è fermata per un errore tecnico/);
  const found = finished("outcome_unknown", { schemaVersion: 1, outcome: "commit_outcome_unknown", revision: "1", resolution: "published", files: all });
  assert.match(found, /role="status"[^>]*><p>Esito della scrittura incerto; la verifica in sola lettura ha trovato il candidato nell’archivio alla revisione 1\./);
  // Found not written: the error stays visible and a new explicit decision is offered.
  const again = render({ run: { ...awaitingRun, approval: { schemaVersion: 1, outcome: "commit_outcome_unknown", revision: null, resolution: "not_published", files: all } }, candidate });
  assert.match(again, /role="alert"[^>]*><p>Esito della scrittura incerto; la verifica in sola lettura non ha trovato il candidato/);
  assert.match(again, /serve una nuova decisione, con nuova conferma e nuova destinazione/);
  assert.match(again, /aria-disabled="false"[^>]*>Approva…/);
});

test("an approval the operator did not complete says nothing was written", async () => {
  const { APPROVAL_DISPOSITIONS } = await import("../src/historical.ts");
  for (const text of Object.values(APPROVAL_DISPOSITIONS)) assert.match(text, /Nulla è stato scritto\.|nulla è stato scritto\./);
  const html = render({ run: awaitingRun, candidate, message: { text: APPROVAL_DISPOSITIONS.destination_not_allowed, alert: true } });
  assert.match(html, /role="alert"[^>]*>Destinazione non ammessa/);
});

// U-CAD-07: the committed history of the line.
const revision = { schemaVersion: 1, revision: "1", submission_id: "T1", created_at: "2026-12-09T10:00:00Z", validator_version: "v",
  validation_mode: "full", validation_status: "completed_valid", state: "approved_immutable", proceed_consent: true, reference_data: [],
  traces: [{ schemaVersion: 1, trace_id: "A", presence: "present", record_count: "12000" }, { schemaVersion: 1, trace_id: "B1", presence: "absent", record_count: null }] };
// Read for the line `base` selects (sending_ulss 501): only its own reads are shown.
const line = lineKeyOf(base);
const history = { lineKey: line, generation: "1", snapshots: [revision], next: null };
const counts = { schemaVersion: 1, inserted: "3", updated: "1", disappeared: "0", reactivated: "0", unchanged: "7" };
const readyDiff = { schemaVersion: 1, archive_ref: archiveRef, revision: "1", phase: "ready", reason: null, counts,
  traces: [{ schemaVersion: 1, trace_id: "A", presence: "present", baseline_revision: null }], export: null };

test("reads need the verified archive and only the parameters naming the line", () => {
  assert.equal(readProblem(null, parameters, {}), "Scegli prima chiave e archivio.");
  assert.equal(readProblem(archiveRef, null, {}), "Scegli uno schema con profilo storico.");
  assert.match(readProblem(archiveRef, parameters, {}), /sending_ulss/);
  // The period (year) is a run's and is not needed to read the line.
  assert.equal(readProblem(archiveRef, parameters, { sending_ulss: "501" }), null);
  assert.match(readProblem(archiveRef, [{ ...parameters[1], namespace: true }], { year: "2O26" }), /numero intero/);
  assert.doesNotMatch(render({ archive: null }), /Consultazione dello storico/);
  assert.match(render({}), /aria-disabled="false"[^>]*>Leggi lo storico/);
  assert.match(render({ values: {} }), /aria-disabled="true"[^>]*>Leggi lo storico/);
});

test("revisions show provenance, the diff shows counts and exports natively", () => {
  const html = render({ history });
  assert.match(html, /<td>T1<\/td>/);
  // T-UR-129: created_at is when the validation began, not the approval.
  assert.match(html, /<th scope="col">Inizio validazione<\/th>/);
  assert.doesNotMatch(html, /<th scope="col">Approvata<\/th>/);
  assert.match(html, /<time dateTime="2026-12-09T10:00:00Z">/);
  assert.match(html, /Nessuna violazione · completa · con PROCEED/);
  assert.match(html, /A: 12\.000, B1: assente/);
  assert.match(html, /aria-label="Diff della revisione 1"[^>]*>Diff/);
  assert.match(render({ history: { ...history, snapshots: [] } }), /Nessuna revisione approvata in questo namespace\./);
  const ready = render({ history, diff: readyDiff, diffLine: line });
  assert.match(ready, /<dt>Inseriti<\/dt><dd>3<\/dd>/);
  assert.match(ready, /<dt>Invariati<\/dt><dd>7<\/dd>/);
  assert.match(ready, /Tracciato A: presente, nessuna base precedente/);
  assert.ok(buttons(ready).includes("Esporta righe…"));
  const running = render({ history, diffLine: line, diff: { ...readyDiff, phase: "running", counts: null, traces: null } });
  assert.match(running, /Calcolo del diff in corso/);
  assert.match(running, /aria-disabled="true"[^>]*>Diff/);
  assert.ok(!buttons(running).includes("Esporta righe…"));
  assert.match(render({ history, diffLine: line, diff: { ...readyDiff, phase: "failed", reason: "no_comparable_baseline", counts: null, traces: null } }),
    /role="alert"[^>]*>Per questa revisione non c’è una base confrontabile\./);
});

test("reads of another line are neither shown nor exportable (Codex R1-02)", () => {
  assert.notEqual(line, null);
  // The year is the run's period, not part of the line.
  assert.equal(lineKeyOf({ ...base, values: { sending_ulss: "501", year: "2027" } }), line);
  const shown = render({ history, diff: readyDiff, diffLine: line });
  assert.match(shown, /Diff della revisione 1<\/h3>/);
  for (const other of [{ values: { sending_ulss: "502", year: "2026" } }, { schemaRef: "i_schema_1" },
    { archive: { ...base.archive, archive: { ...base.archive.archive, archive_ref: "d".repeat(32) } } }]) {
    assert.notEqual(lineKeyOf({ ...base, ...other }), line);
    const html = render({ ...other, history, diff: readyDiff, diffLine: line });
    assert.doesNotMatch(html, /Diff della revisione/, JSON.stringify(other));
    assert.doesNotMatch(html, /<td>T1<\/td>|Nessuna revisione approvata/);
    assert.ok(!buttons(html).includes("Esporta righe…"));
  }
  // The new line's empty history never sits next to the old line's diff.
  const empty = render({ values: { sending_ulss: "502", year: "2026" }, diff: readyDiff, diffLine: line,
    history: { ...history, lineKey: lineKeyOf({ ...base, values: { sending_ulss: "502", year: "2026" } }), snapshots: [] } });
  assert.match(empty, /Nessuna revisione approvata in questo namespace\./);
  assert.doesNotMatch(empty, /Diff della revisione|<dt>Inseriti/);
  // A diff with no line recorded is never shown.
  assert.doesNotMatch(render({ history, diff: readyDiff }), /Diff della revisione 1<\/h3>/);
});

test("a record is looked up by trace; key values are typed in the native dialog", () => {
  const html = render({ history, readNote: { text: "Ricerca annullata.", alert: false } });
  assert.match(html, /<select id="history-record-trace"/);
  assert.match(html, /aria-disabled="false"[^>]*>Cerca record…/);
  assert.match(html, /role="status"[^>]*>Ricerca annullata\./);
  // No input for key values exists in the page.
  assert.doesNotMatch(html, /id="history-record-key/);
});

// U-NORM-04: a SIOC cross-run run shows its month, requires every trace and
// lists the core's comparison with the approved history. A problem count is
// a badge with its number, never a color alone.
test("a cross-run run shows the month, every trace required and the core's counts", () => {
  const sioc = { kind: "cross_run", traces: [{ schemaVersion: 1, trace_id: "1", input: preview }, { schemaVersion: 1, trace_id: "2", input: preview }],
    preflight: { schemaVersion: 1, preflight: { schemaVersion: 2, archive_ref: archiveRef, kind: "cross_run", base_generation: "2", year: 2026, quarter: null, month: 3 }, rejection: null } };
  const form = render(sioc);
  assert.match(form, /<dt>Periodo<\/dt><dd>2026 · mese 3<\/dd>/);
  assert.match(form, /Questo profilo richiede un file per ogni tracciato\./);
  assert.doesNotMatch(form, /consenso PROCEED/);
  // Consultation of the year's revisions works for SIOC as for CAD.
  assert.match(form, />Leggi lo storico</);
  assert.match(render({}), /consenso PROCEED/);
  const trace = { schemaVersion: 1, trace_id: "1", baseline_revision: "2", carry_forward_identical: "4", new_records: "1",
    historical_key_content_mismatch: "0", reused_records: "0", missing_previous_records: "0", indeterminate: false, unknown_reason: null };
  const crossRun = { schemaVersion: 2, base_generation: "2", reporting_year: "2026", reporting_month: "3", reporting_quarter: null, initial_baseline: false,
    unreported_errors: "0", traces: [trace, { ...trace, trace_id: "2", historical_key_content_mismatch: "2" },
      { ...trace, trace_id: "3", indeterminate: true, unknown_reason: "missing_initial_baseline", baseline_revision: null }] };
  const outcome = { ...admissible, approvable: false, status: "completed_invalid", candidate: null, cross_run: crossRun };
  const html = render({ ...sioc, run: { schemaVersion: 1, run, archive_ref: archiveRef, phase: "finished", rejection: null, outcome,
    decision: null, approval: null, terminal: valid } });
  assert.match(html, /<caption>Confronto con lo storico approvato, 2026 · mese 3<\/caption>/);
  const quarterly = render({ ...sioc, run: { schemaVersion: 1, run, archive_ref: archiveRef, phase: "finished", rejection: null,
    outcome: { ...outcome, cross_run: { ...crossRun, reporting_month: null, reporting_quarter: "4" } }, decision: null, approval: null, terminal: valid } });
  assert.match(quarterly, /<caption>Confronto con lo storico approvato, 2026 · trimestre 4<\/caption>/);
  assert.match(html, /<th scope="col">Contenuto diverso<\/th>/);
  assert.match(html, /<td>2<\/td><td>1<\/td><td>4<\/td><td><span[^>]*>2<\/span><\/td>/);
  assert.match(html, /Indeterminato<\/span> manca la baseline iniziale approvata/);
  assert.match(html, /Tracciato 2: record già approvati con contenuto diverso: 2\./);
  assert.match(html, /Tracciato 3: confronto con lo storico indeterminato/);
  // A CAD outcome has no cross-run table and keeps its origins line.
  const cad = render({ run: { schemaVersion: 1, run, archive_ref: archiveRef, phase: "awaiting_decision", rejection: null, outcome: admissible,
    decision: null, approval: null, terminal: null }, candidate });
  assert.doesNotMatch(cad, /Confronto con lo storico approvato/);
  assert.match(cad, /<dt>Origini attestate<\/dt>/);
});

// Codex R1-01 (U-NORM-04): Rust keeps the last CAD run's origins and PROCEED
// slot per archive. Switching to the SIOC profile on the same archive, and the
// refresh after a SIOC run, must neither show nor offer those CAD actions;
// back on a CAD profile they are offered again. Frames are the real ones.
test("CAD origins and PROCEED left on the archive are not offered under the SIOC profile", () => {
  const frames = name => JSON.parse(readFileSync(new URL(`${name}-e2e-transcript.json`, import.meta.url), "utf8"));
  const [cad, sioc] = [frames("cad"), frames("sioc")];
  const origins = cad.find(f => f.operation === "history_origins_page" && f.reply.payload.entries.length).reply.payload;
  const omissions = { schemaVersion: 1, archive_ref: origins.archive_ref, rejection: null,
    omission: { schemaVersion: 1, omission_ref: "f".repeat(32), traces: ["B1"], consent: false } };
  const stale = { origins, omissions };
  const cadActions = /history-omissions|history-proceed|Attesta|Ritira|B1_INITIAL_HISTORY/;
  assert.match(render(stale), cadActions);
  const switched = { ...stale, kind: "cross_run", traces: [{ schemaVersion: 1, trace_id: "1", input: preview }] };
  assert.doesNotMatch(render(switched), cadActions);
  const finished = sioc.findLast(f => f.operation === "history_run_state" && f.reply.payload.phase === "finished" && f.reply.payload.outcome?.cross_run).reply.payload;
  const afterRun = render({ ...switched, run: finished });
  assert.match(afterRun, /Confronto con lo storico approvato/);
  assert.doesNotMatch(afterRun, cadActions);
});

// Codex R1-03 (U-NORM-04): the core flags every first January as the initial
// baseline; only an empty one is invited to become it. A January with records
// stays Unknown, and the table says why without that invitation.
test("only an empty first January is offered as the initial baseline", () => {
  const sioc = JSON.parse(readFileSync(new URL("sioc-e2e-transcript.json", import.meta.url), "utf8"));
  const empty = sioc.findLast(f => f.operation === "history_run_state" && f.reply.payload.outcome?.cross_run?.initial_baseline).reply.payload;
  const invite = /Invio vuoto di gennaio: se lo approvi/;
  assert.match(render({ kind: "cross_run", run: empty }), invite);
  const filled = structuredClone(empty);
  Object.assign(filled.outcome, { approvable: false, candidate: null, completeness: "partial", non_definitive: true });
  for (const trace of filled.outcome.cross_run.traces) Object.assign(trace, { indeterminate: true, unknown_reason: "missing_initial_approved_baseline" });
  const html = render({ kind: "cross_run", run: filled });
  assert.match(html, /Non approvabile/);
  assert.match(html, /manca la baseline iniziale approvata: approva prima un invio vuoto di gennaio/);
  assert.doesNotMatch(html, invite);
  // Codex R3-01: a record without its key 1.1 is counted and rejected, yet it has
  // no identity to compare, so every trace stays determinate (the core's real reply).
  const keyless = structuredClone(empty);
  Object.assign(keyless.outcome, { approvable: false, candidate: null, status: "completed_invalid" });
  keyless.outcome.traces.find(trace => trace.trace_id === "1").records = "1";
  assert.ok(keyless.outcome.cross_run.traces.every(trace => !trace.indeterminate));
  const rejected = render({ kind: "cross_run", run: keyless });
  assert.match(rejected, /Non approvabile/);
  assert.doesNotMatch(rejected, invite);
});

test("T-UR-100: a run stopped in the evaluation is not called one that never started", async () => {
  const { terminalText } = await import("../src/historical.ts");
  const cancelled = { schemaVersion: 1, kind: "validation", status: "cancelled", completeness: "partial", truncated: false, report_available: false };
  assert.deepEqual(terminalText(cancelled), { alert: false, text: "Run interrotta durante la valutazione: nessun report e nessun candidato." });
  assert.match(terminalText({ schemaVersion: 1, kind: "not_started", reason: "cancelled" }).text, /prima della valutazione/);
  assert.equal(terminalText({ ...cancelled, status: "completed_valid", completeness: "complete", report_available: true }), null);
});
