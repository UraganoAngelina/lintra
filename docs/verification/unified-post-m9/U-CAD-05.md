# U-CAD-05 — Preview e gating Unknown/Partial

Data 9 dicembre 2026. Stato: **DONE** (review Codex round 2 APPROVED su
`c1fafd2`, integrazione autorizzata il 9 dicembre).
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

**Core** (aggiunte additive, nessun cambio di semantica)
- `ResolvedHistoricalSchema::schema()` (`src/schema/registry.rs`): getter
  in sola lettura dello schema compilato già risolto. Serve al report della
  run (`run_to_report` controlla chiave e hash dello schema come la
  validazione ordinaria); prima lo schema era raggiungibile solo dentro il
  core.
- `ValidationService::historical_resource_preflight`
  (`src/application/resource_budget.rs`, rework 1): il preflight D09 con lo
  schema risolto da `resolve_historical_snapshot`. Conteggio, conferma e
  audit sono gli stessi del preflight ordinario (una funzione privata
  comune); `PreparedResourcePreflight` ricorda il percorso di risoluzione e
  `verify_unchanged` ricontrolla l'hash dello schema sullo stesso percorso.
  Il percorso ordinario continua a rifiutare i profili storici.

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

CI locale Linux sul sorgente finale del rework 1, con i comandi delle workflow (script
`~/.cache/lintra-u-cad-05-tmp/ci.zsh`, riepilogo `ci.summary`, log `ci-*.log`).
La build npm precede i passi desktop, così il binario incorpora la GUI di
questa task.

| Verifica | Esito |
| --- | --- |
| core: fmt, Clippy `-D warnings` (default e all-features), test default, all-features e no-default-features | PASS, exit 0; 1076 test default (1075 al round 1, +1 del rework), 1084 all-features, nessun fallimento |
| Node: lint, test, build | PASS, 227/227 (216 prima della task; 9 al round 1, 2 nel rework) |
| desktop: fmt, test release | PASS, 132 test (120 prima della task; 10 al round 1 e 2 nel rework, in `history::run::tests`), 4 ignorati preesistenti |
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

Rework 1: la prima CI del rework ha dato FAIL su Clippy desktop
(`too_many_arguments` in `history/run.rs::execute`). Corretto ricavando le
tracce da `launch.intent`, poi le mutazioni 10-17 e una nuova CI completa,
quella riportata qui. Nessun file è cambiato dopo.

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
| 10 | R1-01: stato della run non legato al terminale del job | `a_cancel_before_the_historical_body_ends_the_run` |
| 11 | R1-02: nessun D09 per la run storica | `the_soft_budget_gates_the_historical_run` |
| 12 | R1-02: run storica contata sul percorso ordinario | `the_soft_budget_gates_the_historical_run` |
| 13 | R1-02: nessun ricontrollo prima del corpo storico | `the_soft_budget_gates_the_historical_run` |
| 14 | R1-02: ricontrollo del core che ignora il percorso | `historical_profiles_get_the_same_soft_budget_and_recheck` |
| 15 | R1-01: decoder TS che accetta `finished` senza terminale | `history.test.mjs` |
| 16 | R1-03: GUI che nasconde la fine tecnica | `history-view.test.mjs` |
| 17 | R1-02: GUI senza il dialogo D09 | `history-view.test.mjs` |

## Rework round 1

Review Codex `U-CAD-05-CODEX-REVIEW.md`, CHANGES_REQUESTED, tre rilievi.
Tutti fondati, tutti corretti.

**R1-01: annullamento prima del corpo storico.** La fine della run era un
flag scritto dal corpo del worker (`Launch::work`). Un annullamento prima
dell'avvio, al gate D09 o un budget rifiutato chiudono il job `NotStarted`
senza invocare il corpo, e la run restava `running`: chiave e archivio
bloccati (`IPC_BUSY`) e nuovi avvii impossibili. Ora `Current` tiene il
`RunRef` e l'esito terminale del job (`Jobs::terminal`), osservato prima di
ogni richiesta `history_*` e di ogni richiesta di job. La run è attiva
finché il job non è terminale, e `history_run_state` porta il campo
`terminal` (forma di `validation_state`). Il client: `finished` esattamente
quando `terminal` non è `null`; l'hook conferma il job direttamente. Test
`a_cancel_before_the_historical_body_ends_the_run`: annulla al gate D09,
dove il worker si ferma prima del corpo in modo deterministico; poi cambio
di archivio, ack e nuovo avvio.

**R1-02: D09 sulla run storica.** `start_history_run` legge
`resource-budget.json` come l'avvio ordinario (`budget_preflight`, ora
condiviso: file non valido = `IPC_INVALID_STATE`, assente = nessun
controllo) e passa il preflight a `Jobs::spawn`. Il gate del worker conta
gli stessi input e reference della richiesta con
`historical_resource_preflight`, attende la scelta esplicita legata alla
run (`validation_budget`, `validation_budget_decide`) e conserva l'audit. Il
corpo storico chiama `verify_unchanged` prima di aprire i file, come
`execute_in`: cancel = `not_started`, file cambiato = errore tecnico. Restano
il limite hard, l'EOF e lo SHA. Nella sezione «Storico», mentre la run è in
corso, l'hook legge il gate (`validation_budget`) e oltre soglia apre lo
stesso dialogo modale dell'analisi ordinaria (`BudgetDialog`, Annulla con il
focus iniziale), con i contatori di Rust; la scelta va a
`validation_budget_decide`. Test `the_soft_budget_gates_the_historical_run`
(avviso con i byte dei due input, proceed fino al candidato, rifiuto
`not_started`, file sostituito dopo la conferma, file non valido che blocca
l'avvio, nessuna scrittura), nel core
`historical_profiles_get_the_same_soft_budget_and_recheck` e nella vista
`an over-budget historical run asks the D09 choice, with Rust's counters`.

**R1-03: fine tecnica senza rejection.** Con la politica `strict` e le
evidenze di riferimento incomplete il job finiva `technical_failure` e la
sezione «Storico» restava vuota. Il terminale del job ora attraversa
`history_run_state`; la vista mostra un avviso (errore tecnico, nessun
esito né candidato, la politica «Rigorosa» come causa possibile, report
precedente conservato in Risultati) e uno stato per `not_started`. Una
`rejection` specifica resta il messaggio principale. Test: `the_reference_policy_is_the_operators_choice`
(terminale tecnico, report pubblicato invariato, terminale conservato dopo
l'ack) e `a job that ended without facts says so, never as an empty panel`.

## Limiti e rischi

- **Terminale non osservato.** Se un job storico venisse sostituito prima
  di qualsiasi osservazione, il suo esito sarebbe riportato come errore
  tecnico, mai come valido. L'osservazione avviene prima di ogni richiesta
  di job e `history_*`, quindi il caso non è raggiungibile dall'IPC; non ha
  un test dedicato (servirebbe una validazione ordinaria nell'harness
  storico).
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

## Chiusura

Review Codex round 2 **APPROVED** su `c1fafd2`: R1-01, R1-02 e R1-03 (tutti
MAJOR) chiusi, nessun nuovo BLOCKER, MAJOR o MINOR. Verifiche indipendenti di
Codex:
- harness dei moduli nativi `--lib`: 107 PASS, compresi i 12 test storici;
- due probe Rust: annullamento immediato con terminale conservato dopo l'ack;
  CAD oltre budget con riferimenti mancanti, Partial senza candidato con
  Continue e terminale tecnico con Strict, report precedente conservato.
  PASS;
- core `--test resource_budget`: 11 PASS;
- Node: 45/45 su quattro file di test;
- browser locale con il vero hook `useHistory` e IPC sintetico, tre
  sequenze (D09 e abbandono, terminale tecnico, annullamento al gate): PASS;
- `verify_contract.py`, `check_unified_plan.py` e `git diff --check`: PASS.

Restano:
- approvazione, CAS e relativi report, assegnati a U-CAD-06; G-CADUI2
  NOT_VERIFIED;
- terminale di un job storico sostituito prima dell'osservazione: riportato
  come errore tecnico, mai come valido; non raggiungibile dall'IPC, senza un
  test dell'alternanza storico → ordinario nella stessa istanza;
- `verify_full_contract.py` FAIL preesistente su `tests/cli_full.rs`
  (identico a `6694893`), fuori dallo scope;
- CI remota, Windows, riproducibilità, processo Tauri interattivo e dialoghi
  nativi reali NOT_RUN.

Integrazione autorizzata dall'autore il 9 dicembre: fast-forward di
`integration` da `6694893` a `c1fafd2`, nessun push.

## Prossima task

U-CAD-06 (dipende da U-CAD-05, ora DONE, e da U-OPS-04, DONE; chiude
G-CADUI2).
