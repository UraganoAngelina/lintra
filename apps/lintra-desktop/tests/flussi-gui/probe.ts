// M-FLUSSI-02: the operator's Analisi on the real app, for the Rust test
// src-tauri/src/state/cad_e2e/flussi_gui.rs (bridge to AppState::handle).
// Every trace of CAD and SIOC in LocalOnly, then the key in Storico and the
// flow's archive, Full of SIOC and CAD with the automatic commit, a missing
// trace named before the start (R1.6), Full of HOSPICE and COT with their
// company and quarter, and ZZTEST added to and removed from
// the account's external folder with «Aggiorna elenco» (R1.2, D-11).
// Native dialogs are answered in Rust, in the order of that test's `dialogs()`.
import { mockIPC } from "@tauri-apps/api/mocks";
import { START_FAILED_FULL } from "../../src/run";

type Shown = { outcome: string; scope: string; records: string; diagnostics: string };
type Scenario = { key_id: string; cad: string[]; sioc: string[] };

const replies = new Map<string, number>();
const sent: string[] = [];
/** Run of the last start and of the last answers Risultati shows (T-UR-137). */
const runs = new Map<string, string>();
mockIPC(async (command, args) => {
  if (command !== "lintra_ipc" || !(args instanceof Uint8Array)) throw new Error(`unexpected command ${command}`);
  const request = JSON.parse(new TextDecoder().decode(args));
  const operation: string = request.operation;
  sent.push(operation);
  const response = await fetch("/ipc", { method: "POST", body: args as Uint8Array<ArrayBuffer> });
  if (!response.ok) throw new Error(`bridge ${response.status}`);
  const raw = await response.arrayBuffer();
  replies.set(operation, count(operation) + 1);
  const reply = JSON.parse(new TextDecoder().decode(raw));
  const run = operation === "validation_start" ? reply.payload : reply.payload?.run;
  if (reply.kind === "result" && run?.run_id) runs.set(operation, run.run_id);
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
async function view(label: string) {
  const link = await until(() => [...document.querySelectorAll("nav button, nav a")].find(item => text(item).startsWith(label)) as HTMLElement | undefined, `section ${label}`);
  link.click();
}
function check(condition: boolean, what: string) {
  if (!condition) throw new Error(`check failed: ${what}`);
}
const shot = (name: string) => post("/shot", name);
const flowOptions = () => [...((document.getElementById("selection-flow") as HTMLSelectElement | null)?.options ?? [])].map(o => o.value).filter(v => v !== "");
const runPanel = () => text(document.querySelector("section.run"));
const optionByText = (id: string, wanted: string) => until(() => {
  const select = document.getElementById(id) as HTMLSelectElement | null;
  return select && !select.disabled ? [...select.options].find(o => text(o).trim() === wanted || text(o).startsWith(wanted)) ?? null : null;
}, `option ${wanted} of ${id}`);
const mode = (value: "local_only" | "full") => until(() => document.querySelector<HTMLInputElement>(`input[name="analysis-mode"][value="${value}"]:enabled`), `mode ${value}`)
  .then(radio => { if (!radio.checked) radio.click(); });

/** Selects the flow (Rust proposes its default version). */
async function flow(id: string) {
  await view("Analisi");
  await choose("selection-flow", id);
  await until(() => text().includes(`${id} ·`), `${id} schema acquired`);
}

/** One LocalOnly run of `trace`; returns the outcome title Rust's report gave. */
async function localOnly(id: string, trace: string): Promise<string> {
  await flow(id);
  await mode("local_only");
  const option = await optionByText("selection-trace", trace);
  await choose("selection-trace", option.value);
  const before = count("plan_input_choose");
  await press(/^Scegli (il file|un altro file)$/);
  await until(() => count("plan_input_choose") > before && text().includes("Selezione accettata dal servizio."), `file of ${id} ${trace}`);
  const acknowledged = count("validation_acknowledge");
  await press("Avvia analisi");
  await until(() => count("validation_acknowledge") > acknowledged, `${id} ${trace} ended`);
  const title = await until(() => text(document.querySelector("section.run .run-state h3")).trim(), `${id} ${trace} outcome`);
  check(!/errore tecnico|non è riuscita/i.test(title), `${id} ${trace}: ${title}`);
  return title;
}

/** Risultati of the run that just ended: what the four cards say once Rust
 * has answered for that very run. A card still loading, failed or of an
 * earlier run never satisfies it (T-UR-137, R1.4). */
async function results(id: string, trace: string): Promise<Shown> {
  await view("Risultati");
  const card = (title: string) => [...document.querySelectorAll(".summary .kpi")].find(item => text(item.querySelector("h2")) === title);
  const field = (title: string, part: string) => text(card(title)?.querySelector(part) ?? null).trim();
  const run = runs.get("validation_start");
  return until(() => {
    if (!run || runs.get("report_about") !== run || runs.get("results_overview") !== run) return null;
    const shown = { outcome: field("Esito", ".kpi-value"), scope: field("Esito", ".kpi-note"),
      records: field("Record analizzati", ".kpi-value"), diagnostics: field("Diagnostiche nel report", ".kpi-value") };
    return Object.values(shown).every(value => value !== "" && value !== "—") && field("Record analizzati", ".kpi-note") === "Controlli locali sul tracciato"
      ? shown : null;
  }, `Risultati of ${id} ${trace}`);
}

/** The default archive folder: the November 2026 versions, the defaults, have
 * their own where an older layout exists. */
const folder = (id: string) => `storico-${id.toLowerCase()}${id === "HOSPICE" || id === "COT" ? "" : "-2026-11"}`;

/** Storico: the key once, then the flow's archive created if missing. */
async function archive(id: string, firstKey: boolean) {
  await view("Storico");
  if (firstKey) {
    await type("history-key-id", scenario.key_id);
    await press(/^Scegli (il file della|un’altra) chiave$/);
    await until(() => text().includes(`Chiave «${scenario.key_id}» caricata`), "key loaded");
  }
  const option = await optionByText("history-schema", `${id} ·`);
  await choose("history-schema", option.value);
  await until(() => text().includes("non ha ancora un archivio storico"), `${id} archive missing`);
  await press("Crea l’archivio del flusso");
  await until(() => text().includes(`Archivio storico attivo: ${folder(id)} (predefinito del flusso)`), `${id} archive active`);
}

/** Types a Full parameter by its ID and commits it with Invio. */
async function parameter(id: string, value: string) {
  const label = await until(() => [...document.querySelectorAll("label")].find(l => text(l).startsWith(`${id} (`)), `parameter ${id}`);
  const field = label.htmlFor;
  await type(field, value);
  document.getElementById(field)!.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
  await until(() => !text(document.getElementById(`${field}-status`)).includes("nessun valore applicato"), `parameter ${id} applied`);
}

/** Full from Analisi: files in schema order (the last one only after the
 * R1.6 check), parameters, start; returns the history line of the run. */
async function full(id: string, traces: string[], parameters: [string, string][]): Promise<string> {
  await flow(id);
  await mode("full");
  await until(() => text().includes(`Archivio storico attivo: ${folder(id)}`), `${id} archive in Analisi`);
  for (const [name, value] of parameters) await parameter(name, value);
  for (const [index, trace] of traces.entries()) {
    if (index === traces.length - 1) {
      // R1.6: the missing trace is named and the start is held.
      await until(() => runPanel().includes(`Mancano i file dei tracciati ${trace}:`), `${id} missing ${trace} named`);
      check(findButton("Avvia analisi")!.getAttribute("aria-disabled") === "true", `${id} start held without ${trace}`);
    }
    const before = count("plan_input_choose");
    await press(new RegExp(`per il tracciato ${trace}$`));
    await until(() => count("plan_input_choose") > before, `input ${id} ${trace}`);
  }
  const acknowledged = count("validation_acknowledge");
  await press("Avvia analisi");
  await until(() => count("validation_acknowledge") > acknowledged && count("history_run_state") > 0, `${id} Full ended`);
  return until(() => text(document.querySelectorAll("section.run .run-state h3")[1] ?? null).trim(), `${id} history outcome`);
}

/** Full of HOSPICE, with «trimestre» among its parameters. Rust refuses to start
 * without it; 5 holds the start. */
async function hospice(): Promise<string> {
  await flow("HOSPICE");
  await mode("full");
  await until(() => text().includes(`Archivio storico attivo: ${folder("HOSPICE")}`), "HOSPICE archive in Analisi");
  for (const trace of ["1", "2"]) {
    const before = count("plan_input_choose");
    await press(new RegExp(`per il tracciato ${trace}$`));
    await until(() => count("plan_input_choose") > before, `input HOSPICE ${trace}`);
  }
  await parameter("azienda", "050503");
  await parameter("anno", "2027");
  const label = [...document.querySelectorAll("label")].find(l => text(l).startsWith("trimestre ("))!;
  await press("Avvia analisi");
  await until(() => runPanel().includes(START_FAILED_FULL), "HOSPICE refused without the quarter");
  await type(label.htmlFor, "5");
  document.getElementById(label.htmlFor)!.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
  await until(() => document.getElementById(`${label.htmlFor}-status`)?.getAttribute("role") === "alert", "quarter 5 refused");
  check(findButton("Avvia analisi")!.getAttribute("aria-disabled") === "true", "HOSPICE start held with quarter 5");
  await shot("hospice-trimestre");
  await parameter("trimestre", "1");
  await until(() => !text(document.getElementById(`${label.htmlFor}-status`)).includes("5"), "quarter 1 applied");
  const acknowledged = count("validation_acknowledge");
  await press("Avvia analisi");
  await until(() => count("validation_acknowledge") > acknowledged, "HOSPICE Full ended");
  return until(() => text(document.querySelectorAll("section.run .run-state h3")[1] ?? null).trim(), "HOSPICE history outcome");
}

const scenario: Scenario = await (await fetch("/scenario.json")).json();
await import("../../src/main");
try {
  await view("Analisi");
  // R1.1: the flows come from Rust (the test build adds SYNTHETIC).
  await until(() => flowOptions().length > 0, "catalog");
  check(flowOptions().includes("CAD") && flowOptions().includes("SIOC"), `flows ${flowOptions()}`);
  await shot("analisi-flussi");
  // R1.4: every trace of both flows in LocalOnly, the outcome on screen.
  const outcomes: Record<string, string> = {};
  const shown: Record<string, Shown> = {};
  for (const trace of scenario.cad) {
    outcomes[`CAD ${trace}`] = await localOnly("CAD", trace);
    shown[`CAD ${trace}`] = await results("CAD", trace);
  }
  await shot("risultati-cad");
  for (const trace of scenario.sioc) {
    outcomes[`SIOC ${trace}`] = await localOnly("SIOC", trace);
    shown[`SIOC ${trace}`] = await results("SIOC", trace);
  }
  await shot("risultati-sioc");
  log(JSON.stringify(outcomes));
  // D-09, D-07 (author 16/12): Full with the flow's archive, committed by itself.
  await archive("SIOC", true);
  const sioc = await full("SIOC", scenario.sioc, [["organisation_namespace", "1"], ["reporting_year", "2026"], ["reporting_month", "1"]]);
  check(sioc === "Storico aggiornato: revisione 1", `SIOC Full: ${sioc}`);
  await shot("full-sioc");
  await archive("HOSPICE", false);
  const stay = await hospice();
  check(stay === "Storico aggiornato: revisione 1", `HOSPICE Full: ${stay}`);
  await shot("full-hospice");
  await archive("COT", false);
  const cot = await full("COT", ["A", "B", "C"], [["azienda", "503"], ["anno", "2027"], ["trimestre", "1"]]);
  check(cot === "Storico aggiornato: revisione 1", `COT Full: ${cot}`);
  await shot("full-cot");
  await archive("CAD", false);
  const cad = await full("CAD", scenario.cad, [["sending_ulss", "501"], ["year", "2026"], ["quarter", "1"]]);
  check(cad === "Storico aggiornato: revisione 1", `CAD Full: ${cad}`);
  check(![...document.querySelectorAll("label")].some(l => text(l).startsWith("trimestre (")), "trimestre is not a CAD field");
  await shot("full-cad");
  // R1.2, D-11: ZZTEST appears after «Aggiorna elenco», validates, disappears.
  await view("Analisi");
  check(!flowOptions().includes("ZZTEST"), "ZZTEST absent at first");
  await post("/zztest/add");
  await press("Aggiorna elenco");
  await until(() => flowOptions().includes("ZZTEST"), "ZZTEST listed");
  outcomes["ZZTEST A"] = await localOnly("ZZTEST", "A");
  await shot("zztest");
  // Codex R1-04: the rescan renamed every reference; Storico reads the list
  // again on entry, finds its CAD schema by key and resolves its archive.
  await view("Storico");
  await until(() => [...((document.getElementById("history-schema") as HTMLSelectElement | null)?.options ?? [])].some(o => text(o).startsWith("ZZTEST")), "Storico list read again");
  await until(() => text().includes("Archivio storico attivo: storico-cad-2026-11 (predefinito del flusso)"), "Storico CAD chosen again");
  const siocSchema = await optionByText("history-schema", "SIOC ·");
  await choose("history-schema", siocSchema.value);
  await until(() => text().includes("Archivio storico attivo: storico-sioc-2026-11 (predefinito del flusso)"), "Storico SIOC after the rescan");
  await view("Analisi");
  await post("/zztest/remove");
  await press("Aggiorna elenco");
  await until(() => !flowOptions().includes("ZZTEST"), "ZZTEST gone");
  // R4: no default for the missing type. The workbook alone cannot save.
  await press("Importa XLSX");
  await type("xlsx-flow", "ESEMPIO");
  await type("xlsx-date", "2026-03");
  check(findButton("Verifica schema")?.disabled === true, "missing type must be supplied");
  await choose("xlsx-type-4", "N");
  await shot("xlsx-preview");
  await press("Verifica schema");
  await until(() => text().includes("2026-03.struttura.1"), "compiled preview");
  await press("Salva schema");
  await until(() => flowOptions().includes("ESEMPIO"), "import refreshed the catalog");
  outcomes["ESEMPIO valid"] = await localOnly("ESEMPIO", "1");
  check(text().includes("Non sono state rilevate violazioni") || outcomes["ESEMPIO valid"] === "Nessuna violazione nei controlli eseguiti", "valid structural TXT");
  outcomes["ESEMPIO invalid"] = await localOnly("ESEMPIO", "1");
  check(outcomes["ESEMPIO invalid"] === "Violazioni rilevate", "non-leap February 29 rejected");
  await shot("xlsx-invalid");
  await post("/done", { ok: true, sent: sent.length, outcomes, shown });
} catch (error) {
  log(String(error));
  await post("/done", { ok: false, error: String(error), run: runPanel().slice(0, 1500), last: sent.slice(-30) });
}
