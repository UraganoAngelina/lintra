// Texts and display rules of the «Storico» section (U-CAD-05). Pure
// functions over the DTOs Rust returned: nothing here decides admissibility.
// `approvable` is the core's verdict (only a Preview is a candidate); the
// reasons listed next to a non-approvable outcome only restate facts Rust
// reported, so the operator sees why without React inventing a rule.
import type { HistoryDecision, HistoryOutcome, HistoryRunState, ReferencePolicy, RunOutcome } from "./ipc";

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
  invalid_request: "I valori del namespace non sono validi per lo schema.",
  not_historical: "Lo schema scelto non ha un profilo storico.",
  invalid_binding: "I valori non corrispondono al namespace dello schema.",
  consent_required: "Mancano dei tracciati: registra il consenso PROCEED per quei tracciati, poi avvia di nuovo.",
  generation_conflict: "L’archivio è cambiato durante la run: la base letta non è più quella attuale.",
  period_after_run: "L’origine indicata è successiva al periodo della run.",
  document_is_key: "Il documento scelto è il file della chiave.",
  document_unavailable: "Il documento non è un file leggibile.",
  document_empty: "Il documento è vuoto.",
  document_too_large: "Il documento supera 64 MiB.",
  evidence_mismatch: "Lo SHA-256 del documento non è quello dichiarato.",
  confirmation_mismatch: "Il testo di conferma non è PROCEED.",
};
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
  // The verdict is the core's even when no listed fact explains it.
  return facts.length > 0 ? facts : ["Il core non ha prodotto un candidato per questa run."];
}

export const DECISIONS: Record<HistoryDecision, string> = {
  abandoned: "Candidato abbandonato: l’archivio non è stato modificato.",
  cancelled: "Run chiusa senza decisione: l’archivio non è stato modificato.",
  approval_unavailable: "Approvazione non disponibile in questa versione: il candidato è stato chiuso senza scrivere.",
};

/** The job's terminal when it is not an evaluation: technical failure or a
 * run that never reached the evaluation. Never a result or a candidate. */
export function terminalText(terminal: RunOutcome): { text: string; alert: boolean } | null {
  if (terminal.kind === "technical_failure") return { alert: true, text: "La run si è fermata per un errore tecnico: "
    + "nessun esito e nessun candidato. Con la politica «Rigorosa» succede anche quando le evidenze di riferimento non sono complete. "
    + "Il report precedente, se c’è, resta in Risultati." };
  if (terminal.kind === "not_started") return { alert: false, text: "Run annullata prima della valutazione: nessun esito e nessun candidato." };
  return null;
}

export const STATUS_LABELS: Record<HistoryOutcome["status"], string> = {
  completed_valid: "Nessuna violazione",
  completed_invalid: "Violazioni trovate",
  cancelled: "Interrotta",
};
