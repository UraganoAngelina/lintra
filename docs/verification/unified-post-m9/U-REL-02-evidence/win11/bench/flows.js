// U-REL-02: the operator's session on the installed Lintra 0.2.0, in the
// real WebView2 of the real app. stage.ps1 evaluates this file in the page
// through the WebView2 DevTools port (test instrumentation of the same
// binary, opened only for the bench process) and answers the native dialogs
// with Win32 messages, in the order this script opens them. The script only
// clicks, types and reads the page, like tests/cad-gui/probe.ts, whose
// helpers it adapts: here the IPC is Tauri's own, so it waits on what the
// page shows instead of counting requests. Progress and the outcome are in
// window.__rel, which stage.ps1 polls.
(() => {
  const config = window.__relConfig; // { stage, keyId, archive }
  const rel = window.__rel = { stage: config.stage, steps: [], done: false, ok: false, error: null };
  const step = what => rel.steps.push({ at: new Date().toISOString(), what });

  const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
  async function until(what, label, ms = 120000) {
    const end = Date.now() + ms;
    for (;;) {
      const found = what();
      if (found) return found;
      if (Date.now() > end) throw new Error(`timeout: ${label}`);
      await sleep(100);
    }
  }
  const text = (node = document.body) => (node && node.textContent) || "";
  const named = button => button.getAttribute("aria-label") || text(button).trim();
  const matches = (name, wanted) => typeof wanted === "string" ? name === wanted : wanted.test(name);
  const findButton = (wanted, scope = document) =>
    [...scope.querySelectorAll("button")].find(button => matches(named(button), wanted)) || null;
  async function press(wanted, scope = document) {
    const button = await until(() => {
      const found = findButton(wanted, scope);
      return found && !found.disabled && found.getAttribute("aria-disabled") !== "true" ? found : null;
    }, `button ${wanted}`);
    button.click();
  }
  const setValue = (input, value) => {
    const proto = input instanceof HTMLSelectElement ? HTMLSelectElement.prototype : HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(proto, "value").set.call(input, value);
  };
  async function type(id, value) {
    const input = await until(() => {
      const found = document.getElementById(id);
      return found && !found.readOnly ? found : null;
    }, `field ${id}`);
    setValue(input, value);
    input.dispatchEvent(new Event("input", { bubbles: true }));
    return input;
  }
  async function choose(id, pick, label) {
    const select = await until(() => {
      const found = document.getElementById(id);
      return found && !found.disabled && [...found.options].some(pick) ? found : null;
    }, label);
    setValue(select, [...select.options].find(pick).value);
    select.dispatchEvent(new Event("change", { bubbles: true }));
  }
  const card = heading => {
    const h = [...document.querySelectorAll("h2")].find(node => text(node) === heading);
    return h ? h.closest("section") : null;
  };
  const runText = () => text(card("Esito della run"));
  const startNote = () => text(document.getElementById("history-start-note"));
  async function view(label) {
    const link = await until(() => [...document.querySelectorAll("nav button, nav a")].find(item => text(item).startsWith(label)), `section ${label}`);
    link.click();
  }
  function check(condition, what) {
    if (!condition) throw new Error(`check failed: ${what}`);
  }

  /** Informazioni: the app version and the ten functions the backend declares. */
  async function about() {
    await view("Informazioni");
    const main = await until(() => text(document.querySelector("main")).includes("0.2.0") && document.querySelector("main"), "version 0.2.0");
    for (const fn of ["(LocalOnly)", "(Full)", "Backup verificato", "Ripristino di un backup"])
      check(text(main).includes(fn), `function ${fn} declared`);
    step("informazioni: 0.2.0 and the functions declared");
  }

  /** Full: S and T of the external synthetic bundle, unit a, year 2026. */
  async function full() {
    await view("Analisi");
    await choose("selection-flow", o => o.textContent.startsWith("SYNTHETIC"), "flow SYNTHETIC");
    await choose("selection-version", o => o.value !== "", "version of SYNTHETIC");
    const mode = await until(() => document.querySelector('input[name="analysis-mode"][value="full"]:enabled'), "mode full");
    mode.click();
    for (const trace of ["S", "T"]) {
      await press(`Scegli il file per il tracciato ${trace}`);
      await until(() => findButton(`Scegli un altro file per il tracciato ${trace}`), `file of ${trace} assigned`);
    }
    for (const [name, value] of [["unit", "a"], ["year", "2026"]]) {
      const label = await until(() => [...document.querySelectorAll(".full-parameters label")].find(l => text(l).startsWith(`${name} (`)), `parameter ${name}`);
      const input = await type(label.htmlFor, value);
      input.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
      await until(() => text(document.getElementById(`${label.htmlFor}-status`)) === "Valore applicato dal servizio.", `parameter ${name} applied`);
    }
    await press("Avvia analisi");
    const outcome = await until(() => document.querySelector(".run-state h3"), "Full outcome");
    check(text(outcome) === "Nessuna violazione nei controlli eseguiti", `Full outcome: ${text(outcome)}`);
    step(`full: ${text(outcome)}`);
  }

  async function loadKey() {
    await view("Storico");
    await until(() => {
      const select = document.getElementById("history-schema");
      return select && select.options.length > 1;
    }, "Storico loaded");
    await type("history-key-id", config.keyId);
    await press(/^Scegli (il file della|un’altra) chiave$/);
    await until(() => text().includes(`Chiave «${config.keyId}» caricata`) || text().includes("Archivio verificato"), "key loaded");
    step(`key «${config.keyId}» loaded`);
  }
  async function chooseArchive() {
    await press(/^Scegli (l’archivio|un altro archivio)$/);
    await until(() => text().includes(`Archivio verificato con la chiave «${config.keyId}»`), "archive verified");
    step("archive chosen and verified");
  }
  async function chooseSchema() {
    await choose("history-schema", o => (o.textContent || "").startsWith("CAD"), "CAD schema listed");
    await until(() => document.getElementById("history-parameter-sending_ulss"), "namespace parameters");
  }
  async function revisions(unit) {
    await type("history-parameter-sending_ulss", unit);
    await press(/^(Leggi|Aggiorna) lo storico$/);
    const table = await until(() => [...document.querySelectorAll("table")].find(t => text(t.caption).startsWith("Revisioni")), `revisions of ${unit}`);
    await sleep(500);
    return [...table.querySelectorAll("tbody tr")].map(row => [...row.querySelectorAll("td")].slice(0, 2).map(cell => text(cell)).join(" "));
  }

  /** CAD83 T1 of unit 501 (the five files of the e2e test), strict policy. */
  async function runT1() {
    await type("history-parameter-sending_ulss", "501");
    await type("history-parameter-year", "2026");
    await type("history-parameter-quarter", "1");
    await type("history-submission", "T1");
    for (const trace of ["A", "B1", "B2", "C", "D"]) {
      await press(new RegExp(`per il tracciato ${trace}$`));
      await until(() => findButton(new RegExp(`^Scegli un altro file per il tracciato ${trace}$`)) || false, `input ${trace}`);
    }
    await press("Verifica namespace");
    const preflight = await until(() => document.querySelector('[aria-label="Verifica del namespace"]'), "namespace checked");
    check(text(preflight).includes("Primo snapshot del namespace"), `first snapshot: ${text(preflight)}`);
    const strict = await until(() => document.querySelector('input[name="history-policy"][value="strict"]:enabled'), "policy enabled");
    strict.click();
    await until(() => strict.checked && startNote() === "Pronta per l’avvio.", "policy chosen");
    await press("Avvia run storica");
    await until(() => {
      const approve = findButton("Approva…");
      return approve && approve.getAttribute("aria-disabled") === "false";
    }, "candidate awaiting approval");
    check(runText().includes("Candidato ammissibile") && runText().includes("Nessuna violazione"), `T1: ${runText()}`);
    await press("Approva…");
    await until(() => runText().includes("Candidato approvato: l’archivio è alla revisione 1."), "revision 1 committed");
    check(runText().includes("File salvati:"), "approval files listed");
    await until(() => !startNote().includes("in corso"), "run closed");
    step("CAD T1 501 approved as revision 1, report saved");
  }

  async function findRecord() {
    await choose("history-record-trace", o => o.value === "A", "trace A for the record");
    await press("Cerca record…");
    await until(() => text(card("Consultazione dello storico")).includes("Record presente nell’ultima revisione, la 1 (invio «T1»"), "record found");
    step("record 501/event found through the record key dialog");
  }

  async function backupAndRestore() {
    await press("Crea un backup");
    await until(() => text().includes("Backup verificato: «"), "backup verified");
    step(`backup: ${text().match(/Backup verificato: «[^»]+»/)[0]}`);
    await press("Ripristina un backup");
    await until(() => text().includes("È l’archivio in uso."), "restore verified");
    const message = text().match(/Backup ripristinato in «[^»]+» e verificato: [^.]*\. È l’archivio in uso\./);
    step(`restore: ${message ? message[0] : "message shown"}`);
    const history = await revisions("501");
    check(JSON.stringify(history) === JSON.stringify(["1 T1"]), `restored 501: ${history}`);
    step("restored archive: 501 at revision 1 (T1)");
  }

  async function first() {
    await about();
    await full();
    await loadKey();
    await type("history-archive-name", config.archive);
    await press("Crea l’archivio");
    await until(() => text().includes(`Archivio verificato con la chiave «${config.keyId}»`), "archive created");
    step(`archive «${config.archive}» created`);
    await chooseSchema();
    await runT1();
    const history = await revisions("501");
    check(JSON.stringify(history) === JSON.stringify(["1 T1"]), `501: ${history}`);
    await findRecord();
    await backupAndRestore();
  }

  /** After an update or a reinstall: the archive made before opens with the
   * same key and still holds revision 1; the restored one too. */
  async function reopen() {
    await about();
    await loadKey();
    await chooseArchive();
    await chooseSchema();
    let history = await revisions("501");
    check(JSON.stringify(history) === JSON.stringify(["1 T1"]), `501 reopened: ${history}`);
    step("original archive reopened: 501 at revision 1 (T1)");
    await findRecord();
    await chooseArchive();
    history = await revisions("501");
    check(JSON.stringify(history) === JSON.stringify(["1 T1"]), `restored 501 reopened: ${history}`);
    step("restored archive reopened: 501 at revision 1 (T1)");
  }

  (async () => {
    try {
      await (config.stage === "first" ? first() : reopen());
      rel.ok = true;
    } catch (error) {
      rel.error = String(error);
      rel.run = runText().slice(0, 1500);
      rel.storico = text(document.querySelector("main")).slice(0, 3000);
    } finally {
      rel.done = true;
    }
  })();
  return "started";
})();
