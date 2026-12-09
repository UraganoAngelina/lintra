// U-CAD-05: the «Storico» section. Gating is shown exactly as Rust reported
// it, nothing offers an approval before U-CAD-06, and the reference policy
// has no default. Every render also goes through the a11y oracle.
import assert from "node:assert/strict";
import { test } from "node:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { loadComponent } from "./tsx.mjs";
import { attestProblem, blockingFacts, identifierProblem, runActive } from "../src/historical.ts";

const { HistoryView, INITIAL_HISTORY, missingForStart, namespaceProblem } = await loadComponent("History");
const archiveRef = "c".repeat(32);
const run = { schemaVersion: 1, instance_id: "a".repeat(32), run_id: "2" };
const audit = { schemaVersion: 1, inserted: "1", updated: "0", disappeared: "0", reactivated: "0", unchanged: "4" };
const admissible = { schemaVersion: 1, approvable: true, status: "completed_valid", completeness: "complete", truncated: false, non_definitive: false,
  unknown_evaluations: "0", skipped_evaluations: "0", reference_completeness: "complete", missing_origins: "0",
  traces: [{ schemaVersion: 1, trace_id: "A", presence: "present", records: "5" }],
  candidate: { schemaVersion: 1, state: "validated", audit, origins: [] } };
const partial = { ...admissible, approvable: false, completeness: "partial", unknown_evaluations: "3", missing_origins: "2", candidate: null,
  traces: [...admissible.traces, { schemaVersion: 1, trace_id: "B1", presence: "absent", records: null }] };
const parameters = [{ schemaVersion: 1, parameter_id: "sending_ulss", value_kind: "text" }, { schemaVersion: 1, parameter_id: "year", value_kind: "integer" }];
const preview = { schemaVersion: 1, file_size: "8", sampled_bytes: "8", lf: "1", crlf: "0", lone_cr: "0", reached_eof: true };
const base = {
  archive: { schemaVersion: 1, key: { schemaVersion: 1, key_id: "synthetic-key" }, archive: { schemaVersion: 1, archive_ref: archiveRef, storage_format: "3" }, rejection: null },
  keyId: "synthetic-key", schemas: [{ schemaVersion: 1, schema_ref: "i_schema_0", flow_id: "CAD", schema_version: "1", trace_count: "5" }],
  schemaRef: "i_schema_0", parameters, traces: [{ schemaVersion: 1, trace_id: "A", input: preview }, { schemaVersion: 1, trace_id: "B1", input: null }],
  notHistorical: false, values: { sending_ulss: "501", year: "2026" }, submissionId: "T1", preflight: null, policy: null, startRejection: null,
  run: null, candidate: null, origins: null, omissions: null, message: null, pending: false,
};
const actions = new Proxy({}, { get: () => () => {} });
const render = model => renderToStaticMarkup(createElement(HistoryView, { model: { ...base, ...model }, actions }));
const buttons = html => [...html.matchAll(/<button\b[^>]*>(.*?)<\/button>/g)].map(match => match[1].replace(/<[^>]+>/g, ""));
const review = { schemaVersion: 1, base_generation: null, candidate_revision: "1", confirmation: `APPROVE 1 ${"0f".repeat(32)}` };
const candidate = { schemaVersion: 1, candidate: { schemaVersion: 1, instance_id: "a".repeat(32), candidate_id: "b".repeat(32) }, state: "awaiting_decision", review };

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

test("an admissible candidate is shown exactly and only abandon is offered", () => {
  const html = render({ run: { schemaVersion: 1, run, archive_ref: archiveRef, phase: "awaiting_decision", rejection: null, outcome: admissible, decision: null }, candidate });
  assert.match(html, /Candidato ammissibile/);
  assert.match(html, /<dt>Inseriti<\/dt><dd>1<\/dd>/);
  assert.match(html, /<dt>Invariati<\/dt><dd>4<\/dd>/);
  assert.match(html, /<dt>Revisione<\/dt><dd>1 \(base nessuna\)<\/dd>/);
  assert.ok(buttons(html).includes("Abbandona candidato"));
  // No approval before U-CAD-06, and the APPROVE confirmation is never shown.
  assert.equal(buttons(html).filter(text => /approv/i.test(text)).length, 0);
  assert.doesNotMatch(html, /APPROVE/);
  // While a decision is awaited the set-up is locked.
  assert.match(html, /aria-disabled="true"[^>]*>Avvia run storica/);
  assert.match(html, /<select id="history-schema" disabled=""/);
});

test("an inadmissible outcome says why, from Rust's facts, and offers no decision", () => {
  const html = render({ run: { schemaVersion: 1, run, archive_ref: archiveRef, phase: "finished", rejection: null, outcome: partial, decision: null } });
  assert.match(html, /Non approvabile/);
  for (const fact of ["La run è parziale.", "Tracciati assenti: B1.", "Valutazioni Unknown: 3.", "Eventi senza origine: 2."]) assert.ok(html.includes(fact), fact);
  assert.doesNotMatch(html, /Candidato ammissibile|Abbandona candidato/);
  assert.match(html, /<td>B1<\/td><td><span[^>]*>Assente<\/span><\/td><td>—<\/td>/);
  // The verdict is the core's flag, not a completeness the view infers.
  const complete = render({ run: { schemaVersion: 1, run, archive_ref: archiveRef, phase: "finished", rejection: null,
    outcome: { ...admissible, approvable: false, candidate: null, missing_origins: "1" }, decision: null } });
  assert.match(complete, /Non approvabile/);
  assert.doesNotMatch(complete, /Candidato ammissibile/);
  assert.ok(complete.includes("Eventi senza origine: 1."));
  const failed = render({ run: { schemaVersion: 1, run, archive_ref: archiveRef, phase: "finished", rejection: "generation_conflict", outcome: null, decision: null } });
  assert.match(failed, /role="alert"[^>]*>L’archivio è cambiato durante la run/);
  const closed = render({ run: { schemaVersion: 1, run, archive_ref: archiveRef, phase: "finished", rejection: null, outcome: admissible, decision: "abandoned" } });
  assert.match(closed, /Candidato abbandonato: l’archivio non è stato modificato\./);
  assert.doesNotMatch(closed, /Abbandona candidato/);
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
  assert.equal(runActive({ schemaVersion: 1, run, archive_ref: archiveRef, phase: "awaiting_decision", rejection: null, outcome: admissible, decision: null }), true);
});
