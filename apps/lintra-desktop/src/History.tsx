// «Storico» section (U-CAD-05, author decisions of 9 December 2026): key and
// archive, schema and namespace, inputs per trace, reference policy chosen
// at every run, start and progress, preview with gating, C1 origins and the
// PROCEED consent. Every check is Rust's: the renderer sends identifiers and
// typed values, shows the DTOs it receives and never handles a path, a key,
// a record or a correlation value. Approval (U-CAD-06): the renderer sends
// the candidate reference, the confirmation Rust showed and a format; Rust
// opens the native confirmation and save dialog, publishes report, summary
// and audit, then commits. The outcome is shown exactly as Rust settled it.
// Reads (U-CAD-07): the renderer names the verified archive and the values
// of the line's namespace parameters; Rust lists revisions with their
// provenance, computes a revision's diff on its worker and returns only the
// counts, exports the diff rows through the native dialog and looks a record
// up by a key typed in a native dialog. No record or key value reaches React.
import { Fragment, useEffect, useRef, useState } from "react";
import {
  IpcError, archiveNameValid, catalogPage, errorText, historyArchiveFlow, integerText, historyArchiveBackup, historyArchiveChoose, historyArchiveRestore, historyArchiveCreate, historyArchiveState, historyCandidateApprove, historyCandidateDecide, historyCandidateState, historyInputChoose,
  historyKeyChoose, historyNamespaceCheck, historyNamespaceParameters, historyOmissionsConsent, historyOmissionsState,
  historyOriginAttest, historyOriginsPage, historyOriginWithdraw, historyReadDiff, historyReadDiffCancel, historyReadDiffExport, historyReadDiffState,
  historyReadRecord, historyReadSnapshots, historyRunStart, historyRunState, historyRunTraces,
  validationAcknowledge, validationBudget, validationBudgetDecide, validationCancel,
  type BudgetGate, type CatalogPage, type ExportFormat, type HistoryArchiveState, type HistoryCandidate, type HistoryCrossRun, type HistoryKind, type HistoryOutcome, type HistoryRunState, type HistoryTrace, type InputPreviewDto,
  type HistoryRevision, type HistoryRevisionDiff, type MissingOrigin, type NamespaceParameter, type NamespacePreflight, type Omissions, type OriginsPage,
  type ReferencePolicy, type RunRef, type SchemaDescriptor, type FlowArchiveOperation, type FlowArchiveState,
} from "./ipc";
import { REPORT_FORMATS } from "./analysis";
import { archiveInUseText, flowArchiveText, APPROVAL_DISPOSITIONS, DECISIONS, DIFF_LABELS, POLICIES, STATUS_LABELS, approvalText, attestProblem, blockingFacts, dateText, diffExportText,
  identifierProblem, recordText, rejectionText, runActive, terminalText, unknownReasonText } from "./historical";
import { POLL_MS } from "./run";
import { BudgetDialog } from "./RunPanel";
import { Badge, Button, Card } from "./ui";

/** Everything the section shows; each value is a DTO Rust returned or text the operator typed. */
export type HistoryModel = {
  archive: HistoryArchiveState | null;
  keyId: string;
  /** Folder name of a new archive in the per-account folder (U-OPS-03). */
  archiveName: string;
  schemas: SchemaDescriptor[] | null;
  schemaRef: string | null;
  parameters: NamespaceParameter[] | null;
  /** Snapshot (CAD) or cross-run (SIOC) profile of the chosen schema, as Rust resolved it. */
  kind: HistoryKind | null;
  traces: HistoryTrace[] | null;
  /** Set when the chosen schema has no historical profile. */
  notHistorical: boolean;
  /** The flow's archive of the account (M-FLUSSI-02, D-09), as Rust resolved it. */
  flowArchive: FlowArchiveState | null;
  values: Record<string, string>;
  submissionId: string;
  preflight: NamespacePreflight | null;
  /** No default: the policy is chosen again for every run (author decision 3). */
  policy: ReferencePolicy | null;
  startRejection: string | null;
  run: HistoryRunState | null;
  /** D09 gate of the running run, as Rust reports it (R1-02). */
  gate: BudgetGate | null;
  candidate: HistoryCandidate | null;
  origins: OriginsPage | null;
  omissions: Omissions | null;
  /** Committed revisions read so far for the line, as Rust listed them (U-CAD-07). */
  history: { lineKey: string; generation: string | null; snapshots: HistoryRevision[]; next: string | null } | null;
  /** The revision diff Rust holds, polled while it runs. */
  diff: HistoryRevisionDiff | null;
  /** `lineKeyOf` the line the diff was asked for: shown and exported only
   * while that line is still the one selected (Codex R1-02). */
  diffLine: string | null;
  /** Outcome of the last export or record lookup, next to the reads. */
  readNote: { text: string; alert: boolean } | null;
  /** Outcome of the last request, error or rejection, shown next to the section. */
  message: { text: string; alert: boolean } | null;
  pending: boolean;
};

export type HistoryActions = {
  setKeyId: (value: string) => void;
  chooseKey: () => void;
  chooseArchive: () => void;
  setArchiveName: (value: string) => void;
  createArchive: () => void;
  backupArchive: () => void;
  restoreArchive: () => void;
  chooseSchema: (schemaRef: string) => void;
  /** D-09/D-10: resolve, create, select or import the chosen flow's archive. */
  flowArchive: (operation: FlowArchiveOperation) => void;
  setValue: (parameterId: string, text: string) => void;
  setSubmissionId: (value: string) => void;
  check: () => void;
  chooseInput: (traceId: string) => void;
  setPolicy: (policy: ReferencePolicy) => void;
  start: () => void;
  interrupt: () => void;
  decideBudget: (decision: "proceed" | "cancel") => void;
  abandon: () => void;
  approve: (format: ExportFormat) => void;
  moreOrigins: (offset: string) => void;
  attest: (origin: MissingOrigin, form: AttestForm) => void;
  withdraw: (origin: MissingOrigin) => void;
  consent: (confirmation: string) => void;
  readHistory: () => void;
  moreHistory: () => void;
  diff: (revision: string) => void;
  cancelDiff: () => void;
  exportDiff: () => void;
  findRecord: (traceId: string) => void;
};
export type AttestForm = { year: string; quarter: string; reference: string; responsible: string; evidence_sha256: string };

/** The slot while a decision is awaited, read from Rust at every poll: a
 * commit the core found not written republishes the candidate under a new
 * reference, which a lost reply would otherwise hide (Codex U-CAD-06 R1-02). */
export async function awaitedCandidate(state: HistoryRunState): Promise<HistoryCandidate | undefined> {
  return state.phase === "awaiting_decision" ? historyCandidateState() : undefined;
}

/** «Approva…»: Rust opens the native dialogs. A failed request, a reply
 * lost after Rust handled it included, shows the slot as Rust has it now
 * and is never retried (R1-02). */
export async function approveCandidate(shown: HistoryCandidate, format: ExportFormat): Promise<Partial<HistoryModel> | undefined> {
  if (shown.candidate === null) return;
  let answer;
  try { answer = await historyCandidateApprove(shown.candidate, shown.review.confirmation, format); }
  catch (reason) {
    const candidate = await historyCandidateState().catch(() => shown);
    return { candidate, message: { text: historyErrorText(reason), alert: true } };
  }
  return { candidate: answer.candidate, message: answer.disposition === "requested" ? null
    : { text: APPROVAL_DISPOSITIONS[answer.disposition], alert: answer.disposition === "destination_not_allowed" } };
}

/** The run Rust accepted although its reply was lost (LIFECYCLE.md,
 * T-UR-124): read back, never started again. Null when nothing was started,
 * so the failure is shown: a refusal by Rust, or a current run that is the
 * `previous` one or on another archive. */
export async function runAfterLostStart(reason: unknown, archiveRef: string, previous: RunRef | null): Promise<HistoryRunState | null> {
  if (reason instanceof IpcError && ["IPC_BUSY", "IPC_STALE_CONTEXT", "IPC_INVALID_STATE"].includes(reason.code)) return null;
  // The read may fail like the start did: a few attempts, then the error.
  for (let attempt = 0; attempt < 5; attempt += 1) {
    if (attempt > 0) await new Promise(resolve => setTimeout(resolve, POLL_MS));
    try {
      const state = await historyRunState();
      return state.run !== null && state.archive_ref === archiveRef && runKey(state.run) !== runKey(previous) ? state : null;
    } catch { /* read again */ }
  }
  return null;
}

/** Start of the section: nothing chosen, no reference policy (author decision 3). */
export const INITIAL_HISTORY: HistoryModel = {
  archive: null, keyId: "", archiveName: "", schemas: null, schemaRef: null, parameters: null, kind: null, traces: null, notHistorical: false, flowArchive: null,
  values: {}, submissionId: "", preflight: null, policy: null, startRejection: null, run: null, gate: null, candidate: null,
  origins: null, omissions: null, history: null, diff: null, diffLine: null, readNote: null, message: null, pending: false,
};
const runKey = (run: RunRef | null) => run === null ? null : `${run.instance_id}:${run.run_id}`;

/**
 * State and requests of the section. One request at a time (`pending`); a
 * run is polled until it is finished and its job acknowledged, so the next
 * ordinary or historical start finds the validation slot free. A report the
 * run published is handed to Risultati through `onReport`.
 */
/** The schema list read again (D-11, Codex R1-04): a rescan in Analisi may
 * have renamed every reference. The chosen schema is kept when its reference
 * still names it; found again by flow, version and source under a new
 * reference, it is chosen again (`rechoose`), so Rust reads its parameters,
 * traces and archive; gone, the choice starts again. While a historical run
 * is active nothing changes, the list included, so the chosen schema's key
 * is still there when the run ends and the list is read again (Codex
 * R2-01). */
export function reconcileSchemas(state: HistoryModel, schemas: SchemaDescriptor[]): { model: HistoryModel; rechoose: string | null } {
  if (runActive(state.run)) return { model: state, rechoose: null };
  const chosen = state.schemas?.find(schema => schema.schema_ref === state.schemaRef) ?? null;
  if (state.schemaRef === null || chosen === null
      || schemas.some(schema => schema.schema_ref === state.schemaRef)) return { model: { ...state, schemas }, rechoose: null };
  const again = schemas.find(schema => schema.flow_id === chosen.flow_id && schema.schema_version === chosen.schema_version
    && schema.provenance?.bundle_source === chosen.provenance?.bundle_source);
  return { model: { ...state, schemas, schemaRef: null, parameters: null, kind: null, traces: null, notHistorical: false, flowArchive: null,
    values: {}, preflight: null, startRejection: null, history: null, diff: null, diffLine: null, readNote: null,
    message: again ? null : { text: "L’elenco degli schemi è cambiato: scegli di nuovo lo schema.", alert: false } },
  rechoose: again?.schema_ref ?? null };
}

export function useHistory(serviceReady: boolean, onReport: (run: RunRef) => void, entered = true): [HistoryModel, HistoryActions] {
  const [model, setModel] = useState<HistoryModel>(INITIAL_HISTORY);
  const current = useRef(model);
  current.current = model;
  /** Also what the next line reads: two answers between two renders never
   * overwrite each other. */
  const patch = (update: Partial<HistoryModel>) => {
    current.current = { ...current.current, ...update };
    setModel(state => ({ ...state, ...update }));
  };
  const report = useRef(onReport);
  report.current = onReport;
  /** Runs one request; a failure keeps every value Rust last returned. */
  const request = (work: () => Promise<Partial<HistoryModel> | undefined>) => {
    if (current.current.pending) return;
    patch({ pending: true, message: null });
    void work().then(update => patch({ ...(update ?? {}), pending: false }),
      reason => patch({ pending: false, message: { text: historyErrorText(reason), alert: true } }));
  };
  const listing = async (archiveRef: string) => ({
    origins: await historyOriginsPage(archiveRef), omissions: await historyOmissionsState(archiveRef) });

  useEffect(() => {
    if (!serviceReady) return;
    let alive = true;
    void (async () => {
      const archive = await historyArchiveState();
      // Said once by Rust: the remembered key could not be loaded (T-UR-123).
      if (alive) patch({ archive, keyId: archive.key?.key_id ?? current.current.keyId,
        message: archive.rejection === null ? current.current.message : { text: rejectionText(archive.rejection), alert: true } });
      const run = await historyRunState();
      if (alive) patch({ run });
    })().catch(reason => { if (alive) patch({ message: { text: historyErrorText(reason), alert: true } }); });
    return () => { alive = false; };
  }, [serviceReady]);
  // The schema list, read each time the section is entered (Codex R1-04)
  // and when a historical run ends there (R2-01).
  const active = runActive(model.run);
  useEffect(() => {
    if (!serviceReady || !entered || active) return;
    let alive = true;
    void (async () => {
      const schemas: SchemaDescriptor[] = [];
      let offset: string | null = "0";
      // The bundle catalog is small; 16 pages of 64 bound the loop.
      for (let page = 0; offset !== null && page < 16; page += 1) {
        const found: CatalogPage = await catalogPage(offset);
        schemas.push(...found.entries);
        offset = found.next_offset;
      }
      if (!alive) return;
      const { model: next, rechoose } = reconcileSchemas(current.current, schemas);
      setModel(next);
      current.current = next;
      if (rechoose !== null) return actions.chooseSchema(rechoose);
      // Analisi may have resolved another flow's archive since (T-UR-119):
      // the section names, reads and copies only the one Rust holds now.
      if (next.archive === null) return;
      const archive = await historyArchiveState();
      const same = (archive.archive?.archive_ref ?? null) === archiveRef();
      if (!alive || (same && archive.archive !== null)) return;
      // None held, as after a refusal: coming back is also how to try again.
      if (next.kind !== null && archive.key !== null) actions.flowArchive("default");
      else if (!same) patch(archiveAnswer(archive));
    })().catch(reason => { if (alive) patch({ message: { text: historyErrorText(reason), alert: true } }); });
    return () => { alive = false; };
  }, [serviceReady, entered, active]);

  // Polling of the run: phase and outcome from history_run_state, the
  // candidate review while a decision is awaited, then the job terminal.
  const polled = model.run?.run ?? null;
  const acknowledged = useRef<string | null>(null);
  const following = polled !== null && acknowledged.current !== runKey(polled);
  useEffect(() => {
    if (!following || polled === null) return;
    let alive = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const tick = async () => {
      const state = await historyRunState();
      if (!alive) return;
      const update: Partial<HistoryModel> = { run: state };
      // The worker counts the inputs before the evaluation; over the soft
      // budget it waits for the operator's explicit choice (D09).
      if (state.phase === "running" && state.run !== null) update.gate = await validationBudget(state.run);
      // Read from Rust at every poll while a decision is awaited: a commit
      // the core found not written republishes the candidate under a fresh
      // reference, which a lost reply would otherwise hide (Codex R1-02).
      const candidate = await awaitedCandidate(state);
      if (candidate !== undefined) update.candidate = candidate;
      // Finished means the job is terminal (Rust ties the two): acknowledge it
      // so the slot is free for the next run, ordinary or historical.
      let published: RunRef | null = null;
      let done = false;
      if (state.phase === "finished" && state.run !== null && state.terminal !== null && runKey(state.run) === runKey(polled)) {
        try { await validationAcknowledge(state.run); }
        catch (reason) {
          // Acknowledged before a reload of the page, or replaced since.
          if (!(reason instanceof IpcError && reason.code === "IPC_STALE_CONTEXT")) throw reason;
        }
        if (state.terminal.kind === "validation" && state.terminal.report_available) published = state.run;
        Object.assign(update, { candidate: null }, current.current.kind === "cross_run" ? {} : await listing(state.archive_ref));
        done = true;
      }
      if (!alive) return false;
      // Marked acknowledged only once the finished state is patched: a render
      // in between (Risultati told of the report, for one) would see the run
      // acknowledged, end this effect and drop the patch, leaving the run
      // shown as in progress for good (U-CAD-08).
      patch(update);
      if (done) acknowledged.current = runKey(polled);
      if (published !== null) report.current(published);
      return !done;
    };
    const loop = () => void tick().then(again => { if (alive && again) timer = setTimeout(loop, POLL_MS); },
      () => { if (alive) timer = setTimeout(loop, POLL_MS); });
    loop();
    return () => { alive = false; if (timer !== undefined) clearTimeout(timer); };
  }, [runKey(polled), following]);

  // Polling of the revision diff while Rust's worker computes it.
  const diffRunning = model.diff?.phase === "running";
  useEffect(() => {
    if (!diffRunning) return;
    let alive = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const loop = () => void historyReadDiffState().then(diff => {
      if (!alive) return;
      patch({ diff });
      if (diff?.phase === "running") timer = setTimeout(loop, POLL_MS);
    }, () => { if (alive) timer = setTimeout(loop, POLL_MS); });
    timer = setTimeout(loop, POLL_MS);
    return () => { alive = false; if (timer !== undefined) clearTimeout(timer); };
  }, [diffRunning]);

  const archiveRef = () => current.current.archive?.archive?.archive_ref ?? null;
  const readLine = () => lineOf(current.current);
  /** A new line drops the diff of the old one; a diff still computing is
   * cancelled too, so the new line can ask for its own at once. The cancel
   * is best effort: if it is lost, the next diff is refused as busy. */
  const leaveLine = () => {
    if (current.current.diff?.phase === "running") void historyReadDiffCancel().catch(() => undefined);
    return { history: null, diff: null, diffLine: null, readNote: null };
  };
  const page = async (after: string | null) => {
    const line = readLine();
    if (line === null) return;
    const lineKey = JSON.stringify(line);
    const read = await historyReadSnapshots(line, after);
    if (read.rejection !== null) return { history: null, ...await refused(read.rejection) };
    const shown = after !== null && current.current.history?.lineKey === lineKey ? current.current.history.snapshots : [];
    return { history: { lineKey, generation: read.generation, snapshots: [...shown, ...read.snapshots], next: read.next } };
  };
  /** A new archive state from Rust. A change made in «Chiave e archivio»
   * makes Rust drop the flow's active archive, so it is no longer named
   * (Codex R2-01 of M-FLUSSI-05). */
  const archiveAnswer = (archive: HistoryArchiveState) => ({ archive, flowArchive: null, preflight: null, origins: null, omissions: null, history: null, diff: null, diffLine: null, readNote: null,
    message: archive.rejection === null ? null : { text: rejectionText(archive.rejection), alert: true } });
  /** A refusal of Rust, which may have released the archive (T-UR-120): the
   * section keeps the reason and shows nothing read from an archive Rust no
   * longer holds, or holds but not for this flow. If Rust does not say, it is
   * taken as released. */
  const refused = async (reason: string): Promise<Partial<HistoryModel>> => {
    const message = { text: rejectionText(reason), alert: true };
    const held = await historyArchiveState().catch(() => null);
    if (held !== null && (held.archive?.archive_ref ?? null) === archiveRef())
      return reason === "import_interrupted" ? { preflight: null, history: null, diff: null, diffLine: null, readNote: null, message } : { message };
    const state = held ?? { schemaVersion: 1, key: current.current.archive?.key ?? null, archive: null, rejection: null };
    // None is held because the flow's own waits to be put back: not a flow without an archive.
    const flowArchive: FlowArchiveState | null = reason === "import_interrupted" && state.archive === null
      ? { schemaVersion: 2, state: { ...state, rejection: reason }, active: null, imported: null } : null;
    return { ...archiveAnswer(state), flowArchive, message };
  };
  /** The flow's archive becomes the section's archive; a missing or refused
   * one is said in the operator's words (D-09), and an import lists what it
   * holds (D-10). */
  const flowAnswer = (flow: FlowArchiveState) => ({ ...archiveAnswer(flow.state), flowArchive: flow, message: flowArchiveText(flow) });
  const actions: HistoryActions = {
    setKeyId: keyId => patch({ keyId }),
    chooseKey: () => request(async () => archiveAnswer(await historyKeyChoose(current.current.keyId))),
    chooseArchive: () => request(async () => archiveAnswer(await historyArchiveChoose())),
    setArchiveName: archiveName => patch({ archiveName }),
    createArchive: () => request(async () => archiveAnswer(await historyArchiveCreate(current.current.archiveName))),
    restoreArchive: () => request(async () => {
      const answer = await historyArchiveRestore();
      const { restored } = answer;
      if (restored === null) return answer.state.rejection === null && answer.state.archive?.archive_ref === archiveRef()
        ? {} : archiveAnswer(answer.state);
      return { ...archiveAnswer(answer.state), message: { alert: false, text: `Backup ripristinato in «${restored.name}» e verificato: `
        + `${restored.namespaces} namespace, ${restored.revisions} revisioni, ${restored.records} record, ${restored.facts} fatti. È l’archivio in uso.` } };
    }),
    backupArchive: () => request(async () => {
      const shown = archiveRef();
      if (shown === null) return;
      const answer = await historyArchiveBackup(shown);
      return { message: answer.rejection === null
        ? { text: `Backup verificato: «${answer.backup.name}» nella cartella dati del tuo account.`, alert: false }
        : { text: rejectionText(answer.rejection), alert: true } };
    }),
    chooseSchema: schemaRef => request(async () => {
      const [parameters, traces] = [await historyNamespaceParameters(schemaRef), await historyRunTraces(schemaRef)];
      // C1 origins and PROCEED belong to the snapshot (CAD) flow: a cross-run
      // profile drops them, a snapshot one reads Rust's slot again (Codex R1-01).
      // D-09: the flow's archive, resolved as Analisi resolves it.
      const flow = parameters.kind !== null && current.current.archive?.key ? await historyArchiveFlow("default", schemaRef) : null;
      const resolved = flow === null ? { flowArchive: null } : flowAnswer(flow);
      const archive = flow === null ? archiveRef() : flow.state.archive?.archive_ref ?? null;
      const listed = parameters.kind === "cross_run" ? { origins: null, omissions: null } : archive === null ? {} : await listing(archive);
      return { schemaRef, parameters: parameters.parameters, kind: parameters.kind, traces: traces.traces, values: {}, preflight: null, startRejection: null,
        ...resolved, ...listed, ...leaveLine(),
        notHistorical: parameters.rejection !== null || traces.rejection !== null };
    }),
    flowArchive: operation => request(async () => {
      const schemaRef = current.current.schemaRef;
      if (schemaRef === null) return;
      return { ...flowAnswer(await historyArchiveFlow(operation, schemaRef)), ...leaveLine() };
    }),
    setValue: (parameterId, text) => patch({ values: { ...current.current.values, [parameterId]: text }, preflight: null,
      ...(current.current.parameters?.some(p => p.parameter_id === parameterId && p.namespace) ? leaveLine() : {}) }),
    setSubmissionId: submissionId => patch({ submissionId, preflight: null }),
    check: () => request(async () => {
      const { schemaRef, submissionId } = current.current;
      const archive = archiveRef();
      if (schemaRef === null || archive === null) return;
      const preflight = await historyNamespaceCheck(schemaRef, archive, submissionId, namespaceValues(current.current));
      return preflight.rejection === null ? { preflight, message: null } : { preflight, ...await refused(preflight.rejection) };
    }),
    chooseInput: traceId => request(async () => {
      const { schemaRef, traces } = current.current;
      if (schemaRef === null || traces === null) return;
      const choice = await historyInputChoose(schemaRef, traceId);
      if (choice.disposition === "cancelled") return { message: { text: "Scelta annullata: resta il file scelto prima, se c’era.", alert: false } };
      return { traces: traces.map(trace => trace.trace_id === traceId ? { ...trace, input: choice.input } : trace) };
    }),
    setPolicy: policy => patch({ policy }),
    start: () => request(async () => {
      const state = current.current;
      const archive = archiveRef();
      if (state.schemaRef === null || archive === null || state.policy === null) return;
      let started;
      try { started = await historyRunStart(state.schemaRef, archive, state.submissionId, namespaceValues(state), state.policy); }
      catch (reason) {
        const run = await runAfterLostStart(reason, archive, state.run?.run ?? null);
        if (run === null) throw reason;
        return { policy: null, startRejection: null, candidate: null, gate: null, run };
      }
      // The policy is not remembered: the next run asks for it again.
      if (started.run === null) {
        const listed = started.rejection === "consent_required" ? await listing(archive) : {};
        return { ...listed, policy: null, startRejection: started.rejection, ...await refused(started.rejection) };
      }
      // Rust accepted it: the polling reads its state from here on.
      return { policy: null, startRejection: null, candidate: null, gate: null, run: { schemaVersion: 1, run: started.run, archive_ref: archive,
        phase: "running", rejection: null, outcome: null, decision: null, approval: null, terminal: null } };
    }),
    interrupt: () => request(async () => {
      const run = current.current.run?.run;
      if (run == null) return;
      const answer = await validationCancel(run);
      if (answer === "too_late") return { message: { text: "La run attende una decisione: per chiuderla abbandona il candidato.", alert: false } };
    }),
    decideBudget: decision => request(async () => {
      const gate = current.current.gate;
      if (gate === null || gate.confirmation_ref === null) return;
      await validationBudgetDecide(gate.run, gate.confirmation_ref, decision);
      return { gate: await validationBudget(gate.run) };
    }),
    abandon: () => request(async () => {
      const shown = current.current.candidate;
      if (shown === null || shown.candidate === null) return;
      return { candidate: await historyCandidateDecide(shown.candidate, shown.review.confirmation, "abandon") };
    }),
    approve: format => request(async () => {
      const shown = current.current.candidate;
      if (shown !== null) return approveCandidate(shown, format);
    }),
    moreOrigins: offset => request(async () => {
      const archive = archiveRef();
      if (archive !== null) return { origins: await historyOriginsPage(archive, offset) };
    }),
    attest: (origin, form) => request(async () => {
      const archive = archiveRef();
      if (archive === null) return;
      const answer = await historyOriginAttest(archive, origin.origin_ref, { year: Number(form.year), quarter: Number(form.quarter),
        reference: form.reference, responsible: form.responsible, evidence_sha256: form.evidence_sha256 });
      const message = answer.outcome === "rejected" ? { text: rejectionText(answer.rejection), alert: true }
        : { text: answer.outcome === "attested" ? "Origine attestata: vale per tutte le prossime run con lo stesso archivio, schema, namespace e periodo, finché non la ritiri o non chiudi Lintra." : "Attestazione annullata.", alert: false };
      return { message, origins: await historyOriginsPage(archive, current.current.origins?.offset ?? "0") };
    }),
    withdraw: origin => request(async () => {
      const archive = archiveRef();
      if (archive === null) return;
      await historyOriginWithdraw(archive, origin.origin_ref);
      return { origins: await historyOriginsPage(archive, current.current.origins?.offset ?? "0"),
        message: { text: "Attestazione ritirata: l’evento torna da attestare.", alert: false } };
    }),
    readHistory: () => request(async () => ({ ...(await page(null)), readNote: null })),
    moreHistory: () => request(async () => {
      const next = current.current.history?.next ?? null;
      if (next !== null) return page(next);
    }),
    diff: revision => request(async () => {
      const line = readLine();
      if (line === null) return;
      const started = await historyReadDiff(line, revision);
      if (started.rejection !== null) return refused(started.rejection);
      return { diff: await historyReadDiffState(), diffLine: JSON.stringify(line), readNote: null };
    }),
    cancelDiff: () => request(async () => ({ diff: await historyReadDiffCancel() })),
    exportDiff: () => request(async () => {
      const diff = shownDiff(current.current);
      if (diff === null || diff.phase !== "ready") return;
      const answer = await historyReadDiffExport(diff.archive_ref, diff.revision);
      return { readNote: diffExportText(answer), diff: await historyReadDiffState() };
    }),
    findRecord: traceId => request(async () => {
      const line = readLine();
      if (line === null) return;
      const found = await historyReadRecord(line, traceId);
      return found.reason === "import_interrupted" ? refused(found.reason) : { readNote: recordText(found) };
    }),
    consent: confirmation => request(async () => {
      const archive = archiveRef();
      const omission = current.current.omissions?.omission;
      if (archive === null || omission == null) return;
      const omissions = await historyOmissionsConsent(archive, omission.omission_ref, confirmation);
      return { omissions, message: omissions.rejection === null
        ? { text: "Consenso registrato per i tracciati elencati: avvia di nuovo la run, che resterà parziale.", alert: false }
        : { text: rejectionText(omissions.rejection), alert: true } };
    }),
  };
  return [model, actions];
}

/** Errors of a history request; a stale or refused request leaves Rust unchanged. */
export function historyErrorText(error: unknown): string {
  if (error instanceof IpcError) {
    if (error.code === "IPC_BUSY") return "Il servizio è occupato (un’altra analisi o un dialogo aperto). Riprova quando ha finito.";
    if (error.code === "IPC_STALE_CONTEXT") return "Il riferimento mostrato non è più quello del servizio: aggiorna la sezione e riprova.";
    if (error.code === "IPC_INVALID_STATE") return "Operazione non consentita nello stato attuale: controlla archivio, input e run in corso.";
    if (error.code === "IPC_TECHNICAL_FAILURE") return "Errore tecnico del servizio locale. Riprova; se il problema resta, chiudi e riapri Lintra.";
  }
  return errorText(error);
}

/** Namespace values and submission ID in the syntax of the wire; domains,
 * period and binding are checked by Rust. */
/** Why a typed archive name would be refused, before sending it; an empty
 * field is not a problem yet, the button just stays unavailable. */
export function archiveNameProblem(name: string): string | null {
  if (name === "" || archiveNameValid(name)) return null;
  return /^[A-Za-z0-9][A-Za-z0-9_-]{0,63}$/.test(name) ? "«CON», «NUL», «COM1» e simili sono nomi riservati da Windows."
    : "Da 1 a 64 caratteri: lettere senza accenti, cifre, «-» e «_», iniziando con una lettera o una cifra.";
}

export function namespaceProblem(parameters: NamespaceParameter[], values: Record<string, string>, submissionId: string): string | null {
  for (const parameter of parameters) {
    const text = values[parameter.parameter_id] ?? "";
    if (text === "") return "Compila tutti i parametri del namespace.";
    if (parameter.value_kind === "integer" && !integerText(text)) return `«${parameter.parameter_id}» deve essere un numero intero.`;
  }
  return identifierProblem(submissionId, "l’ID di invio");
}

/** Fields the operator must fill before Rust is asked to start; Rust checks
 * them again (binding, inputs, keys). Returns the first thing missing. */
export function missingForStart(input: { archiveRef: string | null; parameters: NamespaceParameter[] | null; values: Record<string, string>;
  submissionId: string; traces: HistoryTrace[] | null; policy: ReferencePolicy | null }): string | null {
  if (input.archiveRef === null) return "Scegli chiave e archivio.";
  if (input.parameters === null || input.traces === null) return "Scegli uno schema con profilo storico.";
  const namespace = namespaceProblem(input.parameters, input.values, input.submissionId);
  if (namespace !== null) return namespace;
  if (!input.traces.some(trace => trace.input !== null)) return "Scegli almeno un file di input.";
  if (input.policy === null) return "Scegli la politica per i dati di riferimento di questa run.";
  return null;
}

/** What is missing before the committed history of the line can be read:
 * the verified archive and the values of the parameters naming the line. */
export function readProblem(archiveRef: string | null, parameters: NamespaceParameter[] | null, values: Record<string, string>): string | null {
  if (archiveRef === null) return "Scegli prima chiave e archivio.";
  if (parameters === null) return "Scegli uno schema con profilo storico.";
  for (const parameter of parameters.filter(p => p.namespace)) {
    const text = values[parameter.parameter_id] ?? "";
    if (text === "") return `Compila «${parameter.parameter_id}»: individua lo storico da leggere.`;
    if (parameter.value_kind === "integer" && !integerText(text)) return `«${parameter.parameter_id}» deve essere un numero intero.`;
  }
  return null;
}

/** The line a read names, or null while archive, schema or values are missing. */
function lineOf(model: HistoryModel) {
  const archive = model.archive?.archive?.archive_ref ?? null;
  if (archive === null || model.schemaRef === null || model.parameters === null || readProblem(archive, model.parameters, model.values) !== null) return null;
  return { schemaRef: model.schemaRef, archiveRef: archive, values: lineValues(model) };
}

/** Identity of the line selected now: schema, archive and namespace values. */
export function lineKeyOf(model: HistoryModel): string | null {
  const line = lineOf(model);
  return line === null ? null : JSON.stringify(line);
}

/** The revisions and the diff read for the line selected now, else null: a
 * late answer for another line is never shown or exported (Codex R1-02). */
function shownHistory(model: HistoryModel) {
  return model.history !== null && model.history.lineKey === lineKeyOf(model) ? model.history : null;
}
function shownDiff(model: HistoryModel) {
  return model.diff !== null && model.diffLine === lineKeyOf(model) ? model.diff : null;
}

/** Values of the parameters naming the line only: the period is a run's. */
function lineValues(model: HistoryModel) {
  return namespaceValues(model).filter(value => model.parameters?.some(p => p.parameter_id === value.parameter_id && p.namespace));
}

function namespaceValues(model: HistoryModel) {
  return (model.parameters ?? []).map(parameter => ({ parameter_id: parameter.parameter_id, kind: parameter.value_kind,
    text: model.values[parameter.parameter_id] ?? "" }));
}

/** The section. Presentational: everything comes from the model. */
export function HistoryView({ model, actions }: { model: HistoryModel; actions: HistoryActions }) {
  const active = runActive(model.run);
  const locked = model.pending || active;
  const archive = model.archive?.archive ?? null;
  const missing = missingForStart({ archiveRef: archive?.archive_ref ?? null, parameters: model.parameters, values: model.values,
    submissionId: model.submissionId, traces: model.traces, policy: model.policy });
  const keyProblem = identifierProblem(model.keyId, "il Key ID");
  const nameProblem = archiveNameProblem(model.archiveName);
  const canCreate = !locked && model.archive?.key != null && model.archiveName !== "" && nameProblem === null;
  const namespace = model.parameters === null ? null : archive === null ? "Scegli prima chiave e archivio."
    : namespaceProblem(model.parameters, model.values, model.submissionId);
  return <div className="history-layout">
    <div className="history-setup">
      {model.message && <p className="selection-status" role={model.message.alert ? "alert" : "status"}>{model.message.text}</p>}
      <Card className="history-card" aria-labelledby="history-archive">
        <h2 id="history-archive">Chiave e archivio</h2>
        <div className="fields">
          <div className="field">
            <label htmlFor="history-key-id">Key ID</label>
            <input id="history-key-id" type="text" value={model.keyId} spellCheck={false} autoComplete="off" readOnly={locked}
              aria-describedby="history-key-note" onChange={event => actions.setKeyId(event.target.value)} />
            <p id="history-key-note" className="sample-note">{keyProblem ?? "Il nome della chiave, non la chiave: il file si sceglie nel dialogo di sistema."}</p>
          </div>
        </div>
        <div className="history-actions">
          <Button aria-disabled={locked || keyProblem !== null} onClick={() => { if (!locked && keyProblem === null) actions.chooseKey(); }}>
            {model.archive?.key ? "Scegli un’altra chiave" : "Scegli il file della chiave"}</Button>
          <Button aria-disabled={locked || !model.archive?.key} onClick={() => { if (!locked && model.archive?.key) actions.chooseArchive(); }}>
            {archive ? "Scegli un altro archivio" : "Scegli l’archivio"}</Button>
          <Button aria-disabled={locked || archive === null} aria-describedby="history-backup-note"
            onClick={() => { if (!locked && archive !== null) actions.backupArchive(); }}>Crea un backup</Button>
          <Button aria-disabled={locked || !model.archive?.key} aria-describedby="history-backup-note"
            onClick={() => { if (!locked && model.archive?.key) actions.restoreArchive(); }}>Ripristina un backup</Button>
        </div>
        <p id="history-backup-note" className="sample-note">Copia verificata dell’archivio scelto nella cartella dati del tuo account; prima di aggiornare Lintra fanne una.
          Il ripristino copia il backup scelto in un archivio nuovo e ne verifica tutta la storia: backup e archivi esistenti non cambiano.</p>
        <p className="selection-status" role="status">{archive
          ? `Archivio verificato con la chiave «${model.archive?.key?.key_id}» (formato ${archive.storage_format}).`
          : model.archive?.key ? `Chiave «${model.archive.key.key_id}» caricata: scegli l’archivio o creane uno nuovo.` : "Nessuna chiave caricata."}</p>
        <div className="fields">
          <div className="field">
            <label htmlFor="history-archive-name">Nuovo archivio</label>
            <input id="history-archive-name" type="text" value={model.archiveName} spellCheck={false} autoComplete="off" readOnly={locked}
              aria-describedby="history-archive-name-note" onChange={event => actions.setArchiveName(event.target.value)} />
            <p id="history-archive-name-note" className="sample-note">{nameProblem
              ?? "Lintra lo crea nella cartella dati del tuo account, con la chiave caricata. Nel nome niente dati personali."}</p>
          </div>
        </div>
        <div className="history-actions">
          <Button aria-disabled={!canCreate} onClick={() => { if (canCreate) actions.createArchive(); }}>Crea l’archivio</Button>
        </div>
      </Card>

      <Card className="history-card" aria-labelledby="history-namespace">
        <h2 id="history-namespace">Schema e namespace</h2>
        <div className="fields">
          <div className="field">
            <label htmlFor="history-schema">Schema</label>
            <select id="history-schema" value={model.schemaRef ?? ""} disabled={locked || model.schemas === null}
              onChange={event => { if (event.target.value !== "") actions.chooseSchema(event.target.value); }}>
              <option value="">{model.schemas === null ? "Caricamento…" : "Scegli uno schema"}</option>
              {(model.schemas ?? []).map(schema => <option key={schema.schema_ref} value={schema.schema_ref}>
                {schema.flow_id} · {schema.schema_version}</option>)}
            </select>
          </div>
          {(model.parameters ?? []).map(parameter => {
            const id = `history-parameter-${parameter.parameter_id}`;
            return <div className="field" key={parameter.parameter_id}>
              <label htmlFor={id}>{parameter.parameter_id} ({parameter.value_kind === "integer" ? "numero intero" : "testo"})</label>
              <input id={id} type="text" value={model.values[parameter.parameter_id] ?? ""} spellCheck={false} autoComplete="off"
                inputMode={parameter.value_kind === "integer" ? "numeric" : "text"} readOnly={locked}
                onChange={event => actions.setValue(parameter.parameter_id, event.target.value)} />
            </div>;
          })}
          {model.parameters && <div className="field">
            <label htmlFor="history-submission">ID di invio</label>
            <input id="history-submission" type="text" value={model.submissionId} spellCheck={false} autoComplete="off" readOnly={locked}
              onChange={event => actions.setSubmissionId(event.target.value)} />
          </div>}
        </div>
        {model.notHistorical && <p className="selection-status" role="alert">{rejectionText("not_historical")}</p>}
        {model.kind !== null && <>
          <p className="selection-status" role="status">{model.archive?.key ? archiveInUseText(model.archive, model.flowArchive ?? null)
            : "Carica la chiave per usare l’archivio storico del flusso."}</p>
          <div className="history-actions">
            <Button aria-disabled={locked || !model.archive?.key} aria-describedby="history-flow-note"
              onClick={() => { if (!locked && model.archive?.key) actions.flowArchive("create_default"); }}>Crea l’archivio del flusso</Button>
            <Button aria-disabled={locked || !model.archive?.key} aria-describedby="history-flow-note"
              onClick={() => { if (!locked && model.archive?.key) actions.flowArchive("select"); }}>Seleziona archivio storico</Button>
            <Button aria-disabled={locked || !model.archive?.key} aria-describedby="history-flow-note"
              onClick={() => { if (!locked && model.archive?.key) actions.flowArchive("import"); }}>Importa archivio storico</Button>
          </div>
          <p id="history-flow-note" className="sample-note">Ogni flusso ha il suo archivio nella cartella dati del tuo account, usato anche dall’analisi Full.
            L’import verifica l’archivio, mostra organizzazioni e revisioni e chiede conferma; quello sostituito resta conservato.</p>
        </>}
        {model.parameters && <div className="history-actions">
          <Button aria-disabled={locked || namespace !== null} aria-describedby="history-namespace-note"
            onClick={() => { if (!locked && namespace === null) actions.check(); }}>Verifica namespace</Button>
          <p id="history-namespace-note" className="sample-note">{namespace ?? "Rust lega i valori al namespace e legge la generazione di base."}</p>
        </div>}
        {model.preflight?.preflight && <dl className="selection-summary" aria-label="Verifica del namespace">
          <dt>Periodo</dt><dd>{model.preflight.preflight.year} · {model.preflight.preflight.month !== null
            ? `mese ${model.preflight.preflight.month}` : `trimestre ${model.preflight.preflight.quarter}`}</dd>
          <dt>Generazione di base</dt><dd>{model.preflight.preflight.base_generation ?? "Primo snapshot del namespace"}</dd>
        </dl>}
      </Card>

      {model.traces && <Card className="history-card" aria-labelledby="history-inputs">
        <h2 id="history-inputs">Tracciati</h2>
        <p>{model.kind === "cross_run"
          ? "Questo profilo richiede un file per ogni tracciato."
          : "Un tracciato senza file è assente: la run lo chiede con il consenso PROCEED e resta parziale."}</p>
        <ul className="history-traces">
          {model.traces.map(trace => <li key={trace.trace_id}>
            <div>
              <h3>Tracciato {trace.trace_id}</h3>
              <p className="selection-status">{trace.input ? inputText(trace.input) : "Nessun file scelto."}</p>
            </div>
            <Button size="sm" aria-disabled={locked} aria-label={`${trace.input ? "Scegli un altro file" : "Scegli il file"} per il tracciato ${trace.trace_id}`}
              onClick={() => { if (!locked) actions.chooseInput(trace.trace_id); }}>{trace.input ? "Cambia file" : "Scegli il file"}</Button>
          </li>)}
        </ul>
      </Card>}

      {model.traces && <Card className="history-card" aria-labelledby="history-start">
        <h2 id="history-start">Avvio</h2>
        <fieldset className="history-policy" disabled={locked}>
          <legend>Dati di riferimento per questa run</legend>
          {POLICIES.map(policy => <label key={policy.id}>
            <input type="radio" name="history-policy" value={policy.id} checked={model.policy === policy.id}
              onChange={() => actions.setPolicy(policy.id)} />
            <span><strong>{policy.label}</strong> {policy.note}</span>
          </label>)}
        </fieldset>
        <div className="history-actions">
          <Button variant="primary" aria-disabled={locked || missing !== null} aria-describedby="history-start-note"
            onClick={() => { if (!locked && missing === null) actions.start(); }}>Avvia run storica</Button>
          {model.run?.phase === "running" && <Button onClick={actions.interrupt} aria-disabled={model.pending}>Interrompi</Button>}
        </div>
        <p id="history-start-note" className="selection-status" role="status">{active ? "Una run storica è in corso." : missing ?? "Pronta per l’avvio."}</p>
      </Card>}
    </div>

    {model.run?.phase === "running" && model.gate?.state === "confirmation_required" &&
      <BudgetDialog gate={model.gate} deciding={model.pending} onDecide={actions.decideBudget} />}

    <div className="history-detail">
      <RunPanel model={model} onAbandon={actions.abandon} onApprove={actions.approve} />
      {/* Rust keeps the last CAD run's slot per archive: never offered under a cross-run profile (Codex R1-01). */}
      {model.kind !== "cross_run" && <>
        <OmissionsPanel omissions={model.omissions} pending={model.pending} onConsent={actions.consent} />
        <OriginsPanel origins={model.origins} pending={model.pending} onMore={actions.moreOrigins} onAttest={actions.attest} onWithdraw={actions.withdraw} />
      </>}
      <ReadPanel model={model} actions={actions} />
    </div>
  </div>;
}

/** Counts the core compared against the approved history (SIOC, U-NORM-04).
 * A problem count other than zero is a badge with its number, never a color alone. */
function CrossRunTable({ crossRun, outcome }: { crossRun: HistoryCrossRun; outcome: HistoryOutcome }) {
  // The core flags every first January; "empty" is the core's own record counts, not determinacy:
  // a record without its key is counted yet leaves every comparison determinate (Codex R3-01).
  const emptyJanuary = crossRun.initial_baseline && outcome.approvable && outcome.traces.every(trace => trace.records === null || trace.records === "0");
  const problem = (count: string) => count === "0" ? count : <Badge tone="error">{count}</Badge>;
  return <>
    <table className="history-table">
      <caption>Confronto con lo storico approvato, {crossRun.reporting_year} · {crossRun.reporting_month !== null ? `mese ${crossRun.reporting_month}` : `trimestre ${crossRun.reporting_quarter}`}</caption>
      <thead><tr>
        <th scope="col">Tracciato</th><th scope="col">Nuovi</th><th scope="col">Ricoperti identici</th>
        <th scope="col">Contenuto diverso</th><th scope="col">Chiavi riusate</th><th scope="col">Mancanti</th><th scope="col">Confronto</th>
      </tr></thead>
      <tbody>{crossRun.traces.map(trace => <tr key={trace.trace_id}>
        <td>{trace.trace_id}</td>
        <td>{trace.new_records}</td>
        <td>{trace.carry_forward_identical}</td>
        <td>{problem(trace.historical_key_content_mismatch)}</td>
        <td>{problem(trace.reused_records)}</td>
        <td>{problem(trace.missing_previous_records)}</td>
        <td>{trace.indeterminate
          ? <><Badge tone="warn">Indeterminato</Badge> {unknownReasonText(trace.unknown_reason)}</>
          : `Base ${trace.baseline_revision ?? "nessuna"}`}</td>
      </tr>)}</tbody>
    </table>
    {emptyJanuary &&
      <p className="selection-status">Invio vuoto di gennaio: se lo approvi, diventa la baseline iniziale di questo archivio.</p>}
  </>;
}

function inputText(input: InputPreviewDto): string {
  const size = `${BigInt(input.file_size).toLocaleString("it-IT")} byte`;
  return input.reached_eof ? `File scelto: ${size}.` : `File scelto: ${size} (anteprima su un campione).`;
}

/** Outcome and gating of the run. The approvable flag is the core's. */
function RunPanel({ model, onAbandon, onApprove }: { model: HistoryModel; onAbandon: () => void; onApprove: (format: ExportFormat) => void }) {
  // Nothing requested for this run: the export's own proposal (preferredFormat).
  const [format, setFormat] = useState<ExportFormat>("jsonl");
  const run = model.run;
  if (run === null || run.run === null) return <Card className="history-card" aria-labelledby="history-run">
    <h2 id="history-run">Esito della run</h2>
    <p>Nessuna run storica in questa sessione.</p>
  </Card>;
  const outcome = run.outcome;
  const review = model.candidate?.review ?? null;
  const awaiting = run.phase === "awaiting_decision";
  const shown = model.candidate?.candidate != null && model.candidate.state === "awaiting_decision";
  const requested = model.candidate?.state === "approve_requested";
  const decidable = awaiting && shown && !model.pending;
  const settled = run.approval === null ? null : approvalText(run.approval);
  // The job's own end when it left no facts of its own (a specific rejection says more).
  const ended = run.terminal === null || run.rejection !== null || run.approval !== null ? null : terminalText(run.terminal);
  return <Card className="history-card" aria-labelledby="history-run">
    <h2 id="history-run">Esito della run</h2>
    {run.phase === "running" && <><p role="status">Run in corso…</p><progress aria-label="Run storica in corso" /></>}
    {run.rejection && <p role="alert" className="selection-status">{rejectionText(run.rejection)}</p>}
    {ended && <p role={ended.alert ? "alert" : "status"} className="selection-status">{ended.text}</p>}
    {outcome && <>
      <p className="history-verdict">
        {outcome.approvable ? <Badge tone="success">Candidato ammissibile</Badge> : <Badge tone="error">Non approvabile</Badge>}
        <Badge tone={outcome.status === "completed_invalid" ? "error" : outcome.status === "cancelled" ? "warn" : "neutral"}>{STATUS_LABELS[outcome.status]}</Badge>
        <Badge tone={outcome.completeness === "complete" ? "neutral" : "warn"}>{outcome.completeness === "complete" ? "Completa" : "Parziale"}</Badge>
      </p>
      {!outcome.approvable && <ul className="history-facts" aria-label="Perché non è approvabile">
        {blockingFacts(outcome).map(fact => <li key={fact}>{fact}</li>)}
      </ul>}
      <table className="history-table">
        <caption>Tracciati della run</caption>
        <thead><tr><th scope="col">Tracciato</th><th scope="col">Presenza</th><th scope="col">Record</th></tr></thead>
        <tbody>{outcome.traces.map(trace => <tr key={trace.trace_id}>
          <td>{trace.trace_id}</td>
          <td><Badge tone={trace.presence === "present" ? "neutral" : "warn"}>{trace.presence === "present" ? "Presente" : "Assente"}</Badge></td>
          <td>{trace.records ?? "—"}</td>
        </tr>)}</tbody>
      </table>
      {outcome.cross_run && <CrossRunTable crossRun={outcome.cross_run} outcome={outcome} />}
      {outcome.candidate && <>
        <h3>Candidato</h3>
        <dl aria-label="Variazioni del candidato">
          <dt>Inseriti</dt><dd>{outcome.candidate.audit.inserted}</dd>
          <dt>Aggiornati</dt><dd>{outcome.candidate.audit.updated}</dd>
          <dt>Scomparsi</dt><dd>{outcome.candidate.audit.disappeared}</dd>
          <dt>Riattivati</dt><dd>{outcome.candidate.audit.reactivated}</dd>
          <dt>Invariati</dt><dd>{outcome.candidate.audit.unchanged}</dd>
          {outcome.cross_run === null && <><dt>Origini attestate</dt><dd>{outcome.candidate.origins.length}</dd></>}
          {review && <><dt>Revisione</dt><dd>{review.candidate_revision} (base {review.base_generation ?? "nessuna"})</dd></>}
        </dl>
        {outcome.candidate.state === "already_committed" && <p>Questo snapshot è già nell’archivio: nulla da approvare.</p>}
      </>}
    </>}
    {settled && <div className="selection-status" role={settled.alert ? "alert" : "status"}>
      <p>{settled.text}</p>{settled.files && <p>{settled.files}</p>}
    </div>}
    {awaiting && (requested
      ? <><p role="status">Approvazione in corso: Lintra salva report, riepilogo e audit, poi scrive l’archivio.</p>
        <progress aria-label="Approvazione in corso" /></>
      : <>
        <p id="history-approve-note">Approva apre una conferma e la scelta del file. Lintra salva report, riepilogo, diff di audit e riepilogo
          dell’audit; scrive l’archivio solo se tutti e quattro sono salvati.</p>
        <fieldset className="export-formats" disabled={!decidable}>
          <legend>Formato del report</legend>
          {REPORT_FORMATS.map(item => <label key={item.id}>
            <input type="radio" name="history-approve-format" value={item.id} checked={format === item.id} onChange={() => setFormat(item.id)} />
            {item.label}
          </label>)}
        </fieldset>
        <div className="history-actions">
          <Button variant="primary" aria-disabled={!decidable} aria-describedby="history-approve-note"
            onClick={() => { if (decidable) onApprove(format); }}>Approva…</Button>
          <Button aria-disabled={!decidable} onClick={() => { if (decidable) onAbandon(); }}>Abbandona candidato</Button>
        </div>
      </>)}
    {run.decision && settled === null && <p role="status" className="selection-status">{DECISIONS[run.decision]}</p>}
  </Card>;
}

/** Traces Rust found absent and the PROCEED consent for exactly those. */
function OmissionsPanel({ omissions, pending, onConsent }: { omissions: Omissions | null; pending: boolean; onConsent: (confirmation: string) => void }) {
  const [text, setText] = useState("");
  const omission = omissions?.omission ?? null;
  if (omission === null) return null;
  return <Card className="history-card" aria-labelledby="history-omissions">
    <h2 id="history-omissions">Tracciati assenti</h2>
    <p>Rust ha trovato assenti: <strong>{omission.traces.join(", ")}</strong>. Con il consenso la run procede ma resta parziale e non approvabile.</p>
    {omission.consent ? <p role="status"><Badge tone="accent">Consenso registrato</Badge></p> : <>
      <div className="field">
        <label htmlFor="history-proceed">Scrivi PROCEED per confermare</label>
        <input id="history-proceed" type="text" value={text} spellCheck={false} autoComplete="off" onChange={event => setText(event.target.value)} />
      </div>
      <div className="history-actions">
        <Button aria-disabled={pending || text === ""} onClick={() => { if (!pending && text !== "") { onConsent(text); setText(""); } }}>Registra consenso</Button>
      </div>
    </>}
  </Card>;
}

const EMPTY_FORM: AttestForm = { year: "", quarter: "", reference: "", responsible: "", evidence_sha256: "" };

/** Events without a C1 origin, published by the run, and their attestations. */
function OriginsPanel({ origins, pending, onMore, onAttest, onWithdraw }: { origins: OriginsPage | null; pending: boolean;
  onMore: (offset: string) => void; onAttest: (origin: MissingOrigin, form: AttestForm) => void; onWithdraw: (origin: MissingOrigin) => void }) {
  const [selected, setSelected] = useState<string | null>(null);
  const [form, setForm] = useState<AttestForm>(EMPTY_FORM);
  if (origins === null || origins.period === null) return null;
  const chosen = origins.entries.find(entry => entry.origin_ref === selected) ?? null;
  const field = (name: keyof AttestForm, label: string) => <div className="field">
    <label htmlFor={`history-attest-${name}`}>{label}</label>
    <input id={`history-attest-${name}`} type="text" value={form[name]} spellCheck={false} autoComplete="off"
      inputMode={name === "year" || name === "quarter" ? "numeric" : "text"}
      onChange={event => setForm({ ...form, [name]: event.target.value })} />
  </div>;
  const problem = attestProblem(form);
  return <Card className="history-card" aria-labelledby="history-origins">
    <h2 id="history-origins">Eventi senza origine</h2>
    <p>Periodo della run: {origins.period.year} · trimestre {origins.period.quarter}. I valori dell’evento compaiono solo nella conferma nativa.</p>
    {origins.entries.length === 0 ? <p>Nessun evento da attestare.</p> : <table className="history-table">
      <caption>Eventi da {BigInt(origins.offset) + 1n}</caption>
      <thead><tr><th scope="col">Collegamento</th><th scope="col">Tracciato</th><th scope="col">Righe</th><th scope="col">Stato</th><th scope="col"><span className="sr-only">Azioni</span></th></tr></thead>
      <tbody>{origins.entries.map(entry => <tr key={entry.origin_ref}>
        <td>{entry.join_id}</td><td>{entry.trace_id}</td>
        <td>{entry.lines.join(", ")}{BigInt(entry.line_count) > BigInt(entry.lines.length) ? ` (${entry.line_count} in tutto)` : ""}</td>
        <td>{entry.attestation ? <Badge tone="success">Attestato</Badge> : <Badge tone="warn">Da attestare</Badge>}</td>
        <td>{entry.attestation
          ? <Button size="sm" aria-disabled={pending} onClick={() => { if (!pending) onWithdraw(entry); }}>Ritira</Button>
          : <Button size="sm" aria-pressed={entry.origin_ref === selected} onClick={() => { setSelected(entry.origin_ref); setForm(EMPTY_FORM); }}>Attesta</Button>}</td>
      </tr>)}</tbody>
    </table>}
    {origins.has_more && <Button size="sm" aria-disabled={pending} onClick={() => { if (!pending) onMore(origins.next_offset); }}>Eventi successivi</Button>}
    {chosen && !chosen.attestation && <form className="history-attest" aria-label={`Attestazione dell’evento alle righe ${chosen.lines.join(", ")}`}
      onSubmit={event => { event.preventDefault(); if (!pending && problem === null) { onAttest(chosen, form); setSelected(null); } }}>
      <div className="fields">
        {field("year", "Anno d’origine")}
        {field("quarter", "Trimestre d’origine (1–4)")}
        {field("reference", "Riferimento del documento")}
        {field("responsible", "Responsabile")}
        {field("evidence_sha256", "SHA-256 del documento")}
      </div>
      <p id="history-attest-note">{problem ?? "Lintra apre la scelta del documento, ne controlla lo SHA-256 e mostra l’evento in una conferma nativa."}</p>
      <div className="history-actions">
        <Button type="submit" variant="primary" aria-disabled={pending || problem !== null} aria-describedby="history-attest-note">Scegli il documento e attesta</Button>
        <Button type="button" variant="ghost" onClick={() => setSelected(null)}>Annulla</Button>
      </div>
    </form>}
  </Card>;
}

const VALIDATION_MODES = { full: "completa", local_only: "solo locale" } as const;

/** Committed history of the line: revisions with provenance, a revision's
 * diff counts with native export of its rows, record lookup by native key
 * dialog. Everything shown is a DTO Rust returned. */
function ReadPanel({ model, actions }: { model: HistoryModel; actions: HistoryActions }) {
  const [traceId, setTraceId] = useState("");
  const archive = model.archive?.archive?.archive_ref ?? null;
  if (archive === null) return null;
  const problem = readProblem(archive, model.parameters, model.values);
  const blocked = model.pending || problem !== null;
  const history = shownHistory(model);
  const diff = shownDiff(model);
  const running = diff?.phase === "running";
  const counts = diff?.counts ?? null;
  const traces = model.traces ?? [];
  const chosenTrace = traces.some(t => t.trace_id === traceId) ? traceId : traces[0]?.trace_id ?? "";
  return <Card className="history-card" aria-labelledby="history-reads">
    <h2 id="history-reads">Consultazione dello storico</h2>
    <p>Revisioni approvate dell’archivio verificato per i valori del namespace. Qui arrivano provenienza e conteggi; le righe del diff si salvano con il dialogo di sistema.</p>
    <div className="history-actions">
      <Button aria-disabled={blocked} aria-describedby="history-reads-note" onClick={() => { if (!blocked) actions.readHistory(); }}>
        {history ? "Aggiorna lo storico" : "Leggi lo storico"}</Button>
      <p id="history-reads-note" className="sample-note">{problem ?? "Rust lega i valori allo storico e verifica l’archivio a ogni lettura."}</p>
    </div>
    {model.readNote && <p className="selection-status" role={model.readNote.alert ? "alert" : "status"}>{model.readNote.text}</p>}
    {history && (history.snapshots.length === 0 ? <p role="status">Nessuna revisione approvata in questo namespace.</p> : <table className="history-table">
      <caption>Revisioni 1–{history.snapshots.length} (ultima: {history.generation})</caption>
      <thead><tr><th scope="col">Revisione</th><th scope="col">Invio</th><th scope="col">Inizio validazione</th><th scope="col">Esito</th>
        <th scope="col">Tracciati</th><th scope="col"><span className="sr-only">Azioni</span></th></tr></thead>
      <tbody>{history.snapshots.map(revision => <tr key={revision.revision}>
        <td>{revision.revision}</td>
        <td>{revision.submission_id}</td>
        <td><time dateTime={revision.created_at}>{dateText(revision.created_at)}</time></td>
        <td>{STATUS_LABELS[revision.validation_status]} · {VALIDATION_MODES[revision.validation_mode]}{revision.proceed_consent ? " · con PROCEED" : ""}</td>
        <td>{revision.traces.map(t => t.presence === "present" ? `${t.trace_id}: ${BigInt(t.record_count ?? "0").toLocaleString("it-IT")}` : `${t.trace_id}: assente`).join(", ")}</td>
        <td><Button size="sm" aria-disabled={model.pending || running} aria-label={`Diff della revisione ${revision.revision}`}
          aria-pressed={diff?.revision === revision.revision}
          onClick={() => { if (!model.pending && !running) actions.diff(revision.revision); }}>Diff</Button></td>
      </tr>)}</tbody>
    </table>)}
    {history?.next && <Button size="sm" aria-disabled={model.pending} onClick={() => { if (!model.pending) actions.moreHistory(); }}>Revisioni successive</Button>}

    {diff && <section aria-labelledby="history-diff">
      <h3 id="history-diff">Diff della revisione {diff.revision}</h3>
      {running && <><p role="status">Calcolo del diff in corso…</p><progress aria-label={`Diff della revisione ${diff.revision} in corso`} />
        <div className="history-actions"><Button size="sm" aria-disabled={model.pending} onClick={() => { if (!model.pending) actions.cancelDiff(); }}>Annulla</Button></div></>}
      {diff.phase === "cancelled" && <p role="status">Calcolo annullato.</p>}
      {diff.phase === "failed" && diff.reason && <p role="alert" className="selection-status">{rejectionText(diff.reason)}</p>}
      {counts && <dl className="selection-summary" aria-label={`Conteggi del diff della revisione ${diff?.revision}`}>
        {(Object.keys(DIFF_LABELS) as (keyof typeof DIFF_LABELS)[]).map(key => <Fragment key={key}>
          <dt>{DIFF_LABELS[key]}</dt><dd>{BigInt(counts[key]).toLocaleString("it-IT")}</dd></Fragment>)}
      </dl>}
      {diff.traces && <p>{diff.traces.map(t => `Tracciato ${t.trace_id}: ${t.presence === "present" ? "presente" : "assente"}, `
        + (t.baseline_revision === null ? "nessuna base precedente" : `base alla revisione ${t.baseline_revision}`)).join("; ")}.</p>}
      {diff.phase === "ready" && <div className="history-actions">
        <Button aria-disabled={model.pending} onClick={() => { if (!model.pending) actions.exportDiff(); }}>Esporta righe…</Button>
      </div>}
    </section>}

    {history && traces.length > 0 && <section aria-labelledby="history-record">
      <h3 id="history-record">Cerca un record</h3>
      <div className="fields">
        <div className="field">
          <label htmlFor="history-record-trace">Tracciato</label>
          <select id="history-record-trace" value={chosenTrace} disabled={model.pending} onChange={event => setTraceId(event.target.value)}>
            {traces.map(t => <option key={t.trace_id} value={t.trace_id}>{t.trace_id}</option>)}
          </select>
        </div>
      </div>
      <div className="history-actions">
        <Button aria-disabled={blocked || chosenTrace === ""} aria-describedby="history-record-note"
          onClick={() => { if (!blocked && chosenTrace !== "") actions.findRecord(chosenTrace); }}>Cerca record…</Button>
        <p id="history-record-note" className="sample-note">I valori della chiave si scrivono nel dialogo di sistema e restano in Rust.</p>
      </div>
    </section>}
  </Card>;
}
