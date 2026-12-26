// T-MIG-P5-05: run screen, throttled progress and the D09 soft-budget
// dialog. Acceptance: responsive UI with bounded memory and messages
// coherent with Rust; no frontend budget check, no fabricated warning.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { afterEach, test } from "node:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { mockIPC, clearMocks } from "@tauri-apps/api/mocks";
import { loadComponent } from "./tsx.mjs";
import { IpcError, resourceBudgetState, validationBudget, validationBudgetDecide } from "../src/ipc.ts";
import { INITIAL_SELECTION, reduce } from "../src/analysis.ts";
import {
  BUDGET_INVALID, COMMIT_UNREAD, INITIAL_RUN, POLL_MS, PREVIOUS_REPORT_NOTE, START_BUSY, START_FAILED, acknowledge, activeText, budgetText, busy, canStart, decide, gateOpen, outcomeText, pollRun,
  laterRun, previousReportShown, readCommit, recoverRun, reduceRun, startRun,
} from "../src/run.ts";

globalThis.window = { crypto: globalThis.crypto };
afterEach(clearMocks);

const run = { schemaVersion: 1, instance_id: "a".repeat(32), run_id: "1" };
const other = { ...run, run_id: "2" };
const audit = { schemaVersion: 1, input_bytes: "140000", reference_bytes: "0", missing_reference_files: "0",
  input_budget: "65536", reference_budget: null, input_budget_exceeded: true, reference_budget_exceeded: false };
const warned = { schemaVersion: 1, run, state: "confirmation_required", audit, confirmation_ref: "0123456789abcdef0123456789abcdef" };
const reports = { xlsx: true, jsonl: true, csv: false };
const progress = (sequence, records = "10") => ({ schemaVersion: 1, run, sequence, phase: "local_validation", trace_ref: "trace_0", trace_records: records, cross_records: "0" });
const snapshot = (state, outcome = null) => ({ schemaVersion: 1, state, run, plan_ref: "plan_1", mode: "local_only", cancel_requested: false, outcome });
const valid = { schemaVersion: 1, kind: "validation", status: "completed_valid", completeness: "complete", truncated: false, report_available: true };

function mock(response, observe = () => {}) {
  mockIPC((command, bytes) => {
    const request = JSON.parse(new TextDecoder().decode(bytes)); observe(request);
    return new TextEncoder().encode(JSON.stringify({ schemaVersion: 1, request_id: request.request_id, kind: "result", payload: response })).buffer;
  });
}

test("budget DTOs are exact and flags must agree with the counters Rust sent", async () => {
  mock({ schemaVersion: 1, state: "unconfigured", input_bytes: null, reference_bytes: null }, r => assert.deepEqual(r.payload, { schemaVersion: 1 }));
  assert.equal((await resourceBudgetState()).state, "unconfigured");
  mock({ schemaVersion: 1, state: "configured", input_bytes: "18446744073709551615", reference_bytes: null });
  assert.equal((await resourceBudgetState()).input_bytes, "18446744073709551615");
  for (const bad of [{ schemaVersion: 1, state: "invalid", input_bytes: "1", reference_bytes: null },
    { schemaVersion: 1, state: "configured", input_bytes: "0", reference_bytes: null },
    { schemaVersion: 1, state: "configured", input_bytes: 10, reference_bytes: null },
    { schemaVersion: 1, state: "configured", input_bytes: null, reference_bytes: null, path: "/home/x" },
    { schemaVersion: 1, state: "skip", input_bytes: null, reference_bytes: null }]) {
    mock(bad); await assert.rejects(() => resourceBudgetState(), IpcError);
  }
  mock(warned, r => assert.deepEqual(r.payload, { schemaVersion: 1, run }));
  assert.deepEqual(await validationBudget(run), warned);
  for (const bad of [{ ...warned, run: other }, { ...warned, confirmation_ref: null },
    { ...warned, audit: { ...audit, input_budget_exceeded: false } },          // warning without a crossed threshold
    { ...warned, audit: { ...audit, input_bytes: "100" } },                    // flag disagrees with counters
    { ...warned, state: "within_budget", confirmation_ref: null },             // within while exceeded
    { ...warned, state: "proceeded" },                                         // handle outside the pending state
    { ...warned, state: "checking", confirmation_ref: null },                  // audit before the preflight ends
    { ...warned, audit: { ...audit, measurement_source: "x" } }]) {
    mock(bad); await assert.rejects(() => validationBudget(run), IpcError);
  }
  mock({ schemaVersion: 1, run, disposition: "proceeding" }, r => assert.deepEqual(r.payload,
    { schemaVersion: 1, run, confirmation_ref: warned.confirmation_ref, decision: "proceed" }));
  assert.equal(await validationBudgetDecide(run, warned.confirmation_ref, "proceed"), "proceeding");
  mock({ schemaVersion: 1, run, disposition: "proceeding" });
  await assert.rejects(() => validationBudgetDecide(run, warned.confirmation_ref, "cancel"), IpcError);
  await assert.rejects(() => validationBudgetDecide(run, "a/b", "proceed"), IpcError);
});

/** Scripted API: each call returns the next reply of its queue. */
function api(script, calls = []) {
  const take = name => (...args) => {
    calls.push([name, ...args]);
    const queue = script[name];
    if (!queue || queue.length === 0) return Promise.reject(new Error(`unexpected ${name}`));
    const reply = queue.shift();
    return reply instanceof Error ? Promise.reject(reply) : Promise.resolve(reply);
  };
  return Object.fromEntries(["resourceBudgetState", "planPrepare", "validationStart", "validationState", "validationProgress",
    "validationBudget", "validationBudgetDecide", "validationAcknowledge"].map(name => [name, take(name)]));
}
const unconfigured = { schemaVersion: 1, state: "unconfigured", input_bytes: null, reference_bytes: null };

test("start freezes the plan in Rust, then starts it; an invalid budget never starts", async () => {
  let state = reduceRun(INITIAL_RUN, { type: "start", reports });
  assert.ok(busy(state));
  assert.equal(reduceRun(state, { type: "start", reports }), state, "one start at a time");
  const events = [];
  const calls = [];
  await startRun(api({ resourceBudgetState: [unconfigured], planPrepare: [{ plan_ref: "plan_1", mode: "local_only" }], validationStart: [run] }, calls),
    e => events.push(e), state.view.token, "plan_1", null);
  assert.deepEqual(calls.map(c => c[0]), ["resourceBudgetState", "planPrepare", "validationStart"]);
  for (const event of events) state = reduceRun(state, event);
  assert.equal(state.view.status, "active");
  assert.deepEqual(state.view.reports, reports, "formats frozen with the run");

  let invalid = reduceRun(INITIAL_RUN, { type: "start", reports });
  const later = [];
  const invalidCalls = [];
  await startRun(api({ resourceBudgetState: [{ ...unconfigured, state: "invalid" }] }, invalidCalls), e => later.push(e), invalid.view.token, "plan_1", null);
  assert.deepEqual(invalidCalls.map(c => c[0]), ["resourceBudgetState"], "no prepare or start with an invalid budget");
  for (const event of later) invalid = reduceRun(invalid, event);
  assert.deepEqual(invalid.view, { status: "failed", message: BUDGET_INVALID });

  let refused = reduceRun(INITIAL_RUN, { type: "start", reports });
  const failed = [];
  await startRun(api({ resourceBudgetState: [unconfigured, unconfigured], planPrepare: [{ plan_ref: "plan_1", mode: "local_only" }],
    validationStart: [new IpcError("IPC_BUSY")], validationState: [{ schemaVersion: 1, state: "idle", run: null, outcome: null }] }),
    e => failed.push(e), refused.view.token, "plan_1", null);
  await new Promise(resolve => setTimeout(resolve, 0));
  for (const event of failed) refused = reduceRun(refused, event);
  assert.deepEqual(refused.view, { status: "failed", message: START_BUSY });
  assert.ok(!busy(refused));
});

test("P505-02: a corrected or removed invalid budget is honoured by the next Avvia without restart", async () => {
  let state = reduceRun(INITIAL_RUN, { type: "budget_loaded", budget: { ...unconfigured, state: "invalid" } });
  assert.ok(canStart(state), "the stored invalid state never blocks the start: Avvia reads the file again");
  for (const [budget, expected] of [[{ ...unconfigured, state: "invalid" }, "failed"],
    [{ schemaVersion: 1, state: "configured", input_bytes: "10", reference_bytes: null }, "active"],
    [unconfigured, "active"]]) {
    state = reduceRun({ ...state, view: { status: "idle" } }, { type: "start", reports });
    const events = [];
    const calls = [];
    await startRun(api({ resourceBudgetState: [budget], planPrepare: [{ plan_ref: "plan_1", mode: "local_only" }], validationStart: [run] }, calls),
      e => events.push(e), state.view.token, "plan_1", null);
    for (const event of events) state = reduceRun(state, event);
    assert.equal(state.view.status, expected, budget.state);
    assert.equal(state.budget.state, budget.state, "the status line shows the file just read");
    if (budget.state === "invalid") assert.deepEqual(calls.map(c => c[0]), ["resourceBudgetState"], "still refused while invalid");
  }
});

test("P505-04: after a lost start reply the client resynchronizes with the run Rust accepted, never restarts it", async () => {
  const running = { schemaVersion: 1, state: "preparing", run, plan_ref: "plan_1", mode: "local_only", cancel_requested: false, outcome: null };
  const attempt = async (current, previous) => {
    let state = reduceRun(INITIAL_RUN, { type: "start", reports });
    const calls = [];
    await startRun(api({ resourceBudgetState: [unconfigured, unconfigured], planPrepare: [{ plan_ref: "plan_1", mode: "local_only" }],
      validationStart: [new IpcError("IPC_TECHNICAL_FAILURE")], validationState: [current] }, calls),
      e => { state = reduceRun(state, e); }, state.view.token, "plan_1", previous);
    await new Promise(resolve => setTimeout(resolve, 0));
    assert.equal(calls.filter(c => c[0] === "validationStart").length, 1, "no blind retry of start");
    assert.deepEqual(calls.find(c => c[0] === "validationState"), ["validationState", null], "reads the current run");
    return state;
  };
  const attached = await attempt(running, null);
  assert.equal(attached.view.status, "active");
  assert.deepEqual(attached.view.run, run, "monitoring resumes on the accepted run");
  for (const [current, previous, why] of [
    [{ schemaVersion: 1, state: "idle", run: null, outcome: null }, null, "nothing accepted"],
    [{ ...running, plan_ref: "plan_9" }, null, "another plan"],
    [{ ...running, state: "terminal", outcome: { schemaVersion: 1, kind: "not_started", reason: "cancelled" }, cancel_requested: true }, run, "the previous run"],
  ]) {
    const state = await attempt(current, previous);
    assert.deepEqual(state.view, { status: "failed", message: START_FAILED }, why);
  }
  let lost = reduceRun(INITIAL_RUN, { type: "start", reports });
  const token = lost.view.token;
  await startRun(api({ resourceBudgetState: [unconfigured, unconfigured], planPrepare: [{ plan_ref: "plan_1", mode: "local_only" }],
    validationStart: [new IpcError("IPC_TECHNICAL_FAILURE")], validationState: [new IpcError("IPC_TECHNICAL_FAILURE")] }),
    e => { lost = reduceRun(lost, e); }, token, "plan_1", null);
  assert.deepEqual(lost.view, { status: "failed", message: START_FAILED }, "no state, no guess");
});

function active() {
  const started = reduceRun(INITIAL_RUN, { type: "start", reports });
  return reduceRun(started, { type: "started", token: started.view.token, run });
}

test("polling reads state first, keeps one sample, ignores late and foreign replies", async () => {
  let state = active();
  const events = [];
  const again = await pollRun(api({ validationState: [snapshot("running")], validationProgress: [progress("5")], validationBudget: [{ ...warned, state: "unconfigured", audit: null, confirmation_ref: null }] }),
    e => events.push(e), run, true);
  assert.equal(again, true);
  for (const event of events) state = reduceRun(state, event);
  assert.equal(state.view.progress.sequence, "5");
  assert.equal(gateOpen(state.view.gate), false, "an unconfigured gate is not read again");
  // Older or repeated sequence and another run's data change nothing.
  for (const event of [{ type: "progress", progress: progress("4", "999") }, { type: "progress", progress: progress("5", "999") },
    { type: "progress", progress: { ...progress("9"), run: other } }, { type: "gate", gate: { ...warned, run: other } },
    { type: "snapshot", snapshot: { ...snapshot("running"), run: other } }]) {
    assert.equal(reduceRun(state, event), state, event.type);
  }
  // The terminal is acknowledged and final: late samples cannot reopen it.
  const end = [];
  const calls = [];
  assert.equal(await pollRun(api({ validationState: [snapshot("terminal", valid)], validationProgress: [progress("6", "4000000")],
    validationAcknowledge: [undefined] }, calls), e => end.push(e), run, false), false);
  assert.deepEqual(calls.map(c => c[0]), ["validationState", "validationProgress", "validationAcknowledge"]);
  for (const event of end) state = reduceRun(state, event);
  assert.equal(state.view.status, "terminal");
  assert.equal(state.view.progress.trace_records, "4000000", "the terminal shows the final count, not an older sample");
  // A failing progress channel never hides the terminal.
  let sealed = active();
  await pollRun(api({ validationState: [snapshot("terminal", valid)], validationProgress: [new IpcError("IPC_TECHNICAL_FAILURE")],
    validationAcknowledge: [undefined] }), e => { sealed = reduceRun(sealed, e); }, run, false);
  assert.equal(sealed.view.status, "terminal");
  // P505-03: progress, gate and ack all failing (poisoned shared lock):
  // the authoritative terminal is shown anyway, the ack is retried apart.
  const technical = { schemaVersion: 1, kind: "technical_failure", error: { schemaVersion: 1, category: "technical", code: "IPC_TECHNICAL_FAILURE" } };
  let poisoned = reduceRun(active(), { type: "gate", gate: { ...warned, state: "checking", audit: null, confirmation_ref: null } });
  const failing = new IpcError("IPC_TECHNICAL_FAILURE");
  assert.equal(await pollRun(api({ validationState: [snapshot("terminal", technical)], validationProgress: [failing], validationBudget: [failing],
    validationAcknowledge: [failing] }), e => { poisoned = reduceRun(poisoned, e); }, run, true), false);
  assert.equal(poisoned.view.status, "terminal");
  assert.deepEqual(poisoned.view.outcome, technical);
  assert.equal(poisoned.view.acknowledged, false);
  assert.ok(!busy(poisoned), "the form is released");
  assert.ok(!canStart(poisoned), "a new start waits for the ack Rust requires");
  assert.equal(await acknowledge(api({ validationAcknowledge: [failing] }), e => { poisoned = reduceRun(poisoned, e); }, run), false);
  assert.equal(await acknowledge(api({ validationAcknowledge: [undefined] }), e => { poisoned = reduceRun(poisoned, e); }, run), true);
  assert.equal(poisoned.view.acknowledged, true);
  assert.deepEqual(poisoned.view.outcome, technical, "the ack never changes the outcome");
  assert.ok(canStart(poisoned));
  assert.equal(reduceRun(state, { type: "progress", progress: progress("99") }), state);
  assert.ok(!busy(state));
  assert.ok(POLL_MS >= 100, "throttled: never a request per record or per frame");
});

test("Annulla and Procedi comunque send the exact handle once; a refused decision changes nothing", async () => {
  let state = reduceRun(active(), { type: "gate", gate: warned });
  assert.equal(activeText(state.view), "I file superano la soglia di avviso configurata: scegli come procedere.");
  const events = [];
  const calls = [];
  await decide(api({ validationBudgetDecide: ["proceeding"], validationBudget: [{ ...warned, state: "proceeded", confirmation_ref: null }] }, calls),
    e => { events.push(e); state = reduceRun(state, e); }, warned, "proceed");
  assert.deepEqual(calls[0], ["validationBudgetDecide", run, warned.confirmation_ref, "proceed"]);
  assert.equal(state.view.gate.state, "proceeded");
  assert.equal(state.view.deciding, false);
  // A second click while deciding is ignored by the reducer.
  let pending = reduceRun(reduceRun(active(), { type: "gate", gate: warned }), { type: "decide" });
  assert.equal(reduceRun(pending, { type: "decide" }), pending);
  // Stale handle: an explicit message, the state stays the one Rust reports.
  await decide(api({ validationBudgetDecide: [new IpcError("IPC_STALE_CONTEXT")] }), e => { pending = reduceRun(pending, e); }, warned, "cancel");
  assert.equal(pending.view.decisionFailed, true);
  assert.equal(pending.view.gate.state, "confirmation_required");
});

// T-UR-104: the message follows the decision Rust holds, not the reads around it.
test("an accepted decision is never shown as failed and a lost reply is settled by the next poll", async () => {
  const proceeded = { ...warned, state: "proceeded", confirmation_ref: null };
  const warnedView = () => reduceRun(active(), { type: "gate", gate: warned });
  // Accepted, but the gate cannot be read again: still being decided, not failed.
  let state = warnedView();
  await decide(api({ validationBudgetDecide: ["proceeding"], validationBudget: [new IpcError("IPC_BUSY")] }), e => { state = reduceRun(state, e); }, warned, "proceed");
  assert.deepEqual([state.view.deciding, state.view.decisionFailed], [true, false]);
  assert.equal(reduceRun(state, { type: "decide" }), state, "the handle is not sent twice");
  state = reduceRun(state, { type: "gate", gate: proceeded });
  assert.deepEqual([state.view.gate.state, state.view.deciding, state.view.decisionFailed], ["proceeded", false, false]);
  // Reply lost: unknown until the poll shows what Rust did.
  for (const settled of [proceeded, { ...warned, state: "declined", confirmation_ref: null }]) {
    const calls = [];
    state = warnedView();
    await decide(api({ validationBudgetDecide: [new IpcError("IPC_TECHNICAL_FAILURE")] }, calls), e => { state = reduceRun(state, e); }, warned, "proceed");
    assert.equal(calls.length, 1);
    assert.equal(state.view.decisionFailed, true);
    assert.equal(reduceRun(state, { type: "gate", gate: warned }).view.decisionFailed, true, "still to decide: the notice stays");
    assert.equal(reduceRun(state, { type: "gate", gate: settled }).view.decisionFailed, false);
    // The poll can also come first.
    assert.equal(reduceRun(reduceRun(warnedView(), { type: "gate", gate: settled }), { type: "decide_failed" }).view.decisionFailed, false);
  }
});

test("words follow the Rust outcome without merging partial, cancelled or technical", () => {
  assert.equal(outcomeText(valid).title, "Nessuna violazione nei controlli eseguiti");
  assert.equal(outcomeText({ ...valid, completeness: "partial" }).title, "Controlli incompleti");
  assert.equal(outcomeText({ ...valid, status: "completed_invalid" }).title, "Violazioni rilevate");
  assert.match(outcomeText({ ...valid, status: "completed_invalid", completeness: "partial" }).detail, /incompleti/);
  assert.match(outcomeText({ ...valid, status: "cancelled", completeness: "partial", report_available: false }).detail, /Nessun report/);
  assert.equal(outcomeText({ schemaVersion: 1, kind: "not_started", reason: "cancelled" }).title, "Analisi annullata");
  assert.equal(outcomeText({ schemaVersion: 1, kind: "technical_failure", error: {} }).title, "Errore tecnico");
  assert.match(budgetText(unconfigured), /non configurato/);
  assert.equal(budgetText({ ...unconfigured, state: "invalid" }), BUDGET_INVALID);
  assert.equal(budgetText({ schemaVersion: 1, state: "configured", input_bytes: "1048576", reference_bytes: null }),
    "Budget di risorse configurato: avviso oltre 1.048.576 byte di input.");
});

const { RunPanel, BudgetDialog, BudgetChoice } = await loadComponent("RunPanel");
const { AnalysisForm } = await loadComponent("AnalysisForm");
const selection = { ...INITIAL_SELECTION, plan: { status: "ready", draft: { schemaVersion: 1, plan_ref: "plan_2", configuration_ref: "c", mode: "local_only", assigned_input_count: "1" },
  inputs: { t: { chosen: { schemaVersion: 1, file_size: "9", sampled_bytes: "9", lf: "2", crlf: "0", lone_cr: "0", reached_eof: true }, activity: { status: "idle" } } }, parameters: {} } };
const panel = (state, sel = selection) => renderToStaticMarkup(createElement(RunPanel, { state, selection: sel, onEvent: () => {}, onStart: () => {}, onDecide: () => {} }));

test("the panel shows the budget status and enables Avvia analisi only when Rust allows it", () => {
  const ready = reduceRun(INITIAL_RUN, { type: "budget_loaded", budget: unconfigured });
  assert.match(panel(ready), /<button type="button" class="primary" aria-disabled="false">Avvia analisi<\/button>/);
  assert.match(panel(ready), /Budget di risorse non configurato/);
  assert.match(panel(INITIAL_RUN), /aria-disabled="false">Avvia analisi/, "Avvia reads the budget itself");
  const invalid = reduceRun(INITIAL_RUN, { type: "budget_loaded", budget: { ...unconfigured, state: "invalid" } });
  assert.match(panel(invalid), /role="alert">Il file di configurazione dei budget di risorse non è valido: correggilo o rimuovilo, poi avvia di nuovo/);
  assert.match(panel(invalid), /aria-disabled="false">Avvia analisi/, "recovery stays reachable (P505-02)");
  assert.match(panel(ready, INITIAL_SELECTION), /aria-disabled="true">Avvia analisi/, "no file, no start");
  const running = reduceRun(reduceRun(ready, { type: "start", reports }), { type: "started", token: 1, run });
  const html = panel(reduceRun(running, { type: "progress", progress: progress("3", "1234567") }));
  assert.match(html, /aria-disabled="true">Avvia analisi/);
  assert.match(html, /<progress aria-label="Avanzamento dell&#x27;analisi"><\/progress>/, "indeterminate, no invented percentage");
  assert.doesNotMatch(html, /%|ETA|stimat/);
  assert.match(html, /<dt>Record del tracciato<\/dt><dd>1\.234\.567<\/dd>/);
  assert.match(html, /<dt>Formati del report<\/dt><dd>XLSX, JSONL<\/dd>/);
  assert.match(html, /<p>Validazione dei record<\/p>/);
});

test("the D09 dialog shows only Rust measures, with Annulla first and Procedi comunque", () => {
  const html = renderToStaticMarkup(createElement(BudgetDialog, { gate: warned, deciding: false, onDecide: () => {} }));
  assert.match(html, /<dialog class="budget-dialog" aria-labelledby="budget-title" aria-describedby="budget-text">/);
  assert.match(html, /I file superano la soglia di avviso configurata\. L’analisi non ridurrà l’input per rientrare nella soglia\./);
  assert.match(html, /<dt>Input<\/dt><dd>140\.000 byte \(soglia 65\.536 byte\), superata<\/dd>/);
  assert.doesNotMatch(html, /Reference/, "no row for an unconfigured threshold");
  assert.match(html, /<button type="button" autofocus="" aria-disabled="false">Annulla<\/button><button type="button" class="primary" aria-disabled="false">Procedi comunque<\/button>/);
  const missing = renderToStaticMarkup(createElement(BudgetDialog, { gate: { ...warned, audit: { ...audit, missing_reference_files: "2", reference_budget: "10" } }, deciding: true, onDecide: () => {} }));
  assert.match(missing, /<dt>Reference mancanti<\/dt><dd>2 file \(non sono dataset vuoti\)<\/dd>/);
  assert.match(missing, /aria-disabled="true">Annulla/);
  // Panel opens the dialog only for a pending decision.
  const state = reduceRun(active(), { type: "gate", gate: warned });
  assert.match(panel(state), /<dialog class="budget-dialog"/);
  assert.doesNotMatch(panel(reduceRun(state, { type: "gate", gate: { ...warned, state: "declined", confirmation_ref: null } })), /<dialog/);
});

test("the dialog buttons dispatch Annulla and Procedi comunque, never while deciding", () => {
  const chosen = [];
  const buttons = node => {
    if (Array.isArray(node)) return node.flatMap(buttons);
    if (!node || typeof node !== "object") return [];
    return [...(node.type === "button" ? [node.props] : []), ...buttons(node.props?.children)];
  };
  const [annulla, procedi] = buttons(BudgetChoice({ gate: warned, deciding: false, onDecide: d => chosen.push(d) }));
  assert.equal(annulla.autoFocus, true, "the safe choice has the initial focus");
  annulla.onClick(); procedi.onClick();
  assert.deepEqual(chosen, ["cancel", "proceed"]);
  buttons(BudgetChoice({ gate: warned, deciding: true, onDecide: d => chosen.push(d) })).forEach(button => button.onClick());
  assert.deepEqual(chosen, ["cancel", "proceed"], "no decision while one is in flight");
});

test("the form is frozen while a run is active, as Slint busy", () => {
  const state = reduce(selection, { type: "set_report", format: "csv", requested: true });
  const html = renderToStaticMarkup(createElement(AnalysisForm, { state, onEvent: () => {}, busy: true }));
  assert.match(html, /<fieldset class="report-formats" aria-describedby="report-formats-note" disabled="">/);
  assert.match(html, /<button type="button" aria-disabled="true">Scegli un altro file<\/button>/);
  assert.match(html, /<select id="selection-flow" disabled="">/);
});

test("no budget threshold or check lives in the frontend", () => {
  for (const file of ["src/run.ts", "src/RunPanel.tsx"]) {
    const text = readFileSync(new URL(`../${file}`, import.meta.url), "utf8");
    assert.doesNotMatch(text, /input_bytes\s*[<>]=?|file_size\s*[<>]|>\s*BigInt\(.*budget/, file);
  }
});

test("T-MIG-P7-05: after a newer start the shown report is marked as an earlier analysis's", () => {
  const cancelled = { ...valid, status: "cancelled", completeness: "partial", report_available: false };
  const steps = [];
  let state = INITIAL_RUN;
  const step = (event, label) => { state = reduceRun(state, event); steps.push([label, previousReportShown(state.report, state.lastRun)]); };
  step({ type: "start", reports }, "first start");
  step({ type: "started", token: 1, run }, "first running");
  step({ type: "terminal", run, outcome: valid, acknowledged: true }, "first published");
  step({ type: "start", reports }, "second start");
  step({ type: "started", token: 2, run: other }, "second running");
  // A late terminal of the first run cannot make its report current again.
  step({ type: "terminal", run, outcome: valid, acknowledged: true }, "late first terminal");
  step({ type: "terminal", run: other, outcome: cancelled, acknowledged: true }, "second cancelled");
  step({ type: "start", reports }, "third start");
  const third = { ...run, run_id: "3" };
  step({ type: "started", token: 3, run: third }, "third running");
  step({ type: "terminal", run: third, outcome: valid, acknowledged: true }, "third published");
  assert.deepEqual(steps, [
    ["first start", false], ["first running", false], ["first published", false],
    ["second start", false], ["second running", true], ["late first terminal", true], ["second cancelled", true],
    ["third start", true], ["third running", true], ["third published", false],
  ]);
  assert.equal(state.report, third);
  assert.match(PREVIOUS_REPORT_NOTE, /analisi precedente, non l'ultima avviata/);
});

test("T-UR-102: the shown report is the last published and is compared with the last run of either section", () => {
  const at = id => ({ ...run, run_id: id });
  assert.equal(laterRun(null, null), null);
  // Decimal u64 identities: compared as numbers, never as text.
  assert.deepEqual(laterRun(at("9"), at("10")), at("10"));
  assert.deepEqual(laterRun(at("18446744073709551615"), at("18446744073709551614")), at("18446744073709551615"));
  const shown = (analysis, history) => {
    const published = laterRun(analysis.report, history.report);
    return [published?.run_id ?? null, previousReportShown(published, laterRun(analysis.last, history.last))];
  };
  const none = { report: null, last: null };
  assert.deepEqual(shown(none, none), [null, false]);
  // Storico publishes, then Analisi is cancelled: Storico's report is earlier.
  assert.deepEqual(shown({ report: null, last: at("2") }, { report: at("1"), last: at("1") }), ["1", true]);
  // Analisi publishes, then Storico fails.
  assert.deepEqual(shown({ report: at("1"), last: at("1") }, { report: null, last: at("2") }), ["1", true]);
  // Analisi publishes and is cancelled, then Storico publishes: current.
  assert.deepEqual(shown({ report: at("1"), last: at("2") }, { report: at("3"), last: at("3") }), ["3", false]);
  assert.deepEqual(shown({ report: at("4"), last: at("4") }, { report: at("3"), last: at("3") }), ["4", false]);
  assert.match(PREVIOUS_REPORT_NOTE, /nella sezione da cui l'hai avviata/);
  // The run screen never calls "earlier" a report published after its run.
  const cancelled = { ...valid, status: "cancelled", completeness: "partial", report_available: false };
  const events = [{ type: "start", reports }, { type: "started", token: 1, run: at("5") }, { type: "terminal", run: at("5"), outcome: cancelled, acknowledged: true }];
  const state = events.reduce(reduceRun, INITIAL_RUN);
  const view = published => renderToStaticMarkup(createElement(RunPanel, { state, published, selection, onEvent() {}, onStart() {}, onDecide() {}, onCancel() {} }));
  assert.match(view(at("4")), /Il report dell&#x27;analisi precedente resta in Risultati/);
  assert.doesNotMatch(view(at("6")), /analisi precedente/);
});

test("T-UR-099: after a reload Analisi attaches to the run Rust still holds, in any state", async () => {
  const recovered = async (state, historical = null) => {
    const events = [];
    await recoverRun({ ...api({ validationState: [state] }), historicalRun: async () => ({ run: historical, commit: null }) }, event => events.push(event));
    return events;
  };
  assert.deepEqual(await recovered({ schemaVersion: 1, state: "idle", run: null, outcome: null }), []);
  // A historical run belongs to Storico, which recovers it by itself.
  assert.deepEqual(await recovered(snapshot("running"), run), []);
  for (const state of [snapshot("preparing"), snapshot("running"), { ...snapshot("cancelling"), cancel_requested: true }, snapshot("terminal", valid)]) {
    const [event, ...more] = await recovered(state, other);
    assert.deepEqual(more, []);
    const view = reduceRun(INITIAL_RUN, event);
    assert.ok(busy(view));
    assert.deepEqual([view.view.run, view.lastRun], [run, run]);
    // What the page knew is gone and is not invented.
    const html = panel(view);
    assert.doesNotMatch(html, /Formati del report|Tracciati nell/);
    // A start of this page is never replaced by the late answer.
    const started = reduceRun(INITIAL_RUN, { type: "start", reports });
    assert.equal(reduceRun(started, event), started);
  }
});

const hooks = new URL("./hooks.mjs", import.meta.url).href;
const settle = async (render, done, args = [true]) => {
  for (let turn = 0; turn < 400; turn += 1) {
    const value = render(...args);
    if (done(value[0])) return value;
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.fail("the hook never settled");
};

test("T-UR-099: the reloaded page waits for the decision, cancels, and acknowledges the terminal", async () => {
  const { live } = await import(hooks);
  const { useRun } = await (await import("./tsx.mjs")).loadWithHooks("RunPanel", hooks);
  let state = "preparing", gate = warned, lost = 2, acknowledged = 0;
  const seen = [];
  mockIPC((_, bytes) => {
    const { request_id, operation } = JSON.parse(new TextDecoder().decode(bytes));
    seen.push(operation);
    // Reads lost right after the reload are asked again.
    if (operation === "validation_state" && lost-- > 0) throw new Error("lost");
    const payload = {
      resource_budget_state: unconfigured, history_run_state: { schemaVersion: 1, run: null, archive_ref: null, phase: null, rejection: null, outcome: null, decision: null, approval: null, terminal: null },
      validation_state: { ...snapshot(state, state === "terminal" ? { ...valid, status: "cancelled", completeness: "partial", report_available: false } : null), cancel_requested: state !== "preparing" },
      validation_progress: progress("1"), validation_budget: gate,
      validation_cancel: { schemaVersion: 1, run, disposition: "requested" },
      validation_acknowledge: { schemaVersion: 1, run, acknowledged: true },
    }[operation];
    if (operation === "validation_acknowledge") acknowledged += 1;
    return new TextEncoder().encode(JSON.stringify({ schemaVersion: 1, request_id, kind: "result", payload })).buffer;
  });
  const render = live(useRun);
  let [now] = await settle(render, value => value.view.status === "active" && value.view.gate !== null);
  assert.equal(now.view.gate.confirmation_ref, warned.confirmation_ref, "the pending D09 decision is offered again");
  gate = { ...warned, state: "proceeded", confirmation_ref: null };
  let interrupt;
  [now, , , , interrupt] = await settle(render, value => value.view.gate?.state === "proceeded");
  interrupt();
  await settle(render, value => value.view.cancel === "requested");
  state = "terminal";
  [now] = await settle(render, value => value.view.status === "terminal");
  render.end();
  assert.equal(now.view.outcome.status, "cancelled");
  assert.equal(now.view.acknowledged, true);
  assert.equal(acknowledged, 1);
  assert.ok(canStart(now), "the next analysis can start");
  assert.ok(!seen.includes("validation_start"));
});

test("T-UR-103: the outcome of the automatic commit stays with its run, whatever section is shown", async () => {
  const commit = { title: "Storico aggiornato: revisione 4", detail: "" };
  let state = reduceRun(INITIAL_RUN, { type: "start", reports });
  await startRun({ ...api({ resourceBudgetState: [unconfigured], planPrepare: [{ plan_ref: "plan_1", mode: "full" }] }), analysisHistoryStart: async () => ({ run }) },
    event => { state = reduceRun(state, event); }, state.view.token, "plan_1", null, "full");
  assert.equal(state.view.historical, true);
  state = reduceRun(state, { type: "terminal", run, outcome: valid, acknowledged: true });
  assert.equal(state.view.commit, null);
  const read = async historicalRun => { let next = state; await readCommit({ ...api({}), historicalRun }, event => { next = reduceRun(next, event); }, run); return next; };
  assert.deepEqual((await read(async () => ({ run, commit }))).view.commit, commit);
  // Another run's state, no state or a lost reply is never this run's outcome.
  for (const reply of [async () => ({ run: other, commit }), async () => ({ run: null, commit: null }), async () => { throw new Error("lost"); }]) {
    assert.deepEqual((await read(reply)).view.commit, COMMIT_UNREAD);
  }
  assert.equal(reduceRun(state, { type: "commit", run: other, commit }), state);
  // Kept by the state of the window: a panel mounted again shows it at once.
  assert.match(panel(await read(async () => ({ run, commit }))), /<h3>Storico aggiornato: revisione 4<\/h3>/);
});

// T-UR-131: Rust has one slot. While a historical run, or the decision it
// waits for, holds it, Analisi says so instead of offering a start.
test("a historical run holds Avvia analisi until it ends, with where to end it", async () => {
  const { slotHeldText } = await import("../src/historical.ts");
  const { AppShell } = await loadComponent("AppShell");
  const history = phase => ({ schemaVersion: 1, run: { ...run, run_id: "9" }, archive_ref: "a", phase });
  const show = held => ({
    panel: renderToStaticMarkup(createElement(RunPanel, { state: INITIAL_RUN, held: held?.detail ?? null, selection, onEvent: () => {}, onStart: () => {}, onDecide: () => {}, onCancel: () => {} })),
    shell: renderToStaticMarkup(createElement(AppShell, { view: "analisi", onView: () => {}, theme: "system", onTheme: () => {}, service: { kind: "starting" }, reportAvailable: false, held: held?.note ?? null })),
  });
  const start = html => html.match(/<button type="button" class="primary"[^>]*>/)[0];
  for (const [phase, words] of [["running", /in corso.*Storico/], ["awaiting_decision", /attende la tua decisione.*Storico/]]) {
    const { panel: html, shell } = show(slotHeldText(history(phase)));
    assert.match(start(html), /aria-disabled="true" aria-describedby="run-held"/, phase);
    assert.match(html.match(/<p id="run-held"[^>]*role="status">([^<]*)</)[1], words);
    assert.match(shell, /<p class="run-note">Run dello storico/);
  }
  // Finished, or none: the prepared plan starts as before.
  for (const free of [null, history("finished"), { ...history(null), run: null }]) {
    const { panel: html, shell } = show(slotHeldText(free));
    assert.match(start(html), /aria-disabled="false"/);
    assert.doesNotMatch(html, /run-held/);
    assert.match(shell, /Nessuna analisi in corso\./);
  }
});
test("a start Rust refuses as busy points to the open run, not to the selection", async () => {
  const start = async (code, mode = "local_only") => {
    let state = reduceRun(INITIAL_RUN, { type: "start", reports });
    await startRun(api({ resourceBudgetState: [unconfigured, unconfigured], planPrepare: [{ plan_ref: "plan_1", mode }],
      validationStart: [new IpcError(code)], validationState: [{ schemaVersion: 1, state: "idle", run: null, outcome: null }] }),
      e => { state = reduceRun(state, e); }, state.view.token, "plan_1", null, mode);
    return state;
  };
  for (const mode of ["local_only", "full"]) assert.deepEqual((await start("IPC_BUSY", mode)).view, { status: "failed", message: START_BUSY });
  assert.equal((await start("IPC_INVALID_STATE")).view.message, START_FAILED);
  assert.ok(canStart(await start("IPC_BUSY")), "the next attempt is free");
});
