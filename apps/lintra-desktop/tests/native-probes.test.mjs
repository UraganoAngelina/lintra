// T-UR-134: the native keyboard probes (native_capture.py, windows_capture.ps1)
// are not CI gates, so a control added to the bar moved them without notice.
// Their Tab counts are checked here against the real components.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { createElement, Fragment } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { loadComponent } from "./tsx.mjs";
import { INITIAL_SELECTION } from "../src/analysis.ts";
import { INITIAL_RUN } from "../src/run.ts";

const { AppShell } = await loadComponent("AppShell");
const { AnalysisForm } = await loadComponent("AnalysisForm");
const { RunPanel } = await loadComponent("RunPanel");
const { StructuralImport } = await loadComponent("StructuralImport");
const noop = () => {};

/** Tab stops of a page in document order, by visible name: disabled controls
 * are skipped and a radio group is one stop. */
function stops(html) {
  const text = part => part.replace(/<svg.*?<\/svg>/g, "").replace(/<[^>]*>/g, "").trim();
  const found = [];
  for (const match of html.matchAll(/<(a|button|select|input)\b([^>]*)>/g)) {
    const [tag, name, attributes] = match;
    if (/\sdisabled=""/.test(attributes)) continue;
    const after = html.slice(match.index + tag.length);
    if (/type="radio"/.test(attributes)) {
      if (/checked=""/.test(attributes)) found.push(attributes.match(/name="([^"]*)"/)[1]);
    } else if (name === "select") found.push(attributes.match(/id="([^"]*)"/)[1]);
    else found.push(text(after.slice(0, name === "input" ? after.indexOf("</label>") : after.indexOf(`</${name}>`))));
  }
  return found;
}
const provenance = { schemaVersion: 1, bundle_source: "embedded", bundle_version: "v", bundle_manifest_status: "present" };
const entries = [{ schemaVersion: 1, schema_ref: "s", flow_id: "F", schema_version: "v1", trace_count: "1", default: false, provenance }];
const chosen = { chosen: { schemaVersion: 1, file_size: "9", sampled_bytes: "9", lf: "2", crlf: "0", lone_cr: "0", reached_eof: true }, activity: { status: "idle" } };
const configuration = { status: "ready", parameters: [], traces: [{ trace_ref: "t", trace_id: "T" }], selection: { flow_id: "F", schema_version: "v1",
  schema_hash: "a".repeat(64), trace_count: "1", provenance } };
const opened = { ...INITIAL_SELECTION, catalog: { status: "ready", entries, notice: null } };
const prepared = { ...opened, flow: "F", schemaRef: "s", configuration, traceRef: "t",
  plan: { status: "ready", draft: { plan_ref: "p", mode: "local_only", assigned_input_count: "1" }, inputs: { t: chosen }, parameters: {} } };
const parameter = id => ({ parameter_ref: id, parameter_id: id, value_kind: "text" });
const full = { ...prepared, mode: "full", traceRef: null,
  configuration: { ...configuration, traces: [{ trace_ref: "s", trace_id: "S" }, { trace_ref: "t", trace_id: "T" }], parameters: [parameter("unit"), parameter("year")] },
  plan: { ...prepared.plan, draft: { ...prepared.plan.draft, mode: "full", assigned_input_count: "2" }, inputs: { s: chosen, t: chosen },
    parameters: { unit: { text: "a", applied: "a", activity: { status: "idle" } }, year: { text: "1", applied: "1", activity: { status: "idle" } } } } };
const page = selection => stops(renderToStaticMarkup(createElement(AppShell, {
  view: "analisi", onView: noop, theme: "system", onTheme: noop, service: { kind: "ready", version: "1" }, reportAvailable: false,
  analysis: createElement(Fragment, null,
    createElement(AnalysisForm, { state: selection, onEvent: noop, onRefresh: noop, importAction: held => createElement(StructuralImport, { held, refresh: noop }) }),
    createElement(RunPanel, { state: INITIAL_RUN, selection, onEvent: noop, onStart: noop, onDecide: noop, onCancel: noop })) })));

const python = readFileSync(new URL("native_capture.py", import.meta.url), "utf8");
const powershell = readFileSync(new URL("windows_capture.ps1", import.meta.url), "utf8");
const table = (source, pattern) => Object.fromEntries([...source.match(pattern)[1].matchAll(/"?(\w+)"?\s*[:=]\s*(\d+)/g)].map(m => [m[1], Number(m[2])]));
const probes = {
  linux: { stops: table(python, /^STOPS = \{(.*)\}/m), back: table(python, /^BACK = \{(.*)\}/m), extra: Number(python.match(/^FULL_EXTRA = (\d+)/m)[1]) },
  windows: { stops: table(powershell, /^\$stops = @\{(.*)\}/m), back: table(powershell, /^\$back = @\{(.*)\}/m), extra: Number(powershell.match(/^\$fullExtra = (\d+)/m)[1]) },
};
const CONTROL = { collegamento: /^Vai al contenuto$/, risultati: /^Risultati/, storico: /^Storico/, informazioni: /^Informazioni/, tema: /^theme$/, flusso: /^selection-flow$/ };

test("the native keyboard probes reach the control they name", () => {
  const forward = page(opened);
  const back = selection => { const all = page(selection); return all.slice(0, all.indexOf("Avvia analisi")).reverse(); };
  for (const [system, { stops: from, back: to, extra }] of Object.entries(probes)) {
    assert.deepEqual(Object.keys(from), Object.keys(CONTROL), system);
    for (const [name, count] of Object.entries(from)) assert.match(forward[count - 1], CONTROL[name], `${system} ${name}`);
    assert.deepEqual(Object.keys(to), ["risultati", "informazioni"], system);
    for (const [name, count] of Object.entries(to)) {
      assert.match(back(prepared)[count - 1], CONTROL[name], `${system} back to ${name}`);
      assert.match(back(full)[count + extra - 1], CONTROL[name], `${system} back to ${name} in Full`);
    }
  }
});

// T-UR-163: the catalog lists the embedded flows and the external SYNTHETIC
// together, by name; the samples of the probes belong to the latter.
test("the native probes choose SYNTHETIC in the catalog of a release", () => {
  const { files } = JSON.parse(readFileSync(new URL("../../../bundles/embedded/MANIFEST.json", import.meta.url), "utf8"));
  const flows = new Set(Object.keys(files).filter(path => path.startsWith("schemas/")).map(path => path.split("/")[1]));
  assert.ok(!flows.has("SYNTHETIC"));
  const steps = [...flows, "SYNTHETIC"].sort().indexOf("SYNTHETIC") + 1;
  assert.equal(Number(python.match(/^FLOW_STEPS = (\d+)/m)[1]), steps);
  assert.equal(Number(powershell.match(/^\$flowSteps = (\d+)/m)[1]), steps);
});

test("the texts the native probes wait for are the ones the interface shows", () => {
  const sources = ["analysis.ts", "AnalysisForm.tsx", "AppShell.tsx", "shell.ts", "About.tsx"].map(file => readFileSync(new URL(`../src/${file}`, import.meta.url), "utf8")).join("\n");
  const linux = [...python.match(/^EXPECTED = \[([\s\S]*?)^\]/m)[1].matchAll(/"(?:name|text)": "([^"]+)"/g)].map(m => m[1]);
  const windows = [...powershell.match(/^\$expected = @\(([\s\S]*?)^\)/m)[1].matchAll(/@\('[^']*', '[^']*', '([^']*)', (?:'([^']*)'|\$null)\)/g)].flatMap(m => [m[1], m[2]]).filter(Boolean);
  assert.ok(linux.length >= 12 && windows.length >= 9);
  for (const text of [...linux, ...windows].filter(text => text !== "IBM Plex")) assert.ok(sources.includes(text), text);
});

// T-UR-137, alias F-UR-233: the page scripts of the installed app (M-FLUSSI-05,
// Windows 11 rounds 1 and 2) accept only the outcome of each valid file.
for (const round of ["r1", "r2"]) test(`the installed bench ${round} checks the outcome of every combination`, async () => {
  const source = readFileSync(new URL(`../../../docs/verification/m-flussi/evidence/mf05/win11-${round}/bench/flows.js`, import.meta.url), "utf8");
  assert.match(source, /for \(const trace of \["A", "B1", "B2", "C", "D"\]\) await valid\("CAD", trace\);\s+for \(const trace of \["1", "2", "3"\]\) await valid\("SIOC", trace\);/);
  const body = source.match(/ {2}const VERSION = [\s\S]*?\n {2}\}\n/)[0];
  const PARTIAL = "Controlli incompleti", CLEAN = "Nessuna violazione nei controlli eseguiti";
  const cards = (outcome, scope, records = "1", diagnostics = "0") => ({ Esito: [outcome, scope], "Record analizzati": [records, ""], "Diagnostiche nel report": [diagnostics, ""] });
  const run = async (id, trace, outcome, shown, previous = false) => {
    const document = {
      querySelector: () => (previous ? {} : null),
      querySelectorAll: () => Object.entries(shown).map(([title, [value, note]]) => ({
        querySelector: part => ({ textContent: { h2: title, ".kpi-value": value, ".kpi-note": note }[part] }) })),
    };
    const steps = [];
    const check = (condition, what) => { if (!condition) throw new Error(`check failed: ${what}`); };
    const until = async (what, label) => what() || check(false, `timeout: ${label}`);
    const text = node => (node && node.textContent) || "";
    const valid = new Function("localOnly", "view", "until", "document", "check", "step", "text", `${body}; return valid;`)(
      async () => outcome, async () => {}, until, document, check, what => steps.push(what), text);
    await valid(id, trace);
    return steps;
  };
  const cad = "CAD · 2024-06.runtime-candidate.1 · verifiche parziali";
  const sioc = "SIOC · 2026-04-20.cross-run-monthly.1 · verifiche ";
  assert.equal((await run("CAD", "A", PARTIAL, cards(`${CLEAN}, controlli incompleti`, cad))).length, 1);
  await run("SIOC", "1", CLEAN, cards(CLEAN, `${sioc}complete nell'ambito richiesto`));
  await run("SIOC", "2", PARTIAL, cards(`${CLEAN}, controlli incompleti`, `${sioc}parziali`));
  const good = cards(`${CLEAN}, controlli incompleti`, cad);
  for (const [id, trace, outcome, shown, previous] of [
    ["CAD", "A", "Violazioni rilevate", good], ["CAD", "A", "Analisi parziale", good], ["CAD", "A", CLEAN, good],
    ["SIOC", "1", PARTIAL, cards(CLEAN, `${sioc}complete nell'ambito richiesto`)],
    ["CAD", "A", PARTIAL, cards("Violazioni rilevate, controlli incompleti", cad)],
    ["CAD", "A", PARTIAL, cards(`${CLEAN}, controlli incompleti`, `${sioc}parziali`)],
    ["CAD", "A", PARTIAL, cards(`${CLEAN}, controlli incompleti`, cad, "0")],
    ["CAD", "A", PARTIAL, cards(`${CLEAN}, controlli incompleti`, cad, "1", "2")],
    ["CAD", "A", PARTIAL, cards("—", "—", "—", "—")], ["CAD", "A", PARTIAL, {}], ["CAD", "A", PARTIAL, good, true],
  ]) await assert.rejects(run(id, trace, outcome, shown, previous), /check failed/);
});
