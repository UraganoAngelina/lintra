// U-CAD-08 (Codex R2-01): the operator's CAD83 T1/T2/T3 session on the real
// app. The Tauri transport is replaced by the HTTP bridge of the Rust test
// (src-tauri/src/state/cad_e2e/gui.rs) to the real AppState::handle; then
// the whole app of src/main.tsx starts, and this script only clicks, types
// and reads the page. Native dialogs are answered in Rust, in the order of
// that test's `dialogs()`; the page never sees a path or a record value.
import { mockIPC } from "@tauri-apps/api/mocks";

type Scenario = { key_id: string; evidence_sha256: string; initial_required: string };

const replies = new Map<string, number>();
const sent: string[] = [];
mockIPC(async (command, args) => {
  if (command !== "lintra_ipc" || !(args instanceof Uint8Array)) throw new Error(`unexpected command ${command}`);
  const operation: string = JSON.parse(new TextDecoder().decode(args)).operation;
  sent.push(operation);
  const response = await fetch("/ipc", { method: "POST", body: args as Uint8Array<ArrayBuffer> });
  if (!response.ok) throw new Error(`bridge ${response.status}`);
  const raw = await response.arrayBuffer();
  replies.set(operation, count(operation) + 1);
  return raw;
});
const count = (operation: string) => replies.get(operation) ?? 0;
const post = (path: string, body: unknown = null) => fetch(path, { method: "POST", body: JSON.stringify(body) });
const log = (line: string) => void post("/log", line);

const sleep = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));
/** Waits for the page to show something; the label names it on timeout. */
async function until<T>(what: () => T | null | undefined | false, label: string, ms = 60_000): Promise<T> {
  const end = Date.now() + ms;
  for (;;) {
    const found = what();
    if (found) return found;
    if (Date.now() > end) throw new Error(`timeout: ${label}`);
    await sleep(25);
  }
}
const text = (node: Element | null = document.body) => node?.textContent ?? "";
const named = (button: HTMLButtonElement) => button.getAttribute("aria-label") ?? text(button).trim();
const matches = (name: string, wanted: string | RegExp) => typeof wanted === "string" ? name === wanted : wanted.test(name);
const findButton = (wanted: string | RegExp, scope: ParentNode = document) =>
  [...scope.querySelectorAll("button")].find(button => matches(named(button), wanted)) ?? null;
/** Clicks a button once the page enables it. */
async function press(wanted: string | RegExp, scope: ParentNode = document) {
  const button = await until(() => {
    const found = findButton(wanted, scope);
    return found && !found.disabled && found.getAttribute("aria-disabled") !== "true" ? found : null;
  }, `button ${wanted}`);
  button.click();
}
/** Types into a field once it is editable, as React's onChange reads it. */
async function type(id: string, value: string) {
  const input = await until(() => {
    const found = document.getElementById(id) as HTMLInputElement | null;
    return found && !found.readOnly ? found : null;
  }, `field ${id}`);
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(input, value);
  input.dispatchEvent(new Event("input", { bubbles: true }));
}
async function choose(id: string, value: string) {
  const select = await until(() => {
    const found = document.getElementById(id) as HTMLSelectElement | null;
    return found && !found.disabled && [...found.options].some(option => option.value === value) ? found : null;
  }, `option ${value} of ${id}`);
  Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value")!.set!.call(select, value);
  select.dispatchEvent(new Event("change", { bubbles: true }));
}
/** A section card of Storico by its heading. */
const card = (heading: string) => [...document.querySelectorAll("h2")].find(h => text(h) === heading)?.closest("section") ?? null;
const runText = () => text(card("Esito della run"));
async function view(label: string) {
  const link = await until(() => [...document.querySelectorAll("nav button, nav a")].find(item => text(item).startsWith(label)) as HTMLElement | undefined, `section ${label}`);
  link.click();
}

/** The section has read the archive state, the schemas and the run. */
const loaded = () => until(() => {
  const select = document.getElementById("history-schema") as HTMLSelectElement | null;
  return select && select.options.length > 1;
}, "Storico loaded");

async function openArchive(expectRefused = false) {
  await type("history-key-id", scenario.key_id);
  await press(/^Scegli (il file della|un’altra) chiave$/);
  await until(() => text().includes(`Chiave «${scenario.key_id}» caricata`) || text().includes("Archivio verificato"), "key loaded");
  const before = count("history_archive_choose");
  await press(/^Scegli (l’archivio|un altro archivio)$/);
  await until(() => count("history_archive_choose") > before, "archive answer");
  if (expectRefused) await until(() => text().includes("La chiave non corrisponde all’archivio."), "key_mismatch shown");
  else await until(() => text().includes(`Archivio verificato con la chiave «${scenario.key_id}»`), "archive verified");
}

async function chooseSchema() {
  const select = await until(() => document.getElementById("history-schema") as HTMLSelectElement | null, "schema field");
  const option = await until(() => [...select.options].find(o => o.textContent?.startsWith("CAD")), "CAD schema listed");
  await choose("history-schema", option.value);
  await until(() => document.getElementById("history-parameter-sending_ulss"), "namespace parameters");
}

type Outcome = { awaiting: boolean; text: string };
/** Fills the namespace, picks the five files natively, checks the namespace
 * and starts the run; returns once it waits for a decision or has ended
 * and the controller has acknowledged its job. */
async function submit(submission: string, unit: string, quarter: number, base: string): Promise<Outcome> {
  await type("history-parameter-sending_ulss", unit);
  await type("history-parameter-year", "2026");
  await type("history-parameter-quarter", String(quarter));
  await type("history-submission", submission);
  for (const trace of ["A", "B1", "B2", "C", "D"]) {
    const before = count("history_input_choose");
    await press(new RegExp(`per il tracciato ${trace}$`));
    await until(() => count("history_input_choose") > before, `input ${trace}`);
  }
  await until(() => [...card("Tracciati")!.querySelectorAll(".selection-status")].every(p => text(p).startsWith("File scelto")), "five files shown");
  await press("Verifica namespace");
  const preflight = await until(() => document.querySelector('[aria-label="Verifica del namespace"]'), "namespace checked");
  check(text(preflight).includes(`Generazione di base${base}`), `base generation ${base}: ${text(preflight)}`);
  const strict = await until(() => document.querySelector<HTMLInputElement>('input[name="history-policy"][value="strict"]:enabled'), "policy enabled");
  strict.click();
  await until(() => strict.checked && text(document.getElementById("history-start-note")) === "Pronta per l’avvio.", "policy chosen");
  const acknowledged = count("validation_acknowledge");
  const started = count("history_run_start");
  await press("Avvia run storica");
  await until(() => count("history_run_start") > started, "run started");
  return until(() => {
    if (findButton("Approva…") && findButton("Approva…")!.getAttribute("aria-disabled") === "false") return { awaiting: true, text: runText() };
    if (count("validation_acknowledge") > acknowledged && !text(document.getElementById("history-start-note")).includes("in corso"))
      return { awaiting: false, text: runText() };
    return null;
  }, `outcome of ${submission}`);
}

async function approve(revision: string) {
  await press("Approva…");
  await until(() => runText().includes(`Candidato approvato: l’archivio è alla revisione ${revision}.`), `revision ${revision} committed`);
  check(runText().includes("File salvati:"), "approval files listed");
  await until(() => !text(document.getElementById("history-start-note")).includes("in corso"), "run closed");
}

/** Attests the one event the last run listed, through the form and the
 * native evidence and confirmation dialogs. */
async function attest(quarter: string) {
  const origins = await until(() => card("Eventi senza origine"), "origins listed");
  await until(() => text(origins).includes("Da attestare"), "event to attest");
  check(origins.querySelectorAll("tbody tr").length === 1, "one event without origin");
  await press("Attesta", origins);
  await type("history-attest-year", "2026");
  await type("history-attest-quarter", quarter);
  await type("history-attest-reference", "cad83-public-origin-document");
  await type("history-attest-responsible", "public-synthetic-curator");
  await type("history-attest-evidence_sha256", scenario.evidence_sha256);
  await press("Scegli il documento e attesta");
  await until(() => text().includes("Origine attestata: vale per la prossima run dello stesso ambito."), "origin attested");
}

/** The report the run published, as Risultati shows it. */
async function resultsShow(code: string) {
  await view("Risultati");
  await until(() => text(document.querySelector("main")).includes(code), `${code} in Risultati`);
  await view("Storico");
  await until(() => card("Esito della run"), "back to Storico");
}

async function revisions(unit: string): Promise<string[]> {
  await type("history-parameter-sending_ulss", unit);
  const before = count("history_read_snapshots");
  await press(/^(Leggi|Aggiorna) lo storico$/);
  await until(() => count("history_read_snapshots") > before, `history of ${unit}`);
  const table = await until(() => [...document.querySelectorAll("table")].find(t => text(t.caption).startsWith("Revisioni")), `revisions of ${unit}`);
  return [...table.querySelectorAll("tbody tr")].map(row => [...row.querySelectorAll("td")].slice(0, 2).map(cell => text(cell)).join(" "));
}

async function findRecord(unit: string, expected: string) {
  await revisions(unit);
  await choose("history-record-trace", "A");
  const before = count("history_read_record");
  await press("Cerca record…");
  await until(() => count("history_read_record") > before, `record lookup in ${unit}`);
  await until(() => text(card("Consultazione dello storico")).includes(expected), `record of ${unit}: ${expected}`);
}

function check(condition: boolean, what: string) {
  if (!condition) throw new Error(`check failed: ${what}`);
}

async function beforeRestart() {
  await loaded();
  await openArchive();
  await chooseSchema();
  // 501, T1: complete and valid, approved as revision 1.
  let run = await submit("T1", "501", 1, "Primo snapshot del namespace");
  check(run.awaiting && run.text.includes("Candidato ammissibile") && run.text.includes("Nessuna violazione"), `T1: ${run.text}`);
  await approve("1");
  // 502, only a reevaluation: Unknown, not approvable, the event listed.
  run = await submit("T1-502-reeval", "502", 1, "Primo snapshot del namespace");
  check(!run.awaiting && run.text.includes("Non approvabile") && run.text.includes("Parziale"), `502 unknown: ${run.text}`);
  // C1: the attested origin closes the universe; the same file violates.
  await attest("1");
  run = await submit("T1-502-reeval", "502", 1, "Primo snapshot del namespace");
  check(!run.awaiting && run.text.includes("Violazioni trovate") && run.text.includes("Non approvabile"), `502 violation: ${run.text}`);
  await resultsShow(scenario.initial_required);
  run = await submit("T1-502", "502", 1, "Primo snapshot del namespace");
  check(run.awaiting, `502 T1: ${run.text}`);
  await approve("1");
  // 501, T2: every trace present and empty annuls the initial (L1).
  run = await submit("T2", "501", 2, "1");
  check(run.awaiting, `T2: ${run.text}`);
  await approve("2");
  // 501, T3 with only a reevaluation: Unknown, then a violation once attested.
  run = await submit("T3-reeval", "501", 3, "2");
  check(!run.awaiting && run.text.includes("Parziale"), `T3 unknown: ${run.text}`);
  await attest("1");
  run = await submit("T3-reeval", "501", 3, "2");
  check(!run.awaiting && run.text.includes("Violazioni trovate"), `T3 violation: ${run.text}`);
  await resultsShow(scenario.initial_required);
  // An admissible candidate abandoned writes nothing.
  run = await submit("T3", "501", 3, "2");
  check(run.awaiting, `T3 abandoned: ${run.text}`);
  await press("Abbandona candidato");
  await until(() => runText().includes("Candidato abbandonato: l’archivio non è stato modificato."), "abandoned");
  const history = await revisions("501");
  check(JSON.stringify(history) === JSON.stringify(["1 T1", "2 T2"]), `501 before restart: ${history}`);
  await post("/restart");
  location.replace("/?restarted");
}

async function afterRestart() {
  // A wrong key is refused by the archive; then the right key opens it.
  await loaded();
  await openArchive(true);
  await openArchive();
  await chooseSchema();
  let history = await revisions("501");
  check(JSON.stringify(history) === JSON.stringify(["1 T1", "2 T2"]), `501 after restart: ${history}`);
  history = await revisions("502");
  check(JSON.stringify(history) === JSON.stringify(["1 T1-502"]), `502 after restart: ${history}`);
  // 501, T3 with a new initial after the annulment: approved.
  let run = await submit("T3", "501", 3, "2");
  check(run.awaiting && run.text.includes("Candidato ammissibile"), `T3: ${run.text}`);
  await approve("3");
  // T1 again: already approved, nothing to decide.
  run = await submit("T1", "501", 1, "3");
  check(!run.awaiting && run.text.includes("L’ID di presentazione appartiene già a uno snapshot approvato"), `T1 replay: ${run.text}`);
  history = await revisions("501");
  check(JSON.stringify(history) === JSON.stringify(["1 T1", "2 T2", "3 T3"]), `501 final: ${history}`);
  // Revision 2's diff, exported natively.
  await press("Diff della revisione 2");
  await until(() => document.querySelector('[aria-label="Conteggi del diff della revisione 2"]'), "diff counts");
  await press("Esporta righe…");
  await until(() => text().includes("Righe del diff e riepilogo salvati."), "diff exported");
  // The demographic record of the event: T3 in 501, T1-502 in 502.
  await findRecord("501", "Record presente nell’ultima revisione, la 3 (invio «T3»");
  await findRecord("502", "Record presente nell’ultima revisione, la 1 (invio «T1-502»");
}

const scenario: Scenario = await (await fetch("/scenario.json")).json();
await import("../../src/main");
try {
  await view("Storico");
  if (new URLSearchParams(location.search).has("restarted")) {
    await afterRestart();
    await post("/done", { ok: true, sent: sent.length });
  } else {
    await beforeRestart();
  }
} catch (error) {
  log(String(error));
  await post("/done", { ok: false, error: String(error), run: runText(), storico: text(document.querySelector('[aria-label="Validazione storica"]')).slice(0, 2000), last: sent.slice(-30) });
}
