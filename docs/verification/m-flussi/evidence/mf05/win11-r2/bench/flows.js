// M-FLUSSI-05 review R1-01: the operator's session on the installed
// candidate, in the real WebView2 of the real app, clean install without any
// external bundle. stage.ps1 evaluates this file in the page through the
// WebView2 DevTools port (opened only for the bench process, loopback) and
// answers the native dialogs with Win32 messages in the order this script
// opens them. The steps are those of the M-FLUSSI-02/04 GUI proof
// (apps/lintra-desktop/tests/flussi-gui/probe.ts) plus report export and the
// historical functions (read, record, backup, restore). Tauri's IPC cannot be
// counted from the page (its internals are frozen), so the script waits on
// what the page shows; run outcomes are taken from a MutationObserver that
// records every title of the run panel, so an outcome is accepted only after
// the active state of that run was shown. Progress is in window.__mf05.
(() => {
  const config = window.__mf05Config; // { stage, keyId }
  const rel = window.__mf05 = { stage: config.stage, steps: [], done: false, ok: false, error: null };
  const step = what => rel.steps.push({ at: new Date().toISOString(), what });

  const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
  async function until(what, label, ms = 180000) {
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
  async function view(label) {
    const link = await until(() => [...document.querySelectorAll("nav button, nav a")].find(item => text(item).startsWith(label)), `section ${label}`);
    link.click();
  }
  function check(condition, what) {
    if (!condition) throw new Error(`check failed: ${what}`);
  }
  const flowOptions = () => [...((document.getElementById("selection-flow") || { options: [] }).options)].map(o => o.value).filter(v => v !== "");
  const runPanel = () => text(document.querySelector("section.run"));

  // Every distinct state of the run panel, in order: ["ACTIVE"] while Rust
  // prepares or runs the analysis (RunPanel shows no title then, only a
  // status line and a progress bar), else its titles.
  const titles = [];
  const record = () => {
    const run = document.querySelector("section.run");
    const active = run && (run.querySelector("progress") || text(run).includes("Il servizio prepara l'analisi…"));
    const now = active ? ["ACTIVE"] : [...document.querySelectorAll("section.run .run-state h3")].map(h => text(h).trim());
    const last = titles[titles.length - 1];
    if (!last || last.join("|") !== now.join("|")) titles.push(now);
  };
  new MutationObserver(record).observe(document.body, { subtree: true, childList: true, characterData: true });
  const TERMINAL = ["Violazioni rilevate", "Controlli incompleti", "Nessuna violazione nei controlli eseguiti", "Errore tecnico", "Analisi annullata", "Analisi parziale"];
  /** Presses «Avvia analisi», then the outcome of this run: the first
   * terminal title after an active one. `history`: wait also for the second
   * title (the history line of a Full). */
  async function start(label, history = false) {
    const mark = titles.length;
    await press("Avvia analisi");
    return until(() => {
      const seen = titles.slice(mark);
      const active = seen.findIndex(t => t[0] === "ACTIVE");
      if (active < 0) return null;
      const end = seen.slice(active).find(t => TERMINAL.includes(t[0]) && (!history || (t[1] || "") !== ""));
      return end ? (history ? end.join(" / ") : end[0]) : null;
    }, `${label} outcome`);
  }
  /** One file through the native open dialog: the dialog shows, then the
   * trace holds a file again. */
  async function chooseFile(button, label) {
    await press(button);
    await until(() => text().includes("Finestra di scelta del file aperta…"), `${label} dialog open`);
    await until(() => !text().includes("Finestra di scelta del file aperta…"), `${label} dialog closed`);
    check(!/Nessun file è assegnato|Scelta annullata/.test(runPanel() + text(document.querySelector("main"))), `${label} assigned`);
  }

  async function about() {
    await view("Informazioni");
    await until(() => text(document.querySelector("main")).includes("0.2."), "version shown");
    step(`informazioni: ${(text(document.querySelector("main")).match(/0\.2\.\d+(-rc\.\d+)?/) || ["?"])[0]}`);
  }
  async function flow(id) {
    await view("Analisi");
    await choose("selection-flow", o => o.value === id, `flow ${id}`);
    await until(() => text().includes(`${id} ·`), `${id} schema acquired`);
  }
  const mode = value => until(() => document.querySelector(`input[name="analysis-mode"][value="${value}"]:enabled`), `mode ${value}`)
    .then(radio => { if (!radio.checked) radio.click(); });
  async function localOnly(id, trace) {
    await flow(id);
    await mode("local_only");
    await choose("selection-trace", o => text(o).trim() === trace || text(o).startsWith(trace), `trace ${trace} of ${id}`);
    await chooseFile(/^Scegli (il file|un altro file)$/, `${id} ${trace}`);
    await until(() => text().includes("Selezione accettata dal servizio."), `${id} ${trace} accepted`);
    const outcome = await start(`${id} ${trace}`);
    check(!/Errore tecnico|annullata/.test(outcome), `${id} ${trace}: ${outcome}`);
    step(`LocalOnly ${id} ${trace}: ${outcome}`);
    return outcome;
  }
  const VERSION = { CAD: "2024-06.runtime-candidate.1", SIOC: "2026-04-20.cross-run-monthly.1" };
  /** R1.4: LocalOnly of the valid file of a trace, with its own outcome in
   * the run panel and then in Risultati, which starts empty at every visit.
   * Only SIOC 1 has no check between records or traces to skip (D-07). */
  async function valid(id, trace) {
    const whole = id === "SIOC" && trace === "1";
    const outcome = await localOnly(id, trace);
    check(outcome === (whole ? "Nessuna violazione nei controlli eseguiti" : "Controlli incompleti"), `${id} ${trace}: ${outcome}`);
    await view("Risultati");
    const field = (title, part) => {
      const card = [...document.querySelectorAll(".summary .kpi")].find(item => text(item.querySelector("h2")) === title);
      return card ? text(card.querySelector(part)).trim() : "";
    };
    const shown = await until(() => {
      const values = [field("Esito", ".kpi-value"), field("Esito", ".kpi-note"), field("Record analizzati", ".kpi-value"), field("Diagnostiche nel report", ".kpi-value")];
      return values.every(value => value !== "" && value !== "—") ? values.join(" | ") : null;
    }, `Risultati of ${id} ${trace}`);
    const expected = `Nessuna violazione nei controlli eseguiti${whole ? "" : ", controlli incompleti"} | ${id} · ${VERSION[id]} · verifiche ${whole ? "complete nell'ambito richiesto" : "parziali"} | 1 | 0`;
    check(shown === expected && !document.querySelector(".report-previous"), `Risultati of ${id} ${trace}: ${shown}`);
    step(`Risultati ${id} ${trace}: ${shown}`);
  }
  async function archive(id, firstKey) {
    await view("Storico");
    if (firstKey) {
      await type("history-key-id", config.keyId);
      await press(/^Scegli (il file della|un’altra) chiave$/);
      await until(() => text().includes(`Chiave «${config.keyId}» caricata`), "key loaded");
      step(`key «${config.keyId}» loaded`);
    }
    await choose("history-schema", o => text(o).startsWith(`${id} ·`), `${id} schema in Storico`);
    await until(() => text().includes("non ha ancora un archivio storico"), `${id} archive missing`);
    await press("Crea l’archivio del flusso");
    await until(() => text().includes(`Archivio storico attivo: storico-${id.toLowerCase()} (predefinito del flusso)`), `${id} archive active`);
    step(`archive storico-${id.toLowerCase()} created`);
  }
  async function parameter(id, value) {
    const label = await until(() => [...document.querySelectorAll("label")].find(l => text(l).startsWith(`${id} (`)), `parameter ${id}`);
    const field = label.htmlFor;
    await type(field, value);
    document.getElementById(field).dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
    await until(() => !text(document.getElementById(`${field}-status`)).includes("nessun valore applicato"), `parameter ${id} applied`);
  }
  async function full(id, traces, parameters) {
    await flow(id);
    await mode("full");
    await until(() => text().includes(`Archivio storico attivo: storico-${id.toLowerCase()}`), `${id} archive in Analisi`);
    for (const [name, value] of parameters) await parameter(name, value);
    for (const [index, trace] of traces.entries()) {
      if (index === traces.length - 1) {
        await until(() => runPanel().includes(`Mancano i file dei tracciati ${trace}:`), `${id} missing ${trace} named`);
        check(findButton("Avvia analisi").getAttribute("aria-disabled") === "true", `${id} start held without ${trace}`);
      }
      await chooseFile(new RegExp(`^Scegli il file per il tracciato ${trace}$`), `${id} Full ${trace}`);
      await until(() => findButton(new RegExp(`^Scegli un altro file per il tracciato ${trace}$`)), `${id} Full ${trace} assigned`);
    }
    const outcome = await start(`${id} Full`, true);
    check(outcome.endsWith("Storico aggiornato: revisione 1"), `${id} Full: ${outcome}`);
    step(`Full ${id}: ${outcome}`);
  }
  async function importXlsx() {
    await view("Analisi");
    await press("Importa XLSX");
    await type("xlsx-flow", "ESEMPIO");
    await type("xlsx-date", "2026-03");
    await choose("xlsx-type-4", o => o.value === "N", "type of row 4");
    await press("Verifica schema");
    await until(() => text().includes("2026-03.struttura.1"), "compiled preview");
    await press("Salva schema");
    await until(() => flowOptions().includes("ESEMPIO"), "import refreshed the catalog");
    step("XLSX imported as ESEMPIO 2026-03.struttura.1, listed");
  }
  async function exportReport(format) {
    await view("Risultati");
    const radio = await until(() => document.querySelector(`input[name="export-format"][value="${format}"]`), `format ${format}`);
    radio.click();
    await press("Salva report…");
    const done = `Report e riepilogo salvati in formato ${format.toUpperCase()}.`;
    await until(() => text().includes(done) || /Salvataggio non riuscito|Salvataggio annullato/.test(text()), `export ${format}`);
    check(text().includes(done), `export ${format}: ${text(document.querySelector(".export-status"))}`);
    step(`report saved as ${format}`);
  }
  const VALUES = { sending_ulss: "501", year: "2026", quarter: "1", organisation_namespace: "1", reporting_year: "2026", reporting_month: "1" };
  const FIRST_PARAMETER = { CAD: "sending_ulss", SIOC: "organisation_namespace" };
  /** Chooses `id` in Storico. Entering the section rereads the schema list;
   * a choice made from the list shown before that reread (the catalog
   * changed with the XLSX import) gets IPC_STALE_CONTEXT, whose message asks
   * to refresh the section and retry: the bench does that, as the operator
   * would, and records it. */
  async function historySchema(id) {
    for (let attempt = 1; attempt <= 3; attempt += 1) {
      await view("Storico");
      await sleep(1500);
      await choose("history-schema", o => text(o).startsWith(`${id} ·`), `${id} schema in Storico`);
      const got = await until(() => text().includes("non è più quello del servizio") ? "stale"
        : document.getElementById(`history-parameter-${FIRST_PARAMETER[id]}`) ? "ok" : null, `${id} namespace parameters`);
      if (got === "ok") { if (attempt > 1) step(`${id} chosen again in Storico after a stale reference (attempt ${attempt})`); return; }
      await view("Analisi");
    }
    throw new Error(`${id}: stale reference after 3 attempts`);
  }
  /** Storico of `id`: the namespace parameters, then the revisions table. */
  async function revisions(id) {
    await historySchema(id);
    await until(() => text().includes(`Archivio storico attivo: storico-${id.toLowerCase()}`) || text().includes("ripristino"), `${id} archive active`);
    const fields = await until(() => { const f = [...document.querySelectorAll('[id^="history-parameter-"]')]; return f.length ? f : null; }, `${id} namespace parameters`);
    for (const field of fields) {
      const name = field.id.slice("history-parameter-".length);
      check(name in VALUES, `unexpected parameter ${name}`);
      await type(field.id, VALUES[name]);
    }
    return readTable(id);
  }
  /** «Leggi/Aggiorna lo storico» on the archive in use, then its revisions. */
  async function readTable(id) {
    await press(/^(Leggi|Aggiorna) lo storico$/);
    // The read is local and short: let it start, then wait until the button
    // is offered again, so the table below is the one of this read.
    await sleep(1500);
    await until(() => { const b = findButton(/^(Leggi|Aggiorna) lo storico$/); return b && b.getAttribute("aria-disabled") !== "true"; }, `read of ${id} finished`);
    check(!text().includes("non è più quello del servizio"), `${id}: stale reference on the read`);
    const table = await until(() => [...document.querySelectorAll("table")].find(t => text(t.caption).startsWith("Revisioni")), `revisions of ${id}`);
    return [...table.querySelectorAll("tbody tr")].map(row => [...row.querySelectorAll("td")].slice(0, 2).map(cell => text(cell)).join(" "));
  }
  async function history(id) {
    const rows = await revisions(id);
    check(rows.length === 1 && rows[0].startsWith(`1 analisi-${id.toLowerCase()}-`), `${id} revisions: ${rows}`);
    step(`${id} history: ${rows[0]}`);
  }
  async function findRecord() {
    await choose("history-record-trace", o => o.value === "A", "trace A for the record");
    await press("Cerca record…");
    await until(() => text().includes("Record presente nell’ultima revisione, la 1 (invio «analisi-cad-"), "record found");
    step("CAD record 501/000000000001 found in revision 1");
  }
  async function backupAndRestore() {
    await press("Crea un backup");
    await until(() => text().includes("Backup verificato: «"), "backup verified");
    step(`backup: ${text().match(/Backup verificato: «[^»]+»/)[0]}`);
    await press("Ripristina un backup");
    await until(() => text().includes("È l’archivio in uso."), "restore verified");
    const message = text().match(/Backup ripristinato in «([^»]+)» e verificato: [^.]*\. È l’archivio in uso\./);
    check(message !== null, "restore message");
    step(`restore: ${message[0]}`);
    // Codex R2-01 (round 2): the archive named in «Schema e namespace» is the
    // restored one, before and after the read, never the flow's default.
    const named = `Archivio storico in uso: «${message[1]}» (da «Chiave e archivio»)`;
    const label = () => [...document.querySelectorAll('p.selection-status[role="status"]')].map(p => text(p))
      .find(t => t.startsWith("Archivio storico ") || t.startsWith("Nessun archivio storico")) ?? "";
    check(label().startsWith(named) && !text().includes("Archivio storico attivo: storico-cad"), `label after restore: ${label()}`);
    step(`label after restore: ${label()}`);
    // The restored archive is now the one in use: read it without choosing
    // the schema again (that would resolve the flow's own archive).
    const rows = await readTable("CAD");
    check(rows.length === 1 && rows[0].startsWith("1 analisi-cad-"), `restored CAD: ${rows}`);
    step(`restored CAD archive: ${rows[0]}`);
    check(label().startsWith(named) && !text().includes("Archivio storico attivo: storico-cad"), `label after the read: ${label()}`);
    step(`label after the read: ${label()}`);
  }

  async function first() {
    await about();
    await view("Analisi");
    await until(() => flowOptions().length > 0, "catalog");
    check(JSON.stringify(flowOptions()) === JSON.stringify(["CAD", "SIOC"]), `catalog ${flowOptions()}`);
    step("catalog without external bundle: CAD, SIOC");
    for (const trace of ["A", "B1", "B2", "C", "D"]) await valid("CAD", trace);
    for (const trace of ["1", "2", "3"]) await valid("SIOC", trace);
    await archive("SIOC", true);
    await full("SIOC", ["1", "2", "3"], [["organisation_namespace", "1"], ["reporting_year", "2026"], ["reporting_month", "1"]]);
    await archive("CAD", false);
    await full("CAD", ["A", "B1", "B2", "C", "D"], [["sending_ulss", "501"], ["year", "2026"], ["quarter", "1"]]);
    await importXlsx();
    check((await localOnly("ESEMPIO", "1")) === "Nessuna violazione nei controlli eseguiti", "ESEMPIO valid TXT");
    check((await localOnly("ESEMPIO", "1")) === "Violazioni rilevate", "ESEMPIO 29/02/2023 rejected");
    await exportReport("xlsx");
    await exportReport("csv");
    await history("SIOC");
    await history("CAD");
    await findRecord();
    await backupAndRestore();
  }
  /** After uninstall and reinstall: imported flow, key, archives and records
   * are still there for this account. */
  async function reopen() {
    await about();
    await view("Analisi");
    await until(() => flowOptions().length > 0, "catalog");
    check(JSON.stringify(flowOptions()) === JSON.stringify(["CAD", "ESEMPIO", "SIOC"]) || JSON.stringify(flowOptions()) === JSON.stringify(["CAD", "SIOC", "ESEMPIO"]), `catalog ${flowOptions()}`);
    step(`catalog after reinstall: ${flowOptions()}`);
    check((await localOnly("ESEMPIO", "1")) === "Nessuna violazione nei controlli eseguiti", "ESEMPIO valid TXT after reinstall");
    await view("Storico");
    await until(() => text().includes(`Chiave «${config.keyId}» caricata`) || text().includes("Archivio storico attivo"), "key remembered");
    step("key remembered across the reinstall");
    await history("SIOC");
    await history("CAD");
    await findRecord();
  }

  /** The other account: no imported flow in its catalog. */
  async function other() {
    await about();
    await view("Analisi");
    await until(() => flowOptions().length > 0, "catalog");
    check(JSON.stringify(flowOptions()) === JSON.stringify(["CAD", "SIOC"]), `catalog ${flowOptions()}`);
    step("other account catalog: CAD, SIOC (ESEMPIO only where it was imported)");
  }

  (async () => {
    try {
      await (config.stage === "first" ? first() : config.stage === "other" ? other() : reopen());
      rel.ok = true;
    } catch (error) {
      rel.error = String(error);
      rel.run = runPanel().slice(0, 1500);
      rel.main = text(document.querySelector("main")).slice(0, 3000);
    } finally {
      rel.titles = titles.slice(-40);
      rel.done = true;
    }
  })();
  return "started";
})();
