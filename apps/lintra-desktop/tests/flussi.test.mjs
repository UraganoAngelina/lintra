// M-FLUSSI-02: the flow's archive (D-09, D-10, S-02) and Full of CAD/SIOC
// from Analisi with the automatic commit (author, 16 December 2026).
// Expected texts and shapes are the contract written in src/ipc.ts and
// docs/migration/ipc-v1/HISTORY.md, not captured output.
import assert from "node:assert/strict";
import { afterEach, test } from "node:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { mockIPC, clearMocks } from "@tauri-apps/api/mocks";
import { loadComponent } from "./tsx.mjs";
import { IpcError, analysisHistoryStart, historyArchiveFlow, historyArchiveState, historyKeyChoose } from "../src/ipc.ts";
import { activeArchiveText, commitText, flowArchiveText } from "../src/historical.ts";
import { INITIAL_RUN, reduceRun, startRun } from "../src/run.ts";

globalThis.window = { crypto: globalThis.crypto };
afterEach(clearMocks);
const archiveRef = "c".repeat(32);
const run = { schemaVersion: 1, instance_id: "a".repeat(32), run_id: "7" };
const key = { schemaVersion: 1, key_id: "synthetic-key" };
const held = { schemaVersion: 1, key, archive: { schemaVersion: 1, archive_ref: archiveRef, storage_format: "3", name: "storico-cad" }, rejection: null };
const active = { schemaVersion: 1, flow_id: "SIOC", name: "storico-sioc", default: true };
function mock(response, observe = () => {}) {
  mockIPC((command, bytes) => {
    assert.equal(command, "lintra_ipc");
    const request = JSON.parse(new TextDecoder().decode(bytes)); observe(request);
    return new TextEncoder().encode(JSON.stringify({ schemaVersion: 1, request_id: request.request_id, kind: "result", payload: response })).buffer;
  });
}
async function rejects(promise, code = "IPC_INVALID_MESSAGE") {
  await assert.rejects(promise, error => error instanceof IpcError && error.code === code);
}

test("the flow's archive: the request names only the schema, the reply only the folder name", async () => {
  for (const operation of ["default", "create_default", "select"]) {
    const reply = { schemaVersion: 2, state: held, active };
    mock(reply, r => { assert.equal(r.operation, `history_archive_${operation}`); assert.deepEqual(r.payload, { schemaVersion: 1, schema_ref: "i_schema_0" }); });
    assert.deepEqual(await historyArchiveFlow(operation, "i_schema_0"), { ...reply, imported: null });
  }
  const missing = { schemaVersion: 2, state: { ...held, archive: null, rejection: "archive_missing" }, active: null };
  mock(missing); assert.equal((await historyArchiveFlow("default", "i_schema_0")).state.rejection, "archive_missing");
  const imported = { schemaVersion: 2, lines: [{ schemaVersion: 1, organization: "organisation_namespace=1", revisions: "3", records: "6",
    periods: ["2026-01", "2026-01", "2026-02"] }], line_count: "1", organizations_differ: true, replaced: "storico-sioc-sostituito-20261216-101500" };
  mock({ schemaVersion: 2, state: held, active, imported }, r => assert.equal(r.operation, "history_archive_import"));
  assert.deepEqual((await historyArchiveFlow("import", "i_schema_0")).imported, imported);
  mock({ schemaVersion: 2, state: { ...held, archive: null, rejection: "archive_other_flow" }, active: null, imported: null });
  assert.equal((await historyArchiveFlow("import", "i_schema_0")).state.rejection, "archive_other_flow");
});

test("flow-archive replies outside the contract are protocol errors", async () => {
  for (const [operation, bad] of [
    ["default", { schemaVersion: 2, state: held, active, path: "/home" }], // no path, ever
    ["default", { schemaVersion: 2, state: { ...held, archive: null }, active }], // active only while held
    ["default", { schemaVersion: 2, state: { ...held, rejection: "key_length" }, active: null }], // not a flow refusal
    ["import", { schemaVersion: 2, state: held, active }], // an import always says what it imported
    ["select", { schemaVersion: 2, state: held, active: { ...active, default: "yes" } }],
  ]) {
    mock(bad);
    await rejects(historyArchiveFlow(operation, "i_schema_0"));
  }
  await rejects(historyArchiveFlow("delete", "i_schema_0"));
});

test("the remembered key: a failed reload is shown once, an unsaved choice keeps the key", async () => {
  mock({ schemaVersion: 1, key: null, archive: null, rejection: "key_reload_failed" });
  assert.equal((await historyArchiveState()).rejection, "key_reload_failed");
  mock({ schemaVersion: 1, key, archive: null, rejection: "settings_unsaved" });
  assert.deepEqual((await historyKeyChoose("synthetic-key")).key, key);
  mock({ schemaVersion: 1, key: null, archive: null, rejection: "settings_unsaved" });
  await rejects(historyKeyChoose("synthetic-key"));
});

test("Full from Analisi starts on the historical engine and falls back only when Rust says not_historical", async () => {
  mock({ schemaVersion: 2, run, rejection: null }, r => assert.deepEqual(r.payload, { schemaVersion: 1, plan_ref: "i_plan_3" }));
  assert.deepEqual(await analysisHistoryStart("i_plan_3"), { schemaVersion: 2, run, rejection: null });
  mock({ schemaVersion: 2, run: null, rejection: "key_missing" });
  assert.equal((await analysisHistoryStart("i_plan_3")).rejection, "key_missing");
  const events = [];
  const calls = [];
  const api = (answer, mode = "full") => ({
    resourceBudgetState: async () => ({ schemaVersion: 1, state: "unconfigured" }),
    planPrepare: async planRef => ({ plan_ref: planRef, mode }),
    validationStart: async () => { calls.push("ordinary"); return run; },
    validationState: async () => ({ schemaVersion: 1, state: "idle", run: null, outcome: null }),
    analysisHistoryStart: async () => { calls.push("historical"); return answer; },
  });
  await startRun(api({ run }), event => events.push(event), 1, "i_plan_3", null, "full");
  assert.deepEqual(calls, ["historical"]);
  assert.deepEqual(events.at(-1), { type: "started", token: 1, run, historical: true });
  calls.length = 0;
  await startRun(api({ run: null, ordinary: true, message: "x" }), event => events.push(event), 2, "i_plan_3", null, "full");
  assert.deepEqual(calls, ["historical", "ordinary"]);
  calls.length = 0;
  await startRun(api({ run: null, ordinary: false, message: "Nessuna chiave." }), event => events.push(event), 3, "i_plan_3", null, "full");
  assert.deepEqual(calls, ["historical"]);
  assert.deepEqual(events.at(-1), { type: "start_failed", token: 3, message: "Nessuna chiave." });
  // LocalOnly never asks the historical engine.
  calls.length = 0;
  await startRun(api({ run }, "local_only"), () => {}, 4, "i_plan_3", null, "local_only");
  assert.ok(reduceRun(INITIAL_RUN, { type: "budget_failed" }));
  assert.deepEqual(calls, ["ordinary"]);
});

test("Analisi says which archive is active, and what the run did to it", async () => {
  assert.match(activeArchiveText({ schemaVersion: 2, state: held, active, imported: null }), /storico-sioc \(predefinito del flusso\), chiave «synthetic-key»/);
  assert.match(activeArchiveText({ schemaVersion: 2, state: { ...held, archive: null, rejection: "archive_missing" }, active: null, imported: null }),
    /non ha ancora un archivio storico: crealo o importalo in Storico/);
  assert.match(activeArchiveText({ schemaVersion: 2, state: { ...held, archive: null, rejection: "key_missing" }, active: null, imported: null }), /Nessuna chiave/);
  const finished = { schemaVersion: 1, run, archive_ref: archiveRef, phase: "finished", rejection: null, decision: "approved",
    outcome: { approvable: true, status: "completed_valid", completeness: "complete", truncated: false, non_definitive: false, unknown_evaluations: "0",
      skipped_evaluations: "0", reference_completeness: "complete", missing_origins: "0", cross_run: null, traces: [], candidate: null },
    approval: { schemaVersion: 1, outcome: "committed", revision: "4", resolution: null, files: null }, terminal: {} };
  assert.equal(commitText(finished).title, "Storico aggiornato: revisione 4");
  const partial = { ...finished, decision: null, approval: null,
    outcome: { ...finished.outcome, approvable: false, completeness: "partial" } };
  assert.deepEqual(commitText(partial), { title: "Storico non aggiornato", detail: "La run è parziale." });
  const refused = { ...finished, decision: "not_approved", approval: { ...finished.approval, outcome: "destination_not_local", revision: null } };
  assert.match(commitText(refused).detail, /non risulta locale: lo storico non è stato aggiornato/);
  // T-UR-101: an uncertain write says what the read-only check found, and
  // the files already saved are named whatever the archive holds.
  const files = { schemaVersion: 1, published_roles: ["report", "summary", "audit", "audit_summary"], durability_confirmed: true };
  const settled = (resolution, revision = null, extra = {}) => commitText({ ...finished, decision: "outcome_unknown",
    approval: { schemaVersion: 1, outcome: "commit_outcome_unknown", revision, resolution, files, ...extra } });
  const saved = /File salvati: report, riepilogo, diff di audit, riepilogo dell’audit\.$/;
  assert.equal(settled("published", "5").title, "Storico aggiornato: revisione 5");
  assert.match(settled("published", "5").detail, saved);
  assert.equal(settled("unavailable").title, "Esito dello storico incerto");
  assert.match(settled("unavailable").detail, /potrebbe contenere il candidato/);
  assert.equal(settled("conflicting_submission").title, "Storico non aggiornato");
  assert.match(settled("conflicting_submission").detail, /un’altra presentazione con lo stesso ID/);
  assert.equal(settled("not_published").title, "Storico non aggiornato");
  const partly = settled(null, null, { outcome: "publication_failed", files: { ...files, published_roles: ["report"] } });
  assert.match(partly.detail, /l’archivio non è stato modificato\. File salvati: report\.$/);
  const { outcomeText } = await import("../src/run.ts");
  const failure = outcomeText({ schemaVersion: 1, kind: "technical_failure", error: {} }, false, true).detail;
  assert.match(failure, /non ha un report in Risultati/);
  assert.doesNotMatch(failure, /riprova|non ha prodotto/);
  assert.equal(commitText({ ...finished, phase: "running" }), null);
});

test("Storico offers the flow's archive actions only for a historical schema, with the key", async () => {
  const { HistoryView, INITIAL_HISTORY } = await loadComponent("History");
  const actions = new Proxy({}, { get: () => () => {} });
  const render = model => renderToStaticMarkup(createElement(HistoryView, { model: { ...INITIAL_HISTORY, ...model }, actions }));
  const flowButtons = /Crea l’archivio del flusso|Seleziona archivio storico|Importa archivio storico/g;
  assert.equal(render({ kind: null }).match(flowButtons), null);
  const keyless = render({ kind: "cross_run", schemaRef: "i_schema_0", archive: { schemaVersion: 1, key: null, archive: null, rejection: null } });
  assert.equal(keyless.match(flowButtons).length, 3);
  assert.match(keyless, /Carica la chiave per usare l’archivio storico del flusso/);
  assert.equal([...keyless.matchAll(/aria-disabled="true"[^>]*>(Crea l’archivio del flusso|Seleziona archivio storico|Importa archivio storico)</g)].length, 3);
  const ready = render({ kind: "cross_run", schemaRef: "i_schema_0", archive: held, flowArchive: { schemaVersion: 2, state: held, active, imported: null } });
  assert.match(ready, /Archivio storico attivo: storico-sioc/);
  assert.equal([...ready.matchAll(/aria-disabled="false"[^>]*>(Crea l’archivio del flusso|Seleziona archivio storico|Importa archivio storico)</g)].length, 3);
});

test("a rescan that answers after a new choice keeps that choice when Rust kept the listing (D-11)", async () => {
  const { INITIAL_SELECTION, reduce } = await import("../src/analysis.ts");
  const provenance = { schemaVersion: 1, bundle_source: "embedded", bundle_version: "v", bundle_manifest_status: "present" };
  const entry = (flow, ref) => ({ schemaVersion: 1, schema_ref: ref, flow_id: flow, schema_version: "1", trace_count: "1", default: true, provenance });
  const entries = [entry("CAD", "s_0"), entry("SIOC", "s_1")];
  let state = reduce(INITIAL_SELECTION, { type: "catalog_loaded", entries, keep: false });
  state = reduce(state, { type: "select_flow", flow: "SIOC" });
  assert.equal(state.schemaRef, "s_1");
  assert.equal(state.configuration.status, "loading");
  // The listing is unchanged: the in-flight selection survives the reply.
  const kept = reduce(state, { type: "catalog_loaded", entries, keep: true });
  assert.equal(kept.schemaRef, "s_1");
  assert.equal(kept.configuration.status, "loading");
  // A changed listing names other references: every choice starts again.
  const changed = reduce(state, { type: "catalog_loaded", entries: [entry("CAD", "s_2"), entry("SIOC", "s_3")], keep: false });
  assert.equal(changed.schemaRef, null);
  assert.equal(changed.flow, null);
});

// Codex R1-02: the automatic commit's failures are decoded, and only with the
// job closed as a technical failure, as the manual path.
test("an automatic commit that did not happen is read with its reason and a technical-failure terminal", async () => {
  const { historyRunState } = await import("../src/ipc.ts");
  const outcome = { schemaVersion: 1, approvable: true, status: "completed_valid", completeness: "complete", truncated: false, non_definitive: false,
    unknown_evaluations: "0", skipped_evaluations: "0", reference_completeness: "complete", missing_origins: "0", cross_run: null,
    traces: [{ schemaVersion: 1, trace_id: "1", presence: "present", records: "0" }],
    candidate: { schemaVersion: 1, state: "validated", audit: { schemaVersion: 1, inserted: "0", updated: "0", disappeared: "0", reactivated: "0", unchanged: "0" }, origins: [] } };
  const technical = { schemaVersion: 1, kind: "technical_failure", error: { schemaVersion: 1, category: "technical", code: "IPC_TECHNICAL_FAILURE" } };
  const frame = (approval, terminal) => ({ schemaVersion: 1, run, archive_ref: archiveRef, phase: "finished", rejection: null, outcome,
    decision: "not_approved", approval, terminal });
  const refused = { schemaVersion: 1, outcome: "destination_not_allowed", revision: null, resolution: null, files: null };
  mock(frame(refused, technical));
  const state = await historyRunState();
  assert.equal(state.approval.outcome, "destination_not_allowed");
  assert.deepEqual(commitText(state), { title: "Storico non aggiornato",
    detail: "I file di approvazione non si possono salvare nella cartella dati del tuo account: lo storico non è stato aggiornato." });
  const notWritten = { schemaVersion: 1, outcome: "commit_outcome_unknown", revision: null, resolution: "not_published", files: null };
  mock(frame(notWritten, technical));
  assert.equal((await historyRunState()).approval.resolution, "not_published");
  // Still refused: a not-approved run closed as a validation, or an uncertain
  // commit whose reconciliation did not find it unwritten.
  const validation = { schemaVersion: 1, kind: "validation", outcome: { schemaVersion: 1 } };
  mock(frame(refused, validation));
  await rejects(historyRunState());
  mock(frame({ ...notWritten, resolution: "unavailable" }, technical));
  await rejects(historyRunState());
});

// Codex R1-03: a configuration Rust dropped never stays on screen.
test("a rescan that dropped the acquired configuration resets the form even under the same reference", async () => {
  const { INITIAL_SELECTION, reduce } = await import("../src/analysis.ts");
  const provenance = { schemaVersion: 1, bundle_source: "external", bundle_version: null, bundle_manifest_status: "absent" };
  const entries = [{ schemaVersion: 1, schema_ref: "s_0", flow_id: "CAD", schema_version: "1", trace_count: "1", default: true, provenance }];
  const ready = { ...reduce(reduce(INITIAL_SELECTION, { type: "catalog_loaded", entries, keep: false }), { type: "select_flow", flow: "CAD" }),
    configuration: { status: "ready", token: 1, selection: { flow_id: "CAD", schema_version: "1", configuration_ref: "old_config" }, traces: [], parameters: [] } };
  const dropped = reduce(ready, { type: "catalog_loaded", entries, keep: false });
  assert.equal(dropped.configuration.status, "idle");
  assert.equal(dropped.schemaRef, null);
  const kept = reduce(ready, { type: "catalog_loaded", entries, keep: true });
  assert.equal(kept.configuration.status, "ready");
});

// Codex R1-04: Storico reads the list again and finds its schema by key.
test("Storico reconciles its chosen schema with a new listing by flow, version and source", async () => {
  const { INITIAL_HISTORY, reconcileSchemas } = await loadComponent("History");
  const provenance = { schemaVersion: 1, bundle_source: "embedded", bundle_version: "v", bundle_manifest_status: "present" };
  const entry = (flow, ref) => ({ schemaVersion: 1, schema_ref: ref, flow_id: flow, schema_version: "1", trace_count: "1", default: true, provenance });
  const before = { ...INITIAL_HISTORY, schemas: [entry("CAD", "c_0"), entry("SIOC", "c_1")], schemaRef: "c_1", kind: "cross_run", values: { x: "1" } };
  // Same references: nothing changes but the list.
  assert.deepEqual(reconcileSchemas(before, before.schemas), { model: before, rechoose: null });
  // Renamed by a rescan: SIOC is chosen again under its new reference.
  const renamed = reconcileSchemas(before, [entry("CAD", "c2_0"), entry("SIOC", "c2_1"), entry("ZZTEST", "c2_2")]);
  assert.equal(renamed.rechoose, "c2_1");
  assert.equal(renamed.model.schemaRef, null);
  assert.deepEqual(renamed.model.values, {});
  // Gone: the choice starts again, said in words.
  const gone = reconcileSchemas(before, [entry("CAD", "c3_0")]);
  assert.equal(gone.rechoose, null);
  assert.match(gone.model.message.text, /scegli di nuovo lo schema/);
  // Codex R2-01, the whole sequence: run active → listing renamed → run
  // ended → read again. While active nothing changes, the list included,
  // so once the run ends the schema is found again by key.
  const runState = phase => ({ schemaVersion: 1, run, archive_ref: archiveRef, phase, rejection: null, outcome: null, decision: null, approval: null,
    terminal: phase === "finished" ? { schemaVersion: 1, kind: "validation" } : null });
  const running = { ...before, run: runState("running") };
  const renamedList = [entry("CAD", "c4_0"), entry("SIOC", "c4_1")];
  const during = reconcileSchemas(running, renamedList);
  assert.equal(during.model, running);
  assert.equal(during.rechoose, null);
  const ended = { ...during.model, run: runState("finished") };
  const after = reconcileSchemas(ended, renamedList);
  assert.equal(after.rechoose, "c4_1");
  assert.equal(after.model.schemaRef, null);
  assert.deepEqual(after.model.schemas, renamedList);
  // Gone by the time the run ends: the choice starts again, said in words.
  const vanished = reconcileSchemas(ended, [entry("CAD", "c5_0")]);
  assert.equal(vanished.rechoose, null);
  assert.equal(vanished.model.schemaRef, null);
  assert.match(vanished.model.message.text, /scegli di nuovo lo schema/);
});

test("Storico reads the list again when its historical run ends (Codex R2-01)", async () => {
  // The effect that reads the list depends on the run being active: its end
  // reconciles, also while the section stays open.
  const source = (await import("node:fs")).readFileSync(new URL("../src/History.tsx", import.meta.url), "utf8");
  assert.match(source, /if \(!serviceReady \|\| !entered \|\| active\) return;/);
  assert.match(source, /\}, \[serviceReady, entered, active\]\);/);
});

test("structural preview accepts only the current reference and versioned summaries, never a native path", async () => {
  const { xlsx } = await import("../src/ipc.ts");
  const input = { schemaVersion: 2, import_ref: "one", missing_offset: "0" };
  const short = text => ({ schemaVersion: 1, text, complete: true });
  const trace = { schemaVersion: 2, id: short("1"), fields: "3", bytes: "13", keys: short("1") };
  const missing = { schemaVersion: 2, row: "4", name: short("Numero") };
  const preview = { ...input, phase: "preview", sheet: short("Tracciati"), cached: "0", traces: [trace], trace_count: "1",
    missing: [missing], missing_count: "1" };
  mock(preview);
  assert.deepEqual((await xlsx("xlsx_state", input)).missing, [{ row: "4", name: short("Numero") }]);
  // IPC v1 CONTRACT § grammar, lines 74–75. An integer 1 is well
  // formed but unsupported, unlike the missing nested version below.
  mock({ ...preview, traces: [{ ...trace, schemaVersion: 1 }] });
  await rejects(xlsx("xlsx_state", input), "IPC_UNSUPPORTED_VERSION");
  for (const bad of [{ ...preview, import_ref: "old" }, { ...preview, path: "not-an-ipc-field" },
    { ...preview, traces: [{ ...trace, bytes: 13 }] },
    { ...preview, missing: [{ row: "4", name: short("Numero") }] }, { ...preview, missing_count: "0" }, { ...preview, missing_offset: "1", missing_count: "2" }]) {
    mock(bad);
    await rejects(xlsx("xlsx_state", input));
  }
});

// Codex R2-01 (M-FLUSSI-05): the archive Storico names is the one its reads
// use. A restore, a choice or a new archive from «Chiave e archivio» makes
// Rust drop the flow's active archive; the real hook must stop naming it.
test("after a restore Storico names and reads the same archive, and so after every other archive change", async () => {
  const hooks = new URL("./hooks.mjs", import.meta.url).href;
  const { mount } = await import(hooks);
  const { loadWithHooks } = await import("./tsx.mjs");
  const { useHistory, HistoryView, INITIAL_HISTORY } = await loadWithHooks("History", hooks);
  const flowRef = "c".repeat(32), restoredRef = "d".repeat(32), chosenRef = "e".repeat(32), createdRef = "f".repeat(32);
  // Rust names each held archive by its folder (M-FLUSSI-07), or null.
  const holding = (ref, name) => ({ ...held, archive: { schemaVersion: 1, archive_ref: ref, storage_format: "3", name } });
  const restoredName = "storico-cad-ripristino-20261217-101500";
  const unnamedRef = "a".repeat(32);
  const chosen = [holding(chosenRef, "cad-dal-dialogo"), holding(unnamedRef, null)];
  const replies = {
    history_archive_restore: { schemaVersion: 2, state: holding(restoredRef, restoredName), restored: { schemaVersion: 1, name: restoredName,
      namespaces: "1", revisions: "2", records: "10", facts: "3" } },
    history_read_snapshots: { schemaVersion: 2, generation: null, snapshots: [], next: null, rejection: null },
    get history_archive_choose() { return chosen.shift(); },
    history_archive_create: holding(createdRef, "nuovo-cad"),
    history_key_choose: { schemaVersion: 1, key, archive: null, rejection: null },
  };
  const reads = [];
  mockIPC((_, bytes) => {
    const request = JSON.parse(new TextDecoder().decode(bytes));
    if (request.operation === "history_read_snapshots") reads.push(request.payload.archive_ref);
    const payload = replies[request.operation];
    assert.notEqual(payload, undefined, request.operation);
    return new TextEncoder().encode(JSON.stringify({ schemaVersion: 1, request_id: request.request_id, kind: "result", payload })).buffer;
  });
  const render = mount(() => useHistory(false, () => {}, false), { ...INITIAL_HISTORY, archive: holding(flowRef, "storico-cad"),
    flowArchive: { schemaVersion: 2, state: holding(flowRef, "storico-cad"), active: { ...active, flow_id: "CAD", name: "storico-cad" }, imported: null },
    schemaRef: "i_schema_0", kind: "snapshot", parameters: [{ schemaVersion: 1, parameter_id: "sending_ulss", value_kind: "text", namespace: true }],
    values: { sending_ulss: "501" } });
  const settle = async () => {
    for (let turn = 0; turn < 50 && render()[0].pending; turn += 1) await new Promise(resolve => setTimeout(resolve, 0));
    const [model, actions] = render();
    assert.equal(model.pending, false);
    return [model, actions, renderToStaticMarkup(createElement(HistoryView, { model, actions: new Proxy({}, { get: () => () => {} }) }))];
  };
  let [model, actions, html] = await settle();
  assert.match(html, /Archivio storico attivo: storico-cad \(predefinito del flusso\)/);

  actions.restoreArchive();
  [model, actions, html] = await settle();
  actions.readHistory();
  [model, actions, html] = await settle();
  assert.deepEqual(reads, [restoredRef]);
  assert.equal(model.archive.archive.archive_ref, restoredRef);
  assert.equal(model.message, null);
  assert.match(html, new RegExp(`Archivio storico in uso: «${restoredName}» \\(da «Chiave e archivio»\\)`));
  assert.doesNotMatch(html, /storico-cad \(predefinito del flusso\)/);

  // An archive picked in the dialog is named by its folder.
  actions.chooseArchive();
  [model, actions, html] = await settle();
  assert.equal(model.archive.archive.archive_ref, chosenRef);
  assert.match(html, /Archivio storico in uso: «cad-dal-dialogo» \(da «Chiave e archivio»\)/);
  assert.doesNotMatch(html, new RegExp(`${restoredName}|predefinito del flusso`));
  // A folder name Rust withholds leaves the generic wording.
  actions.chooseArchive();
  [model, actions, html] = await settle();
  assert.equal(model.archive.archive.archive_ref, unnamedRef);
  assert.match(html, /Archivio storico in uso: quello scelto in «Chiave e archivio»/);
  assert.doesNotMatch(html, /cad-dal-dialogo|predefinito del flusso/);

  actions.setArchiveName("nuovo-cad");
  [model, actions] = render();
  actions.createArchive();
  [model, actions, html] = await settle();
  assert.equal(model.archive.archive.archive_ref, createdRef);
  assert.match(html, /Archivio storico in uso: «nuovo-cad» \(da «Chiave e archivio»\)/);

  actions.setKeyId("synthetic-key");
  [model, actions] = render();
  actions.chooseKey();
  [model, actions, html] = await settle();
  assert.equal(model.message, null);
  assert.equal(model.archive.archive, null);
  assert.match(html, /Nessun archivio storico in uso/);
  // «nuovo-cad» stays only as the typed value of the «Nuovo archivio» field.
  assert.doesNotMatch(html, /Archivio storico in uso: «nuovo-cad»|predefinito del flusso/);
});

test("T-UR-107: entering Analisi during a run rescans the schemas when the run ends, once", async () => {
  const hooks = new URL("./hooks.mjs", import.meta.url).href;
  const { live } = await import(hooks);
  const { useAnalysisSelection } = await (await import("./tsx.mjs")).loadWithHooks("AnalysisForm", hooks);
  let rescans = 0;
  mockIPC((_, bytes) => {
    const { request_id, operation } = JSON.parse(new TextDecoder().decode(bytes));
    if (operation === "catalog_refresh") rescans += 1;
    const payload = operation === "catalog_refresh" ? { schemaVersion: 1, catalog_ref: "c", selection_kept: true }
      : { schemaVersion: 1, offset: "0", entries: [], next_offset: null, catalog_ref: "c" };
    return new TextEncoder().encode(JSON.stringify({ schemaVersion: 1, request_id, kind: "result", payload })).buffer;
  });
  const render = live(useAnalysisSelection);
  const steps = [];
  const step = async (label, ...args) => { const [, , refresh] = render(...args); await new Promise(resolve => setTimeout(resolve, 0)); steps.push([label, rescans]); return refresh; };
  await step("service starting", false, true, false);
  await step("first entry", true, true, false);
  await step("run started here", true, true, true);
  await step("run ended here", true, true, false);
  await step("run again", true, true, true);
  await step("in Risultati", true, false, true);
  await step("back during the run", true, true, true);
  await step("run ended", true, true, false);
  await step("in Risultati, idle", true, false, false);
  const refresh = await step("back, idle", true, true, false);
  refresh();
  await step("Aggiorna elenco", true, true, false);
  render.end();
  assert.deepEqual(steps, [["service starting", 0], ["first entry", 1], ["run started here", 1], ["run ended here", 1], ["run again", 1], ["in Risultati", 1],
    ["back during the run", 1], ["run ended", 2], ["in Risultati, idle", 2], ["back, idle", 3], ["Aggiorna elenco", 4]]);
});

const importedLine = { schemaVersion: 1, organization: "organisation_namespace=1", revisions: "3", records: "6", periods: ["2026-01"] };
const importedNow = { schemaVersion: 2, lines: [importedLine], line_count: "1", organizations_differ: false, replaced: null };
test("T-UR-127: a long imported archive is a counted list, never an unreadable reply", async () => {
  const reply = imported => ({ schemaVersion: 2, state: held, active, imported });
  const full = { ...importedNow, lines: Array(32).fill(importedLine), line_count: "5000" };
  mock(reply(full));
  const flow = await historyArchiveFlow("import", "i_schema_0");
  assert.match(flowArchiveText(flow).text, /6 record; e altre 4968 organizzazioni o linee\./);
  for (const bad of [{ ...full, lines: Array(33).fill(importedLine) }, { ...full, line_count: "31" }, { ...full, line_count: 5000 },
    { ...importedNow, lines: [{ ...importedLine, periods: Array(33).fill("2026-01") }] }]) {
    mock(reply(bad)); await rejects(historyArchiveFlow("import", "i_schema_0"));
  }
});

test("T-UR-121, T-UR-122: the outcome of an operation is said next to the archive in use", () => {
  const flow = (rejection, imported = null, current = active) => ({ schemaVersion: 2, state: { ...held, archive: current && held.archive, rejection }, active: current, imported });
  assert.equal(flowArchiveText(flow(null)), null);
  // Refused, or declined, while another archive stays active.
  for (const [code, text] of [["archive_other_flow", /un altro flusso/], ["import_declined", /Import annullato/], ["archive_busy", /in uso da un altro processo/]]) {
    const said = flowArchiveText(flow(code));
    assert.match(said.text, text); assert.equal(said.alert, true);
  }
  assert.deepEqual([flowArchiveText(flow(null, importedNow)).alert, /importato ed attivo/.test(flowArchiveText(flow(null, importedNow)).text)], [false, true]);
  // Installed but not reopened, and active but not remembered.
  const closed = flowArchiveText(flow("archive_busy", importedNow, null));
  assert.match(closed.text, /importato, ma non attivo: .*in uso da un altro processo/); assert.equal(closed.alert, true);
  const unsaved = flowArchiveText(flow("settings_unsaved", importedNow));
  assert.match(unsaved.text, /importato ed attivo: .*vale per questa sessione/); assert.equal(unsaved.alert, true);
  // T-UR-120: neither state invites to create an empty archive.
  assert.match(activeArchiveText(flow("import_interrupted", null, null)), /non usa né crea un altro archivio/);
  assert.match(flowArchiveText(flow("import_undone")).text, /rimesso al suo posto l’archivio precedente/);
});

/** The real hook of Storico with its effects, over scripted replies: each
 * operation answers a DTO, or throws to lose the reply. */
async function storico(replies) {
  const hooks = new URL("./hooks.mjs", import.meta.url).href;
  const { live } = await import(hooks);
  const { loadWithHooks } = await import("./tsx.mjs");
  const { useHistory, HistoryView } = await loadWithHooks("History", hooks);
  const sent = [];
  mockIPC((_, bytes) => {
    const request = JSON.parse(new TextDecoder().decode(bytes));
    sent.push(request);
    assert.ok(request.operation in replies, request.operation);
    const reply = replies[request.operation];
    const payload = typeof reply === "function" ? reply(request.payload) : reply;
    return new TextEncoder().encode(JSON.stringify({ schemaVersion: 1, request_id: request.request_id, kind: "result", payload })).buffer;
  });
  const render = live(useHistory);
  let entered = true;
  const settle = async (until = () => true) => {
    let found;
    for (let turn = 0; turn < 400; turn += 1) {
      found = render(true, () => {}, entered);
      if (turn > 20 && !found[0].pending && until(found[0])) break;
      await new Promise(resolve => setTimeout(resolve, 5));
    }
    assert.ok(until(found[0]), JSON.stringify(found[0].message));
    return found;
  };
  return { sent, settle, enter: value => { entered = value; }, end: () => render.end(),
    html: model => renderToStaticMarkup(createElement(HistoryView, { model, actions: new Proxy({}, { get: () => () => {} }) })) };
}
const idleRun = { schemaVersion: 1, run: null, archive_ref: null, phase: null, rejection: null, outcome: null, decision: null, approval: null, terminal: null };
const catalogReply = { schemaVersion: 1, offset: "0", next_offset: null, catalog_ref: "c", entries: [{ schemaVersion: 1, schema_ref: "i_schema_0",
  flow_id: "SIOC", schema_version: "2026.01", trace_count: "1", default: true,
  provenance: { schemaVersion: 1, bundle_source: "embedded", bundle_version: "synthetic-v1", bundle_manifest_status: "present" } }] };

test("T-UR-123: a remembered key that cannot be loaded is said when the section opens", async t => {
  const page = { ...storicoReplies(), history_archive_state: { schemaVersion: 1, key: null, archive: null, rejection: "key_reload_failed" } };
  const view = await storico(page);
  t.after(view.end);
  const [model] = await view.settle();
  assert.match(view.html(model), /role="alert"[^>]*>La chiave ricordata per il tuo account non si è potuta caricare: sceglila di nuovo\./);
  assert.match(view.html(model), /aria-disabled="true"[^>]*>Scegli il file della chiave/); // needs the Key ID first
  // Nothing remembered, or loaded: no warning.
  for (const state of [{ schemaVersion: 1, key: null, archive: null, rejection: null }, held]) {
    const quiet = await storico({ ...page, history_archive_state: state });
    assert.equal((await quiet.settle())[0].message, null);
    quiet.end();
  }
});

function storicoReplies() {
  return {
    history_archive_state: held, history_run_state: idleRun, catalog_page: catalogReply,
    history_namespace_parameters: { schemaVersion: 1, schema_ref: "i_schema_0", kind: "cross_run", parameters: [], rejection: null },
    history_run_traces: { schemaVersion: 1, schema_ref: "i_schema_0", traces: [{ schemaVersion: 1, trace_id: "1", input: null }], rejection: null },
    history_archive_default: { schemaVersion: 2, state: held, active },
  };
}

test("T-UR-119: back from Analisi, Storico names and copies the archive Rust holds now", async t => {
  const cad = "d".repeat(32);
  const replies = { ...storicoReplies(), history_archive_backup: { schemaVersion: 2, rejection: null,
    backup: { schemaVersion: 1, name: "storico-sioc-20261226-100000", storage_format: "3" } } };
  const view = await storico(replies);
  t.after(view.end);
  let [model, actions] = await view.settle();
  actions.chooseSchema("i_schema_0");
  [model, actions] = await view.settle(m => m.flowArchive !== null);
  view.enter(false);
  await view.settle();
  // Analisi resolved the CAD archive; resolving SIOC again gives a new reference.
  const again = "e".repeat(32);
  replies.history_archive_state = { ...held, archive: { ...held.archive, archive_ref: cad, name: "storico-cad" } };
  replies.history_archive_default = { schemaVersion: 2, state: { ...held, archive: { ...held.archive, archive_ref: again } }, active };
  view.enter(true);
  [model, actions] = await view.settle(m => m.archive.archive.archive_ref === again);
  assert.match(view.html(model), /Archivio storico attivo: storico-sioc/);
  actions.backupArchive();
  [model] = await view.settle(m => m.message !== null);
  assert.match(model.message.text, /Backup verificato: «storico-sioc-20261226-100000»/);
  assert.equal(view.sent.findLast(r => r.operation === "history_archive_backup").payload.archive_ref, again);
});

test("T-UR-124: a lost reply to the first start attaches to the accepted run and never starts twice", async () => {
  const running = { ...idleRun, run, archive_ref: archiveRef, phase: "running" };
  const lost = () => { throw new Error("lost"); };
  const gate = { schemaVersion: 1, run, state: "checking", audit: null, confirmation_ref: null };
  // The start's reply is lost, or its first read back; or both of them.
  for (const failures of [{ start: true, reads: 0 }, { start: false, reads: 2 }, { start: true, reads: 2 }]) {
    let accepted = false, reads = failures.reads;
    const view = await storico({ ...storicoReplies(),
      history_run_state: () => { if (!accepted) return idleRun; if (reads-- > 0) lost(); return running; },
      history_run_start: () => { accepted = true; if (failures.start) lost(); return { schemaVersion: 2, run, rejection: null }; },
      validation_budget: gate });
    let [model, actions] = await view.settle();
    actions.chooseSchema("i_schema_0");
    [model, actions] = await view.settle(m => m.kind !== null);
    actions.setSubmissionId("T1"); actions.setPolicy("strict");
    [model, actions] = await view.settle();
    actions.start();
    [model] = await view.settle(m => m.run?.run != null);
    assert.deepEqual(model.run.run, run);
    assert.equal(model.message, null);
    assert.match(view.html(model), />Interrompi</);
    assert.equal(view.sent.filter(r => r.operation === "history_run_start").length, 1);
    view.end();
  }
  // Nothing was accepted: the failure is said and the start stays available.
  const view = await storico({ ...storicoReplies(), history_run_start: lost });
  let [model, actions] = await view.settle();
  actions.chooseSchema("i_schema_0");
  [model, actions] = await view.settle(m => m.kind !== null);
  actions.setSubmissionId("T1"); actions.setPolicy("strict");
  [model, actions] = await view.settle();
  actions.start();
  [model] = await view.settle(m => m.message !== null);
  assert.equal(model.message.alert, true);
  assert.equal(model.run.run, null);
  view.end();
});

// IR-06b: a start refused as `import_interrupted` releases the archive, a check
// or a read does not. What was read goes, the reason stays, and coming back
// takes the archive put back.
test("a refusal for an interrupted import leaves none of the data shown", async t => {
  const other = { ...held, archive: { ...held.archive, archive_ref: "e".repeat(32), name: "alternativo" } };
  const released = { ...held, archive: null };
  const page = { schemaVersion: 2, generation: "0", snapshots: [], next: null, rejection: null };
  const refusals = {
    start: ["history_run_start", { schemaVersion: 2, run: null, rejection: "import_interrupted" }],
    check: ["history_namespace_check", { schemaVersion: 2, preflight: null, rejection: "import_interrupted" }],
    readHistory: ["history_read_snapshots", { schemaVersion: 2, generation: null, snapshots: null, next: null, rejection: "import_interrupted" }],
    diff: ["history_read_diff", { schemaVersion: 2, started: false, rejection: "import_interrupted" }],
    findRecord: ["history_read_record", { schemaVersion: 2, disposition: "rejected", reason: "import_interrupted", field_id: null, generation: null, occurrence: null }],
  };
  for (const [action, [operation, refusal]] of Object.entries(refusals)) for (const now of [released, other, null]) {
    const replies = { ...storicoReplies(), history_archive_choose: other, history_read_snapshots: page };
    const view = await storico(replies);
    t.after(view.end);
    let [model, actions] = await view.settle();
    actions.chooseSchema("i_schema_0");
    [model, actions] = await view.settle(m => m.flowArchive !== null);
    actions.chooseArchive();
    [model, actions] = await view.settle(m => m.archive.archive.name === "alternativo");
    actions.readHistory();
    actions.setPolicy("strict");
    actions.setSubmissionId("T1");
    [model, actions] = await view.settle(m => m.history !== null && m.policy !== null);
    replies[operation] = refusal;
    // Even when Rust's state is lost, the archive is not taken as still held.
    replies.history_archive_state = now ?? (() => { throw new Error("lost"); });
    actions[action]("1");
    [model, actions] = await view.settle(m => m.message !== null);
    const label = `${action} ${now?.archive?.name ?? now}`;
    assert.match(model.message.text, /Un import si è interrotto/, label);
    assert.equal(model.archive.archive?.archive_ref, now?.archive?.archive_ref, label);
    assert.deepEqual([model.history, model.diff, model.preflight, model.readNote], [null, null, null, null], label);
    assert.doesNotMatch(view.html(model), /Nessuna revisione approvata/, label);
    // IR-11: released by the block, not a flow that never had an archive.
    if (now?.archive == null) {
      assert.doesNotMatch(view.html(model), /Nessun archivio storico in uso/, label);
      assert.match(view.html(model), /Finché non torna, Lintra non usa né crea un altro archivio/, label);
    }
    // Back in the section, the archive put back is resolved again.
    replies.history_archive_state = released;
    replies.history_archive_default = { schemaVersion: 2, state: { ...held, rejection: "import_undone" }, active };
    view.enter(false);
    await view.settle();
    view.enter(true);
    [model] = await view.settle(m => m.archive.archive?.archive_ref === held.archive.archive_ref);
    assert.match(model.message.text, /ha rimesso al suo posto l’archivio precedente/, label);
    view.end();
  }
});

test("a refusal that keeps the archive leaves it in use", async t => {
  const replies = { ...storicoReplies(), history_namespace_check: { schemaVersion: 2, preflight: null, rejection: "invalid_binding" } };
  const view = await storico(replies);
  t.after(view.end);
  let [model, actions] = await view.settle();
  actions.chooseSchema("i_schema_0");
  [model, actions] = await view.settle(m => m.flowArchive !== null);
  actions.setSubmissionId("T1");
  [model, actions] = await view.settle();
  actions.check();
  [model] = await view.settle(m => m.message !== null);
  assert.equal(model.archive.archive.archive_ref, held.archive.archive_ref);
  assert.equal(model.preflight.rejection, "invalid_binding");
});
