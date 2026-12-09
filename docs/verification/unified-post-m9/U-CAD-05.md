# U-CAD-05 — Preview e gating Unknown/Partial

Data 9 dicembre 2026. Stato: **IN_REVIEW** (in attesa della review Codex).
Gate G-CADUI2 NOT_VERIFIED: si chiude con U-CAD-06. Prerequisito U-CAD-04
DONE (chiusura `6694893`). Branch `work/U-CAD-05` da `integration`
`6694893`, worktree `/home/alberto/Desktop/LINTRA/lintra-u-cad-05`.

Acceptance (prompt): «Candidate mostrato esattamente, non approvabile se
inammissibile».

Fonti:
- prompt `PROMPT_ATOMICI/INTEGRAZIONE_39/U-CAD-05.md`; `MASTER_PLAN_UNIFICATO.md`
  riga U-CAD-05;
- [U-CAD-01](U-CAD-01.md) (D-3: la preview vive nel worker che possiede il
  repository; il JS non vede record né valori di correlazione);
- [U-CAD-02](U-CAD-02.md) (slot del candidato e DTO), [U-CAD-03](U-CAD-03.md)
  (chiave, archivio, binding del namespace), [U-CAD-04](U-CAD-04.md) (origini,
  omissioni, PROCEED);
- [HISTORY.md](../../migration/ipc-v1/HISTORY.md);
- codice: `HistoricalValidationService::validate_snapshot_with_missing_origins`,
  `HistoricalValidationOutcome::{ValidationOnly, Preview}`,
  `HistoricalValidationPreview` (`review`, `state`, `cancel`, `audit`,
  `history_origins`), `DatasetPreparationPolicy`, `Jobs` del desktop, il
  ciclo della CLI `validate-history` (ricevuta del sommario di audit).

## Decisioni dell'autore (9 dicembre 2026)

Le specifiche non dicevano come la GUI sceglie gli input di una run storica
(uno schema CAD non diventa mai un piano), quale politica usare per i dati
di riferimento e se la GUI dovesse già approvare. Le domande sono state
poste all'autore, che ha deciso:
1. **Nessuna approvazione fino a U-CAD-06.** La GUI non ha un pulsante
   Approva; offre solo l'abbandono. Il worker non scrive mai nell'archivio:
   una richiesta di approvazione (possibile solo dall'IPC di U-CAD-02)
   chiude il candidato con `approval_unavailable`.
2. **Percorso storico separato per gli input.** Operazioni IPC additive;
   piano e `configuration_select` restano invariati.
3. **Politica dei dati di riferimento scelta a ogni run**: `strict` o
   `continue_with_available_evidence`, senza default.
4. **Sezione «Storico» completa** nella barra laterale: chiave e archivio,
   schema e namespace, input, avvio e avanzamento, preview con gating,
   origini e consenso PROCEED.

## Cosa è stato fatto

**Core** (una sola aggiunta, nessun cambio di semantica)
- `ResolvedHistoricalSchema::schema()` (`src/schema/registry.rs`): getter
  in sola lettura dello schema compilato già risolto. Serve al report della
  run (`run_to_report` controlla chiave e hash dello schema come la
  validazione ordinaria); prima lo schema era raggiungibile solo dentro il
  core.

**Backend desktop**
- `history/run.rs` (nuovo): richieste e DTO delle quattro operazioni, input
  per traccia (`Inputs`), stato della run (`Current`), lancio del worker
  (`Launch::work`), mappatura dell'esito (`outcome_dto`) e attesa della
  decisione (`decision`). Il worker:
  - esegue `validate_snapshot_with_missing_origins` sul repository
    dell'archivio verificato, che possiede per tutta la vita della preview;
  - verifica la ricevuta del sommario di audit come la CLI;
  - a run conclusa pubblica gli eventi senza origine e le tracce assenti
    per la run successiva (U-CAD-04);
  - per una `Preview` pubblica il candidato nello slot di U-CAD-02 e attende
    la decisione ogni 50 ms. Abbandono, annullamento del job e chiusura
    dell'app cancellano la preview.
- `jobs.rs`: il corpo del worker ordinario diventa una `Work` passata a
  `Jobs::spawn`, così la run storica usa lo stesso slot, progresso,
  annullamento, ack e report. `run_to_report` raccoglie spool, sink JSONL e
  pubblicazione del report, prima dentro `execute_in`. Il comportamento della
  validazione ordinaria è invariato (test esistenti verdi).
- `history/preflight.rs`: `bind` lega i valori al namespace come
  `history_namespace_check` e restituisce repository, parametri e preflight
  per la run; l'archivio è ora condiviso (`Arc`) fra preflight e worker.
- `configuration.rs`: `start_history_run` (ordine dei controlli in
  HISTORY.md), chiave e archivio bloccati (`IPC_BUSY`) con una run attiva,
  input della run inclusi nell'esclusione dei file chiave; `state.rs` instrada
  le quattro operazioni; fuzz IPC con quattro nuovi seed (48 operazioni).

**Client e GUI**
- `ipc.ts`: client e decoder stretti. Il decoder rifiuta un `approvable` che
  non concorda con `candidate`, una decisione senza candidato o prima della
  fine, un `awaiting_decision` senza candidato, campi in più.
- `History.tsx` e `historical.ts` (nuovi): sezione «Storico» nel layout di
  `lintra_tauri_ui.png`, con colonna di impostazione a sinistra e pannello di
  dettaglio a destra da 1280 px:
  - chiave, archivio, schema, namespace e verifica del namespace;
  - un file per traccia scelto nel dialogo nativo;
  - politica dei dati di riferimento senza default, riproposta a ogni run;
  - esito: verdetto del core (`Candidato ammissibile` o `Non approvabile`),
    fatti che lo spiegano (solo quelli riportati da Rust), tracce presenti e
    assenti, variazioni del candidato e revisione; il solo pulsante di
    decisione è «Abbandona candidato»;
  - tracce assenti con il consenso PROCEED; eventi senza origine con
    attestazione e ritiro.
  Il report della run va in Risultati se è l'ultimo pubblicato.
- `shell.ts`, `AppShell.tsx`, `main.tsx`: sezione «Storico» fra Risultati e
  Informazioni.

## Come il gating resta del core

`approvable` è `true` solo per `HistoricalValidationOutcome::Preview`. Il
core produce `ValidationOnly` per ogni run non ammissibile: Unknown,
Partial, PROCEED, evidenze di riferimento incomplete, origini mancanti,
violazioni. L'adapter non calcola completezze proprie. React mostra il
verdetto e, accanto, i fatti aggregati (conteggi e stati) che Rust ha
riportato. Una run non ammissibile non ha candidato e non ha alcun
pulsante di decisione.

## Criteri di accettazione

| Criterio | Evidenza | Esito |
| --- | --- | --- |
| Candidate mostrato esattamente | revisione, base e variazioni del candidato sono quelle della preview del core (`an_admissible_candidate_is_shown_exactly_and_abandon_writes_nothing`); la vista le rende senza trasformarle (`an admissible candidate is shown exactly and only abandon is offered`) | PASS |
| Non approvabile se inammissibile | Unknown per origine mancante (`a_missing_origin_is_listed_by_the_run_and_never_approvable`), tracce assenti con PROCEED (`absent_traces_ask_proceed_first_and_the_consented_run_stays_partial`) ed evidenze incomplete (`the_reference_policy_is_the_operators_choice`) danno `approvable: false` e nessun candidato; decoder TS e vista rifiutano o non offrono decisioni | PASS |
| Nessuna scrittura prima di U-CAD-06 | abbandono e chiusura lasciano invariata la generazione dell'archivio; una richiesta di approvazione chiude con `approval_unavailable` (`no_approval_before_u_cad_06_and_close_cancels_the_preview`) | PASS |
| Niente percorsi, record o correlazioni nel JS | input dal dialogo nativo; DTO con soli contatori; test di binding e di esclusione della chiave (`start_binds_like_the_preflight_and_refuses_other_archives`, `traces_and_inputs_come_from_the_profile_and_the_native_picker`, `a_historical_input_is_never_loaded_as_key`) | PASS |

## Verifiche

CI locale Linux sul sorgente finale, con i comandi delle workflow (script
`~/.cache/lintra-u-cad-05-tmp/ci.zsh`, riepilogo `ci.summary`, log `ci-*.log`).
La build npm precede i passi desktop, così il binario incorpora la GUI di
questa task.

| Verifica | Esito |
| --- | --- |
| core: fmt, Clippy `-D warnings` (default e all-features), test default, all-features e no-default-features | PASS, exit 0; 1075 test default, nessun fallimento |
| Node: lint, test, build | PASS, 225/225 (216 prima della task, 9 nuovi) |
| desktop: fmt, test release | PASS, 130 test (120 prima della task, 10 nuovi in `history::run::tests`), 4 ignorati preesistenti |
| desktop: Clippy `--all-targets -D warnings`, build release | PASS |
| `xtask verify-artifact`, smoke nativo Wayland | PASS |
| `verify_contract`, `verify_detail`, `verify_export`, `verify_lifecycle`, `verify_paging`, `verify_parity`, `verify_progress` | PASS |
| `verify_full_contract.py` | FAIL preesistente: stesso errore su `tests/cli_full.rs` già presente su `integration` (U-CAD-03, U-CAD-04); questa task non tocca quel file |
| `check_unified_plan.py`, `check_workspace.py`, unittest degli script, `git diff --check 6694893` | PASS |
| CI remota | NOT_RUN (nessun push) |
| Windows | NOT_RUN: nessun codice dipendente dalla piattaforma; dialoghi nativi e slot dei job sono quelli già qualificati |

Node di sistema non utilizzabile (`nodejs` 26.14.0-2 di CachyOS richiede
`libsimdjson.so.37`, il sistema fornisce `.so.39`). Con l'accordo
dell'autore le verifiche Node usano il binario ufficiale 26.13.0 di
nodejs.org, la versione fissata in `package.json`, con SHA-256 verificato su
`SHASUMS256.txt`, in `~/.cache/lintra-node-26.13.0`.

Dopo la CI è cambiato solo `tests/history-view.test.mjs` (mutazione 9
sotto): `npm test` rieseguito, 225/225 PASS.

## Test di mutazione

Ogni mutazione è stata applicata, il test ha fallito e il file è stato
ripristinato byte per byte (hash verificato). Script
`~/.cache/lintra-u-cad-05-tmp/mutate.py`, log `mutation-<n>.log`.

| # | Mutazione | Test che fallisce |
| --- | --- | --- |
| 1 | ogni esito è `approvable` | `history::run::tests` (origine mancante, PROCEED, policy) |
| 2 | nessuna richiesta di PROCEED prima della run | `absent_traces_ask_proceed_first_…` |
| 3 | chiave e archivio cambiabili durante la run | `an_admissible_candidate_is_shown_exactly_…` |
| 4 | la chiave accettata come input storico | `traces_and_inputs_come_from_the_profile_…` |
| 5 | un input storico accettato come chiave | `a_historical_input_is_never_loaded_as_key` |
| 6 | decoder TS: `approvable` senza candidato | `history.test.mjs` |
| 7 | GUI: politica preselezionata | `history-view.test.mjs` |
| 8 | GUI: «Abbandona» senza decisione in attesa | `history-view.test.mjs` |
| 9 | GUI: verdetto dedotto dalla completezza | `history-view.test.mjs` (al primo giro sopravviveva: aggiunto un esito completo ma non approvabile) |

## Limiti e rischi

- **Budget soft D09 non applicato alla run storica.** `resource_preflight`
  risolve lo schema ordinario, che rifiuta ogni profilo storico; il gate
  andrebbe esteso allo schema risolto dal registry storico. Resta il limite
  hard dei job. Da riprendere con U-CAD-06 o con una task dedicata.
- **Report pubblicato al termine.** Per una preview il report compare dopo
  la decisione dell'operatore, perché il worker possiede la preview fino ad
  allora.
- **Stadio `finalizing` durante l'attesa.** `validation_cancel` risponde
  `too_late`; la run si chiude abbandonando il candidato.
- **Un avvio con `consent_required` pubblica un elenco di eventi vuoto**
  per lo scope: le attestazioni dello stesso scope restano, gli eventi
  listati da una run precedente vanno riletti dopo la run successiva.
- **Nessuna operazione per togliere un input** già scelto: si sceglie un
  altro file o si cambia schema.
- **Righe dell'audit scartate**: solo i conteggi attraversano l'IPC; i
  report dell'approvazione sono di U-CAD-06.
- **Fatti del pannello**: l'elenco «perché non è approvabile» riformula
  conteggi e stati di Rust; se nessuno di essi spiega il verdetto mostra
  «Il core non ha prodotto un candidato per questa run».
