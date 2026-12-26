import { Fragment, useEffect, useLayoutEffect, useReducer, useRef, useState } from "react";
import {
  analysisHistoryStart, historyArchiveFlow, historyRunState, planPrepare, resourceBudgetState, validationAcknowledge, validationBudget, validationBudgetDecide, validationCancel,
  validationProgress, validationStart, validationState, type BudgetGate, type FlowArchiveState, type RunProgress, type RunRef,
} from "./ipc";
import { missingTraces, runTraces, startablePlan, type SelectionState } from "./analysis";
import { activeArchiveText, commitText, rejectionText } from "./historical";
import {
  INITIAL_RUN, POLL_MS, acknowledge, activeText, budgetText, bytes, canCancel, canStart, cancelRun, counterRows, decide, gateOpen, lastPhaseText, laterRun, loadBudget,
  outcomeText, phaseText, phaseTrace, pollRun, readCommit, recoverRun, reduceRun, startRun, BUDGET_UNREADABLE, CANCEL_FAILED, CANCEL_TOO_LATE, DECISION_FAILED, type RunApi, type RunContext, type RunEvent, type RunState,
} from "./run";

const api: RunApi = {
  resourceBudgetState, planPrepare, validationStart: (planRef, mode) => validationStart(planRef, mode),
  validationState: run => validationState(run), validationProgress, validationBudget, validationBudgetDecide, validationAcknowledge,
  validationCancel,
  historicalRun: async () => { const state = await historyRunState(); return { run: state.run, commit: commitText(state) }; },
  analysisHistoryStart: async planRef => {
    const started = await analysisHistoryStart(planRef);
    return started.run === null ? { run: null, ordinary: started.rejection === "not_historical", message: rejectionText(started.rejection) }
      : { run: started.run };
  },
};

/** Owns the run screen state for the window lifetime and drives the
 * throttled polling of the active run (one request in flight at a time). */
type StartRequest = { planRef: string; mode: "local_only" | "full" };
export function useRun(serviceReady: boolean): [RunState, (event: RunEvent) => void, (plan: StartRequest) => void, (decision: "proceed" | "cancel") => void, () => void] {
  const [state, dispatch] = useReducer(reduceRun, INITIAL_RUN);
  useEffect(() => {
    if (!serviceReady) return;
    let alive = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    // Asked until Rust answers: an unseen terminal would refuse every start.
    const recover = () => void recoverRun(api, event => { if (alive) dispatch(event); })
      .catch(() => { if (alive) timer = setTimeout(recover, POLL_MS); });
    // The budget comes first: its read opens the instance in Rust.
    void loadBudget(api, dispatch).then(() => { if (alive) recover(); });
    return () => { alive = false; if (timer !== undefined) clearTimeout(timer); };
  }, [serviceReady]);
  const startToken = state.view.status === "starting" ? state.view.token : null;
  const pending = useRef<StartRequest | null>(null);
  useEffect(() => {
    if (startToken === null || pending.current === null) return;
    void startRun(api, dispatch, startToken, pending.current.planRef, state.lastRun, pending.current.mode);
  }, [startToken]);
  const view = state.view;
  const run = view.status === "active" ? view.run : null;
  const open = view.status === "active" && gateOpen(view.gate);
  const openRef = useRef(open);
  openRef.current = open;
  useEffect(() => {
    if (run === null) return;
    let alive = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const tick = async () => {
      let again = true;
      // A failed read is retried at the next tick; the Rust state is kept.
      try { again = await pollRun(api, event => { if (alive) dispatch(event); }, run, openRef.current); } catch { again = true; }
      if (alive && again) timer = setTimeout(() => void tick(), POLL_MS);
    };
    void tick();
    return () => { alive = false; if (timer !== undefined) clearTimeout(timer); };
  }, [run?.instance_id, run?.run_id]);
  // A failed terminal ack is retried until Rust accepts it (P505-03).
  const unacknowledged = view.status === "terminal" && !view.acknowledged ? view.run : null;
  useEffect(() => {
    if (unacknowledged === null) return;
    let alive = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const retry = async () => {
      if (!alive || await acknowledge(api, event => { if (alive) dispatch(event); }, unacknowledged)) return;
      if (alive) timer = setTimeout(() => void retry(), POLL_MS);
    };
    timer = setTimeout(() => void retry(), POLL_MS);
    return () => { alive = false; if (timer !== undefined) clearTimeout(timer); };
  }, [unacknowledged?.instance_id, unacknowledged?.run_id]);
  const finished = view.status === "terminal" && view.historical && view.commit === null ? view.run : null;
  useEffect(() => { if (finished !== null) void readCommit(api, dispatch, finished); }, [finished?.instance_id, finished?.run_id]);
  const start = (plan: StartRequest) => { pending.current = plan; };
  const choose = (decision: "proceed" | "cancel") => {
    if (view.status === "active" && view.gate && !view.deciding) void decide(api, dispatch, view.gate, decision);
  };
  const interrupt = () => { if (view.status === "active" && canCancel(view)) void cancelRun(api, dispatch, view.run); };
  return [state, dispatch, start, choose, interrupt];
}

/** The flow's archive for a Full schema (D-09), resolved by Rust exactly as
 * in Storico; read again when the schema or mode changes and after each
 * run. `ordinary`: the schema has no historical profile. */
type FlowArchive = { status: "none" | "loading" | "ordinary" | "failed" } | { status: "ready"; state: FlowArchiveState };
function useFlowArchive(schemaRef: string | null, again: string | null): FlowArchive {
  const [archive, setArchive] = useState<FlowArchive>({ status: "none" });
  useEffect(() => {
    if (schemaRef === null) return setArchive({ status: "none" });
    let alive = true;
    setArchive({ status: "loading" });
    historyArchiveFlow("default", schemaRef).then(
      state => { if (alive) setArchive(state.state.rejection === "not_historical" ? { status: "ordinary" } : { status: "ready", state }); },
      () => { if (alive) setArchive({ status: "failed" }); });
    return () => { alive = false; };
  }, [schemaRef, again]);
  return archive;
}

/** "Avvia analisi", budget configuration status, progress and outcome.
 * `published`: the run whose report Risultati shows, from either section.
 * `held`: why Rust's one slot is taken by a historical run, if it is. */
export function RunPanel({ state, published = state.report, held = null, selection, onEvent, onStart, onDecide, onCancel }: {
  state: RunState; published?: RunRef | null; held?: string | null; selection: SelectionState; onEvent: (event: RunEvent) => void;
  onStart: (plan: StartRequest) => void; onDecide: (decision: "proceed" | "cancel") => void; onCancel: () => void;
}) {
  const view = state.view;
  const plan = startablePlan(selection);
  const busy = view.status === "starting" || view.status === "active";
  // In the single-column layout the outcome may be below the fold: bring it
  // into view once, when Rust reports the terminal (focus is not moved).
  const terminal = view.status === "terminal" ? `${view.run.instance_id}:${view.run.run_id}` : null;
  // M-FLUSSI-02 (author, 16/12): Full of CAD or SIOC is one workflow on the
  // flow's archive; it needs the archive and a file for every trace.
  const full = selection.mode === "full";
  const archive = useFlowArchive(full && !busy ? selection.schemaRef : null, terminal);
  const historical = full && archive.status === "ready";
  const missing = historical ? missingTraces(selection) : [];
  // Only a historical schema whose archive is not active (or still being
  // read) holds the start; for any other Full plan Rust decides at start.
  const archiveReady = !full || !(archive.status === "loading" || (archive.status === "ready" && archive.state.active === null));
  // The stored budget state is information only: "Avvia" reads the file
  // again, so a corrected or removed file is honoured (P505-02).
  const ready = plan !== null && canStart(state) && archiveReady && missing.length === 0 && held === null;
  const outcome = useRef<HTMLDivElement>(null);
  const startButton = useRef<HTMLButtonElement>(null);
  const cancelButton = useRef<HTMLButtonElement>(null);
  // "Interrompi analisi" leaves with the terminal: if it had the keyboard
  // focus, give it to "Avvia analisi" instead of losing it (as P503-02).
  const cancelFocused = useRef(false);
  cancelFocused.current = typeof document !== "undefined" && cancelButton.current !== null && document.activeElement === cancelButton.current;
  useEffect(() => {
    if (terminal === null) return;
    outcome.current?.scrollIntoView?.({ block: "nearest" });
    if (cancelFocused.current) startButton.current?.focus();
  }, [terminal]);
  return <section className="run" aria-labelledby="run-title">
    <h2 id="run-title">Esecuzione</h2>
    {state.budgetFailed ? <p className="selection-status" role="alert">{BUDGET_UNREADABLE}</p>
      : state.budget && <p className="selection-status" role={state.budget.state === "invalid" ? "alert" : "status"}>{budgetText(state.budget)}</p>}
    <button type="button" ref={startButton} className="primary" aria-disabled={!ready} aria-describedby={held !== null && !busy ? "run-held" : undefined}
      onClick={() => { if (ready && plan) { onStart({ planRef: plan.plan_ref, mode: plan.mode });
        onEvent({ type: "start", reports: selection.reports, context: { mode: plan.mode, traces: runTraces(selection) } }); } }}>
      Avvia analisi
    </button>
    {held !== null && !busy && <p id="run-held" className="selection-status" role="status">{held}</p>}
    {/* Offered only while Rust can still stop the work; kept in place (not
        removed) after the request so keyboard focus is not lost. */}
    {view.status === "active" && <button type="button" ref={cancelButton} className="secondary" aria-disabled={!canCancel(view)}
      onClick={() => { if (canCancel(view)) onCancel(); }}>
      {view.cancel === "none" || view.cancel === "failed" ? "Interrompi analisi" : "Interruzione richiesta"}
    </button>}
    {full && !busy && archive.status !== "none" && archive.status !== "ordinary" &&
      <p className="selection-status" role={archive.status === "ready" && archive.state.active !== null ? "status" : "alert"}>
        {archive.status === "ready" ? <>{activeArchiveText(archive.state)}{archive.state.active !== null && archive.state.state.rejection !== null
          && ` ${rejectionText(archive.state.state.rejection)}`}</> : archive.status === "failed"
          ? "L’archivio storico del flusso non si è potuto leggere." : activeArchiveText(null)}</p>}
    {historical && !busy && plan !== null && missing.length > 0 && <p className="selection-status" role="alert">
      {`Mancano i file dei tracciati ${missing.join(", ")}: l’analisi Full di questo flusso richiede un file per ogni tracciato.`}</p>}
    {!busy && plan === null && <p className="selection-status">{selection.mode === "full"
      ? "Completa la selezione, scegli i file dei tracciati e applica i parametri per avviare l'analisi."
      : "Completa la selezione e scegli il file per avviare l'analisi."}</p>}
    <div ref={outcome}><RunStatus state={state} published={published} />
      {view.status === "terminal" && view.commit && <div className="run-state" role="status"><h3>{view.commit.title}</h3><p>{view.commit.detail}</p></div>}</div>
    {view.status === "active" && view.gate?.state === "confirmation_required" &&
      <BudgetDialog gate={view.gate} deciding={view.deciding} onDecide={onDecide} />}
  </section>;
}

function RunStatus({ state, published }: { state: RunState; published: RunRef | null }) {
  const view = state.view;
  if (view.status === "idle") return null;
  if (view.status === "failed") return <p className="selection-status" role="alert">{view.message}</p>;
  if (view.status === "starting") return <p className="selection-status" role="status">Il servizio prepara l'analisi…</p>;
  const formats = view.reports && (Object.entries(view.reports).filter(([, on]) => on).map(([id]) => id.toUpperCase()).join(", ") || "nessuno");
  if (view.status === "terminal") {
    const { title, detail } = outcomeText(view.outcome, previousReport(published, view.run), view.historical);
    const last = lastPhaseText(view.outcome, view.progress, view.context);
    return <div className="run-state" role="status">
      <h3>{title}</h3>
      <p>{detail}</p>
      {last && <p>{last}</p>}
      <GateNote gate={view.gate} />
      <RunCounters progress={view.progress} context={view.context} formats={formats} />
    </div>;
  }
  const trace = view.context?.mode === "full" ? phaseTrace(view.progress, view.context) : null;
  const phase = phaseText(view.progress, view.context);
  return <div className="run-state">
    <p className="selection-status" role="status">{activeText(view)}</p>
    {/* Indeterminate: Rust gives no total, so no percentage or ETA is shown. */}
    <progress aria-label="Avanzamento dell'analisi" />
    {view.decisionFailed && <p className="selection-status" role="alert">{DECISION_FAILED}</p>}
    {view.cancel === "too_late" && <p className="selection-status" role="status">{CANCEL_TOO_LATE}</p>}
    {view.cancel === "failed" && <p className="selection-status" role="status">{CANCEL_FAILED}</p>}
    {phase && <p>{trace === null ? phase : `${phase}: tracciato ${trace}`}</p>}
    <GateNote gate={view.gate} />
    <RunCounters progress={view.progress} context={view.context} formats={formats} />
  </div>;
}

/** Rust holds the report of a run earlier than `run`. */
function previousReport(report: RunRef | null, run: RunRef): boolean {
  return report !== null && report.run_id !== run.run_id && laterRun(report, run) === run;
}

/** Trace of the D09 choice for this run, as Rust recorded it. */
function GateNote({ gate }: { gate: BudgetGate | null }) {
  if (gate?.state === "proceeded") return <p>Soglia di avviso superata: hai scelto Procedi comunque, l’input viene analizzato per intero.</p>;
  if (gate?.state === "declined") return <p>Soglia di avviso superata: hai scelto Annulla.</p>;
  if (gate?.state === "within_budget") return <p>File entro le soglie di avviso configurate.</p>;
  return null;
}

/** Last Rust sample as counted by the service; no total, share or ETA. */
function RunCounters({ progress, context, formats }: { progress: RunProgress | null; context: RunContext | null; formats: string | null }) {
  return <dl className="selection-summary" aria-label="Contatori del servizio">
    {counterRows(progress, context).map(row => <Fragment key={row.label}><dt>{row.label}</dt><dd>{row.value}</dd></Fragment>)}
    {formats !== null && <><dt>Formati del report</dt><dd>{formats}</dd></>}
  </dl>;
}

/** D09 warning with the counters Rust measured. Modal native dialog: focus
 * stays inside, Esc means Annulla, Annulla has the initial focus. */
export function BudgetDialog({ gate, deciding, onDecide }: { gate: BudgetGate; deciding: boolean; onDecide: (decision: "proceed" | "cancel") => void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  // Layout effect: close() runs while the element is still attached, so the
  // browser returns the focus to "Avvia analisi" when the decision is taken.
  useLayoutEffect(() => {
    const element = dialog.current;
    if (element && typeof element.showModal === "function" && !element.open) element.showModal();
    return () => { if (element?.open) element.close(); };
  }, []);
  return <dialog ref={dialog} className="budget-dialog" aria-labelledby="budget-title" aria-describedby="budget-text"
    onCancel={event => { event.preventDefault(); if (!deciding) onDecide("cancel"); }}>
    <BudgetChoice gate={gate} deciding={deciding} onDecide={onDecide} />
  </dialog>;
}

/** Content and actions of the dialog (no hooks: rendered and clicked in tests). */
export function BudgetChoice({ gate, deciding, onDecide }: { gate: BudgetGate; deciding: boolean; onDecide: (decision: "proceed" | "cancel") => void }) {
  const audit = gate.audit;
  if (audit === null) return null;
  return <>
    <h3 id="budget-title">Soglia di avviso superata</h3>
    <p id="budget-text">I file superano la soglia di avviso configurata. L’analisi non ridurrà l’input per rientrare nella soglia.</p>
    <dl className="selection-summary" aria-label="Misure del servizio">
      {audit.input_budget !== null && <><dt>Input</dt><dd>{bytes(audit.input_bytes)} (soglia {bytes(audit.input_budget)}){audit.input_budget_exceeded ? ", superata" : ""}</dd></>}
      {audit.reference_budget !== null && <><dt>Reference</dt><dd>{bytes(audit.reference_bytes)} (soglia {bytes(audit.reference_budget)}){audit.reference_budget_exceeded ? ", superata" : ""}</dd></>}
      {audit.missing_reference_files !== "0" && <><dt>Reference mancanti</dt><dd>{audit.missing_reference_files} file (non sono dataset vuoti)</dd></>}
    </dl>
    <div className="dialog-actions">
      <button type="button" autoFocus aria-disabled={deciding} onClick={() => { if (!deciding) onDecide("cancel"); }}>Annulla</button>
      <button type="button" className="primary" aria-disabled={deciding} onClick={() => { if (!deciding) onDecide("proceed"); }}>Procedi comunque</button>
    </div>
  </>;
}
