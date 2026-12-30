// Texts and display rules of the «Storico» section (U-CAD-05). Pure
// functions over the DTOs Rust returned: nothing here decides admissibility.
// `approvable` is the core's verdict (only a Preview is a candidate); the
// reasons listed next to a non-approvable outcome only restate facts Rust
// reported, so the operator sees why without React inventing a rule.
import type { FlowArchiveState, HistoryApproval, HistoryArchiveState, HistoryApprovalDisposition, HistoryDecision, HistoryDiffExport, HistoryOutcome, HistoryRecordLookup, HistoryRunState, ReferencePolicy, RunOutcome } from "./ipc";

/** Rejections of key, archive, namespace, start, run and attestation, in Italian. */
const REJECTIONS: Record<string, string> = {
  key_id_invalid: "Il Key ID non è valido.",
  key_source_invalid: "Il file scelto non è un file di chiave valido.",
  key_unavailable: "Il file della chiave non è leggibile.",
  key_unsafe: "Il file della chiave ha permessi troppo aperti.",
  key_changed: "Il file della chiave è cambiato durante la lettura.",
  key_length: "La chiave non ha la lunghezza richiesta.",
  key_is_input: "Il file scelto è già un input dell’analisi.",
  archive_missing: "L’archivio non esiste.",
  archive_unrecognized: "La cartella scelta non è un archivio Lintra.",
  archive_corrupt: "L’archivio è danneggiato.",
  archive_unsafe: "L’archivio non è in una posizione sicura.",
  archive_filesystem: "Il file system dell’archivio non è supportato.",
  archive_version: "La versione dell’archivio non è supportata.",
  archive_upgrade_required: "L’archivio va aggiornato prima dell’uso.",
  archive_busy: "L’archivio è in uso da un altro processo.",
  archive_unavailable: "L’archivio non è raggiungibile.",
  key_mismatch: "La chiave non corrisponde all’archivio.",
  protection_incompatible: "La protezione dell’archivio non è compatibile.",
  key_inside_archive: "La chiave non può stare dentro la cartella dell’archivio.",
  archive_exists: "Nella cartella dati dell’account c’è già un archivio con questo nome: scegline un altro o aprilo con «Scegli l’archivio».",
  backup_exists: "Esiste già un backup con questo nome: riprova tra qualche secondo.",
  backup_unverified: "Il backup non corrisponde all’archivio ed è stato rimosso; l’archivio non è cambiato. Riprova quando nessun altro programma lo sta usando.",
  backup_left: "Il backup non è riuscito e la sua copia non si è potuta rimuovere: è rimasta nella cartella dei backup, non è verificata e non va usata. L’archivio non è cambiato.",
  restore_exists: "Esiste già un archivio ripristinato con questo nome: riprova tra qualche secondo.",
  restore_unverified: "La copia ripristinata non corrisponde al backup ed è stata rimossa; il backup non è cambiato.",
  restore_left: "Il ripristino non è riuscito e la sua copia non si è potuta rimuovere: è rimasta fra gli archivi, non è verificata e non va usata. Il backup non è cambiato.",
  invalid_request: "I valori del namespace non sono validi per lo schema.",
  not_historical: "Lo schema scelto non ha un profilo storico.",
  invalid_binding: "I valori non corrispondono al namespace dello schema.",
  consent_required: "Mancano dei tracciati: registra il consenso PROCEED per quei tracciati, poi avvia di nuovo.",
  traces_required: "Questo profilo richiede un file per ogni tracciato: scegli i file mancanti, poi avvia di nuovo.",
  generation_conflict: "L’archivio è cambiato durante la run: la base letta non è più quella attuale.",
  submission_already_approved: "L’ID di presentazione appartiene già a uno snapshot approvato: per una nuova presentazione usa un nuovo ID.",
  period_after_run: "L’origine indicata è successiva al periodo della run.",
  document_is_key: "Il documento scelto è il file della chiave.",
  document_unavailable: "Il documento non è un file leggibile.",
  document_empty: "Il documento è vuoto.",
  document_too_large: "Il documento supera 64 MiB.",
  evidence_mismatch: "Lo SHA-256 del documento non è quello dichiarato.",
  confirmation_mismatch: "Il testo di conferma non è PROCEED.",
  // Reads of the committed history (U-CAD-07).
  history_changed: "L’archivio è cambiato durante la lettura: ripeti la richiesta.",
  history_inconsistent: "Lo storico dell’archivio non è coerente: la lettura è stata interrotta.",
  no_comparable_baseline: "Per questa revisione non c’è una base confrontabile.",
  schema_incompatible: "La revisione usa una versione dello schema non confrontabile con quella scelta.",
  revision_unknown: "La revisione non esiste in questo namespace.",
  technical_failure: "Errore tecnico durante la lettura dello storico.",
  not_declared: "Il tracciato non dichiara una chiave di record nello storico.",
  // The flow's archive of the account (M-FLUSSI-02, D-09, D-10).
  key_missing: "Nessuna chiave dello storico caricata: sceglila una volta in Storico, Lintra la ricorda per il tuo account.",
  key_reload_failed: "La chiave ricordata per il tuo account non si è potuta caricare: sceglila di nuovo.",
  settings_unsaved: "La scelta vale per questa sessione: Lintra non è riuscito a ricordarla per il tuo account.",
  account_unavailable: "La cartella dati del tuo account non è disponibile.",
  archive_other_flow: "L’archivio scelto contiene revisioni di un altro flusso o di un altro formato del tracciato: non è stato importato.",
  import_declined: "Import annullato: l’archivio del flusso non è cambiato.",
  import_interrupted: "Un import si è interrotto e l’archivio precedente del flusso non si è potuto rimettere al suo posto. È conservato nella cartella «storico» "
    + "come «sostituito»: chiudi gli altri programmi che lo usano e riprova. Finché non torna, Lintra non usa né crea un altro archivio per il flusso.",
  import_undone: "Un import si era interrotto: Lintra ha rimesso al suo posto l’archivio precedente. "
    + "La copia che stava importando è conservata nella cartella «storico», con «importato» nel nome: per usarla selezionala, o ripeti l’import.",
  import_left: "L’archivio importato non è stato messo in uso e la sua copia non è stata rimossa, perché un altro programma l’ha modificata o la sta usando. "
    + "È conservata nella cartella «storico», con «importato» nel nome.",
  destination_not_allowed: "I file di approvazione non si possono salvare nella cartella dati del tuo account: lo storico non è stato aggiornato.",
  destination_not_local: "La cartella dati del tuo account non risulta locale: lo storico non è stato aggiornato.",
};

/** The flow's archive as the operator sees it (D-09): the active archive,
 * or why there is none. Never a path. */
export function activeArchiveText(state: FlowArchiveState | null): string {
  if (state === null) return "Lettura dell’archivio storico del flusso…";
  if (state.active !== null) {
    return `Archivio storico attivo: ${state.active.name}${state.active.default ? " (predefinito del flusso)" : " (scelto)"}, chiave «${state.state.key?.key_id}».`;
  }
  if (state.state.rejection === "archive_missing") {
    return "Il flusso non ha ancora un archivio storico: crealo o importalo in Storico. Lintra non avvia mai uno storico vuoto da solo.";
  }
  return rejectionText(state.state.rejection ?? "archive_unavailable");
}

/** Outcome of a flow-archive operation next to the archive in use, two facts
 * that may differ (T-UR-121): a refusal is said also when another archive
 * stays active, and an import that Rust could not reopen or remember is never
 * told as a plain success. */
export function flowArchiveText(flow: FlowArchiveState): { text: string; alert: boolean } | null {
  const { imported, active, state: { rejection } } = flow;
  if (imported === null) {
    return rejection === null ? null : { text: active === null ? activeArchiveText(flow) : rejectionText(rejection), alert: true };
  }
  const more = BigInt(imported.line_count) - BigInt(imported.lines.length);
  const lines = imported.lines.map(line => `${line.organization}: ${line.revisions} revisioni, ${line.records} record`);
  if (more > 0n) lines.push(`e altre ${more} organizzazioni o linee`);
  const text = `Archivio importato${active === null ? ", ma non attivo" : " ed attivo"}: ${lines.length === 0 ? "nessuna revisione" : lines.join("; ")}.`
    + (imported.organizations_differ ? " Le organizzazioni sono diverse da quelle dell’archivio sostituito." : "")
    + (imported.replaced !== null ? ` L’archivio precedente è conservato come «${imported.replaced}».` : "")
    + (rejection !== null ? ` ${rejectionText(rejection)}` : "");
  return { text, alert: active === null || rejection !== null };
}

/** The archive Storico reads, as the operator sees it (D-09, Codex R2-01 of
 * M-FLUSSI-05): the flow's archive only while Rust holds that very archive,
 * otherwise the one held from «Chiave e archivio», by the folder name Rust
 * sends (M-FLUSSI-07), or as «quello scelto» when the name is not plain. */
export function archiveInUseText(archive: HistoryArchiveState | null, flow: FlowArchiveState | null): string {
  const held = archive?.archive ?? null;
  if (flow !== null && (flow.state.archive?.archive_ref ?? null) === (held?.archive_ref ?? null)) return activeArchiveText(flow);
  if (held === null) return "Nessun archivio storico in uso: crea, seleziona o importa l’archivio del flusso.";
  const key = archive?.key?.key_id;
  return held.name !== null
    ? `Archivio storico in uso: «${held.name}» (da «Chiave e archivio»), chiave «${key}». Per l’archivio del flusso, selezionalo qui sotto.`
    : `Archivio storico in uso: quello scelto in «Chiave e archivio», chiave «${key}». Per l’archivio del flusso, selezionalo qui sotto.`;
}

/** A historical run, or the decision it waits for, holds the one slot Rust
 * has: Analisi says so and where to end it (T-UR-131). */
export function slotHeldText(run: HistoryRunState | null): { note: string; detail: string } | null {
  if (run?.phase === "running") return { note: "Run dello storico in corso.",
    detail: "È in corso una run dello storico. Attendi che finisca o interrompila in Storico: poi puoi avviare questa analisi, la selezione resta com’è." };
  if (run?.phase === "awaiting_decision") return { note: "Run dello storico in attesa di una decisione.",
    detail: "Una run dello storico attende la tua decisione. Approva o abbandona il candidato in Storico: poi puoi avviare questa analisi, la selezione resta com’è." };
  return null;
}

/** What happened to the history after a Full run from Analisi (author,
 * 16/12): committed by itself, or why nothing was written. After an uncertain
 * write the title says what the read-only check found, and the files already
 * saved are always named (HISTORY.md, D-15). */
export function commitText(run: HistoryRunState): { title: string; detail: string } | null {
  if (run.run === null || run.phase !== "finished") return null;
  if (run.approval?.outcome === "committed" && run.approval.revision !== null) {
    return { title: `Storico aggiornato: revisione ${run.approval.revision}`,
      detail: "Report, riepilogo e audit dell’approvazione sono nella cartella dati del tuo account (storico/approvazioni)." };
  }
  if (run.rejection !== null) return { title: "Storico non aggiornato", detail: rejectionText(run.rejection) };
  if (run.approval !== null) {
    const { text, files } = approvalText(run.approval);
    const title = run.approval.resolution === "published" ? `Storico aggiornato: revisione ${run.approval.revision}`
      : run.approval.resolution === "unavailable" ? "Esito dello storico incerto" : "Storico non aggiornato";
    return { title, detail: files === null ? text : `${text} ${files}` };
  }
  if (run.outcome !== null && !run.outcome.approvable) {
    const facts = blockingFacts(run.outcome);
    return { title: "Storico non aggiornato", detail: facts.length > 0 ? facts.join(" ") : "La run non è approvabile." };
  }
  return { title: "Storico non aggiornato", detail: "La run non è stata completata." };
}
export function rejectionText(code: string): string {
  return REJECTIONS[code] ?? "Richiesta rifiutata dal servizio.";
}

export const POLICIES: readonly { id: ReferencePolicy; label: string; note: string }[] = [
  { id: "strict", label: "Rigorosa", note: "Senza tutte le evidenze di riferimento la run si ferma con un errore tecnico." },
  { id: "continue_with_available_evidence", label: "Continua con le evidenze disponibili",
    note: "La run prosegue; con evidenze incomplete resta parziale e il candidato non è approvabile." },
];

/** A run that still owns the validation slot (or a decision of the operator). */
export function runActive(state: HistoryRunState | null): boolean {
  return state !== null && state.run !== null && state.phase !== "finished";
}

// eslint-disable-next-line no-control-regex
const CONTROL = /[\u0000-\u001f\u007f-\u009f]/;
const bytes = (text: string) => new TextEncoder().encode(text).length;

/** Wire syntax of a Key ID or submission ID (1..128 UTF-8 bytes, no control
 * character), checked before sending so a typo gets a message next to the
 * field instead of a refused request. */
export function identifierProblem(text: string, name: string): string | null {
  if (text === "") return `Indica ${name}.`;
  return bytes(text) > 128 || CONTROL.test(text) ? `${name.charAt(0).toUpperCase()}${name.slice(1)} supera 128 byte o contiene caratteri di controllo.` : null;
}

/** Declared origin data in the syntax of the wire: year 1–9999, quarter 1–4,
 * reference and responsible 1..256 bytes, SHA-256 as 64 lowercase hex. */
export function attestProblem(form: { year: string; quarter: string; reference: string; responsible: string; evidence_sha256: string }): string | null {
  const within = (text: string, max: number) => /^[0-9]{1,4}$/.test(text) && Number(text) >= 1 && Number(text) <= max;
  if (!within(form.year, 9999)) return "L’anno d’origine va da 1 a 9999.";
  if (!within(form.quarter, 4)) return "Il trimestre d’origine va da 1 a 4.";
  for (const [text, name] of [[form.reference, "Il riferimento"], [form.responsible, "Il responsabile"]] as const) {
    if (text.trim() === "" || bytes(text) > 256 || CONTROL.test(text)) return `${name} va indicato, fino a 256 byte e senza caratteri di controllo.`;
  }
  return /^[0-9a-f]{64}$/.test(form.evidence_sha256) ? null : "Lo SHA-256 sono 64 cifre esadecimali minuscole.";
}

/** Facts that keep an outcome from being a candidate, as Rust reported them. */
export function blockingFacts(outcome: HistoryOutcome): string[] {
  const facts: string[] = [];
  if (outcome.status === "completed_invalid") facts.push("La validazione ha trovato violazioni.");
  if (outcome.status === "cancelled") facts.push("La run è stata interrotta.");
  if (outcome.truncated) facts.push("È stato raggiunto il limite operativo delle diagnostiche.");
  if (outcome.completeness === "partial") facts.push("La run è parziale.");
  const absent = outcome.traces.filter(trace => trace.presence === "absent").map(trace => trace.trace_id);
  if (absent.length > 0) facts.push(`Tracciati assenti: ${absent.join(", ")}.`);
  if (outcome.non_definitive) facts.push("Alcuni esiti non sono definitivi.");
  if (outcome.unknown_evaluations !== "0") facts.push(`Valutazioni Unknown: ${outcome.unknown_evaluations}.`);
  if (outcome.skipped_evaluations !== "0") facts.push(`Valutazioni saltate: ${outcome.skipped_evaluations}.`);
  if (outcome.reference_completeness === "partial") facts.push("Le evidenze di riferimento sono incomplete.");
  if (outcome.missing_origins !== "0") facts.push(`Eventi senza origine: ${outcome.missing_origins}.`);
  for (const trace of outcome.cross_run?.traces ?? []) {
    const where = `Tracciato ${trace.trace_id}`;
    if (trace.historical_key_content_mismatch !== "0") facts.push(`${where}: record già approvati con contenuto diverso: ${trace.historical_key_content_mismatch}.`);
    if (trace.reused_records !== "0") facts.push(`${where}: chiavi già inviate riusate: ${trace.reused_records}.`);
    if (trace.missing_previous_records !== "0") facts.push(`${where}: record approvati mancanti nella ricopertura: ${trace.missing_previous_records}.`);
    if (trace.indeterminate) facts.push(`${where}: confronto con lo storico indeterminato (${unknownReasonText(trace.unknown_reason)}).`);
  }
  // The verdict is the core's even when no listed fact explains it.
  return facts.length > 0 ? facts : ["Il core non ha prodotto un candidato per questa run."];
}

/** Causes of an indeterminate cross-run comparison (U-NORM-04), as the core names them. */
const UNKNOWN_REASONS: Record<string, string> = {
  missing_initial_baseline: "manca la baseline iniziale approvata: approva prima un invio vuoto di gennaio",
  missing_initial_approved_baseline: "manca la baseline iniziale approvata: approva prima un invio vuoto di gennaio",
  missing_period_baseline: "manca una baseline approvata per il periodo",
  unapproved_history: "lo storico contiene sessioni non approvate",
  unqualified_legacy_period: "lo storico contiene un periodo precedente non qualificato",
  incompatible_history_definition: "lo storico usa una definizione non compatibile",
  submission_precedes_approved_history: "l’invio precede lo storico già approvato",
  unqualified_identity_origin: "l’origine di una chiave nello storico non è qualificata",
  incompatible_content_fingerprint: "l’impronta del contenuto nello storico non è compatibile",
  incomplete_current_trace: "il tracciato di questo invio non è stato letto per intero",
};
export function unknownReasonText(reason: string | null): string {
  return reason === null ? "causa non indicata" : UNKNOWN_REASONS[reason] ?? `causa «${reason}»`;
}

export const DECISIONS: Record<HistoryDecision, string> = {
  abandoned: "Candidato abbandonato: l’archivio non è stato modificato.",
  cancelled: "Run chiusa senza decisione: l’archivio non è stato modificato.",
  approved: "Candidato approvato.",
  not_approved: "Candidato non approvato: l’archivio non è stato modificato.",
  outcome_unknown: "Esito della scrittura incerto: verifica l’archivio prima di procedere.",
};

/** Answer of `history_candidate_approve` when nothing was requested. */
export const APPROVAL_DISPOSITIONS: Record<Exclude<HistoryApprovalDisposition, "requested">, string> = {
  native_confirmation_declined: "Approvazione non confermata: nulla è stato scritto.",
  native_selection_cancelled: "Scelta della destinazione annullata: nulla è stato scritto.",
  destination_not_allowed: "Destinazione non ammessa: i file non possono stare nell’archivio, sopra un input o la chiave, "
    + "né sostituire una cartella o un collegamento. Nulla è stato scritto.",
};

const ROLE_LABELS = { report: "report", summary: "riepilogo", audit: "diff di audit", audit_summary: "riepilogo dell’audit" } as const;

/** What the last approval attempt did, restating Rust's settled outcome:
 * no rollback is claimed and an ambiguous commit is never called a success
 * or a failure beyond what the read-only reconciliation found. */
export function approvalText(approval: HistoryApproval): { text: string; alert: boolean; files: string | null } {
  const roles = approval.files?.published_roles ?? null;
  const files = roles === null ? null : roles.length === 0 ? "Nessun file dell’approvazione è stato salvato."
    : `File salvati: ${roles.map(role => ROLE_LABELS[role]).join(", ")}.`;
  const unknown = "Esito della scrittura incerto";
  const text = (() => {
    switch (approval.outcome) {
      case "committed": return `Candidato approvato: l’archivio è alla revisione ${approval.revision}.`;
      case "cancelled": return "Approvazione annullata prima della scrittura: l’archivio non è stato modificato.";
      case "publication_failed": return "Non tutti i file dell’approvazione sono stati salvati: l’archivio non è stato modificato.";
      case "generation_conflict": return "L’archivio è cambiato dopo la revisione: il candidato non è stato scritto. Avvia una nuova run sulla base attuale.";
      case "technical_failure": return "Approvazione non riuscita per un errore tecnico: il candidato non è stato scritto.";
      case "destination_not_allowed": case "destination_not_local": return REJECTIONS[approval.outcome] ?? "Lo storico non è stato aggiornato.";
      case "commit_outcome_unknown": switch (approval.resolution) {
        case "published": return `${unknown}; la verifica in sola lettura ha trovato il candidato nell’archivio alla revisione ${approval.revision}.`;
        case "not_published": return `${unknown}; la verifica in sola lettura non ha trovato il candidato nell’archivio. `
          + "Nessun nuovo tentativo automatico: per approvarlo serve una nuova decisione, con nuova conferma e nuova destinazione.";
        case "conflicting_submission": return `${unknown}; nell’archivio c’è un’altra presentazione con lo stesso ID. Nessun nuovo tentativo: verifica l’archivio.`;
        default: return `${unknown} e verifica non riuscita: l’archivio potrebbe contenere il candidato. Nessun nuovo tentativo: verifica l’archivio.`;
      }
    }
  })();
  return { text, alert: approval.outcome !== "committed" && approval.resolution !== "published", files };
}

/** The job's terminal when it is not a finished evaluation: technical failure,
 * a run that never reached the evaluation or was stopped in it. Never a result or a candidate. */
export function terminalText(terminal: RunOutcome): { text: string; alert: boolean } | null {
  if (terminal.kind === "technical_failure") return { alert: true, text: "La run si è fermata per un errore tecnico: "
    + "nessun esito e nessun candidato. Con la politica «Rigorosa» succede anche quando le evidenze di riferimento non sono complete. "
    + "Il report precedente, se c’è, resta in Risultati." };
  if (terminal.kind === "not_started") return { alert: false, text: "Run annullata prima della valutazione: nessun esito e nessun candidato." };
  if (terminal.status === "cancelled") return { alert: false, text: "Run interrotta durante la valutazione: nessun report e nessun candidato." };
  return null;
}

export const STATUS_LABELS: Record<HistoryOutcome["status"], string> = {
  completed_valid: "Nessuna violazione",
  completed_invalid: "Violazioni trovate",
  cancelled: "Interrotta",
};

// Reads of the committed history (U-CAD-07).
const DATE = new Intl.DateTimeFormat("it-IT", { dateStyle: "short", timeStyle: "short" });
/** A core timestamp for the operator, in the local time zone. */
export function dateText(timestamp: string): string {
  return DATE.format(new Date(timestamp));
}

export const DIFF_LABELS = { inserted: "Inseriti", updated: "Aggiornati", disappeared: "Scomparsi", reactivated: "Riattivati", unchanged: "Invariati" } as const;

const COMPONENT_PROBLEMS: Record<Extract<HistoryRecordLookup, { disposition: "invalid" }>["reason"], (field: string) => string> = {
  component_too_long: field => `Il valore del campo ${field} è più lungo del campo.`,
  component_missing: field => `Il campo ${field} è vuoto o ha il valore di dato mancante: non può far parte di una chiave.`,
  component_not_ascii: field => `Il campo ${field} contiene caratteri non ASCII: scrivilo come nel file, con soli caratteri ASCII stampabili.`,
};

/** What a record lookup found, restating Rust's answer. Absence holds for
 * this archive and namespace only, never beyond them. */
export function recordText(lookup: HistoryRecordLookup): { text: string; alert: boolean } {
  switch (lookup.disposition) {
    case "found": {
      const o = lookup.occurrence;
      const where = `invio «${o.submission_id}» del ${dateText(o.created_at)}`;
      return { alert: false, text: o.current ? `Record presente nell’ultima revisione, la ${o.revision} (${where}).`
        : `Ultima presenza nella revisione ${o.revision} (${where}); non compare nelle revisioni successive, fino alla ${lookup.generation}.` };
    }
    case "not_found": return { alert: false, text: "Nessun record con questa chiave nello storico di questo archivio e namespace." };
    case "cancelled": return { alert: false, text: "Ricerca annullata." };
    case "invalid": return { alert: true, text: COMPONENT_PROBLEMS[lookup.reason](lookup.field_id) };
    case "rejected": return { alert: true, text: rejectionText(lookup.reason) };
  }
}

const DIFF_EXPORT_REASONS: Record<NonNullable<HistoryDiffExport["reason"]>, string> = {
  native_selection_cancelled: "Scelta della destinazione annullata: nulla è stato scritto.",
  native_confirmation_declined: "Esportazione non confermata: nulla è stato scritto.",
  destination_not_allowed: "Destinazione non ammessa: i file non possono stare nell’archivio, sopra un input, la chiave o un documento attestato. Nulla è stato scritto.",
};
/** What an export of the diff rows did; files already renamed are named. */
export function diffExportText(answer: HistoryDiffExport): { text: string; alert: boolean } {
  if (answer.reason !== null) return { text: DIFF_EXPORT_REASONS[answer.reason], alert: answer.reason === "destination_not_allowed" };
  const roles = answer.export?.published_roles ?? [];
  if (answer.disposition === "published") return { text: "Righe del diff e riepilogo salvati.", alert: false };
  return { alert: true, text: roles.length === 0 ? "Esportazione non riuscita: nessun file è stato salvato."
    : `Esportazione non completa: salvato solo ${roles.map(role => ROLE_LABELS[role]).join(", ")}.` };
}
