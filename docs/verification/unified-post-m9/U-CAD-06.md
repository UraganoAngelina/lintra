# U-CAD-06 — Review esatta e CAS commit

Data 9 dicembre 2026. Stato: **DONE** (review Codex round 3 APPROVED su
`efa5ada`, integrazione autorizzata il 9 dicembre).
Gate G-CADUI2 NOT_VERIFIED: comprende anche U-CAD-07. Prerequisiti U-CAD-05 DONE
(chiusura `6b1ad2b`) e U-OPS-04 DONE. Branch `work/U-CAD-06` da
`integration` `6b1ad2b`, worktree `/home/alberto/Desktop/LINTRA/lintra-u-cad-06`.

Acceptance (prompt): «Approvazione di un candidato verificato, rollback e
ambiguità esplicite».

Fonti:
- prompt `PROMPT_ATOMICI/INTEGRAZIONE_39/U-CAD-06.md`; `MASTER_PLAN_UNIFICATO.md`
  riga U-CAD-06;
- [U-CAD-01](U-CAD-01.md) (D-3: la preview vive nel worker che possiede il
  repository), [U-CAD-02](U-CAD-02.md) (slot del candidato, conferma),
  [U-CAD-05](U-CAD-05.md) (run, preview, gating);
- U-OPS-04 (destinazioni dei report: locale libera, condivisa con avviso e
  consenso, sovrascrittura separata);
- [HISTORY.md](../../migration/ipc-v1/HISTORY.md), sezione «Approvazione
  (U-CAD-06)»;
- codice: `HistoricalValidationPreview::{review, approve_reviewed,
  resolve_outcome, state, cancel}`, `CommitResolution`,
  `SessionApprovalError`, `PersistenceError::{GenerationConflict,
  CommitOutcomeUnknown}`, `export_captured_report_with_authorization`,
  `ReportDestinationAssessment`, `AuthorizedReportDestinations`,
  `AtomicReportFile`; `report_approval` e `AuditSink` della CLI
  (`src/cli/historical.rs`) come riferimento di comportamento.

## Decisioni dell'autore (9 dicembre 2026)

Il core chiede all'adapter di pubblicare tutti i report della run e
dell'audit dentro il callback di `approve_reviewed`. Le specifiche non
dicevano dove la GUI li scrive, né cosa fare dopo un esito incerto
riconciliato come non scritto. Domande poste all'autore, che ha deciso:
1. **Export nativo.** «Approva» apre una conferma nativa e il dialogo di
   salvataggio. Nel callback, prima del commit, il worker pubblica report,
   riepilogo, diff di audit JSONL e riepilogo dell'audit con le regole di
   U-OPS-04. Ogni file è atomico; se uno fallisce non c'è commit.
2. **Nuova decisione esplicita.** Dopo `CommitOutcomeUnknown` riconciliato
   come `NotPublished` l'errore resta visibile; una nuova approvazione chiede
   di nuovo conferma e destinazione, la sovrascrittura chiede conferma
   nativa. Nessun tentativo automatico.

## Cosa è stato fatto

Nessuna modifica al core.

**Backend desktop**
- `history/approval.rs` (nuovo):
  - `AuditSpool`: sink di audit del core su uno spool privato `0700`
    (`jobs::run_spool`), diff in JSON lines e riepilogo nella busta della
    CLI. Senza riepilogo l'audit non viene sigillato e la preview è
    rifiutata, come nella CLI;
  - `prepare`: dialoghi nativi e piano, sul thread della GUI e senza lock.
    Ordine: conferma «Approvare il candidato?», dialogo di salvataggio,
    quattro destinazioni (`export_destinations` più i due file di audit),
    rifiuto delle destinazioni protette, valutazione U-OPS-04 con il testo
    dell'export, consenso per le destinazioni condivise, sostituzione come
    scelta separata, autorizzazione delle due coppie di file;
  - `allowed`: fail-closed. Rifiuta percorsi relativi, cartella
    inesistente, cartelle e collegamenti, file dentro l'archivio o gli spool
    privati (anche con `..`), input della run, chiave e documenti di
    attestazione (`ProtectedInput`, con il percorso canonico);
  - `publish`: chiamata nel callback. Prepara i due file di audit
    (`AtomicReportFile`, copia dei diff annullabile), pubblica report e
    riepilogo con il motore di export e l'autorizzazione, ricontrolla
    destinazioni e autorizzazione, poi completa i file di audit. Al primo
    fallimento interrompe i file preparati; riporta i ruoli pubblicati,
    compreso un rename riuscito con sync fallito.
- `history/run.rs`:
  - il worker usa `AuditSpool` al posto del solo flag di ricevuta;
  - `review`: pubblica il candidato, attende la decisione e, per
    l'approvazione, prende il piano offerto dalla richiesta;
  - `approve`: `approve_reviewed` sulla review tenuta dal worker, con
    `publish` nel callback; il callback fallisce se i file non sono tutti
    pubblicati;
  - `settle`: traduce l'esito del core senza rollback dichiarati. Un esito
    incerto ha una sola riconciliazione in sola lettura (`resolve_outcome`);
    solo `NotPublished` riapre la decisione (`Next::Again`, il candidato è
    ripubblicato con un riferimento nuovo). Mai un tentativo automatico;
  - `history_run_state` porta `approval`; nuove decisioni `approved`,
    `not_approved`, `outcome_unknown`; `approval_unavailable` rimosso;
  - nuovo motivo `submission_already_approved` per
    `E_APPROVED_SESSION_IMMUTABLE` del core (stesso ID di invio con una
    sorgente diversa dopo un'approvazione).
- `history.rs`: operazione `history_candidate_approve` (riferimento,
  conferma, formato); `history_candidate_decide` accetta solo `abandon`;
  `Candidates::awaiting` controlla riferimento, stato e conferma prima di
  ogni dialogo.
- `history/preflight.rs`: l'archivio verificato ricorda la sua cartella
  canonica, passata al worker per escluderla dalle destinazioni.
- `configuration.rs`: `history` riceve i dialoghi nativi; per
  l'approvazione esegue `prepare`, offre il piano al worker e invia la
  decisione, ritirando il piano se l'invio fallisce. `state.rs` instrada
  l'operazione; fuzz IPC con il nuovo seed (49 operazioni).
- `jobs.rs`: `run_spool` visibile nel crate.

**Client e GUI**
- `ipc.ts`: `historyCandidateApprove` e decoder stretti. Il decoder di
  `history_run_state` rifiuta una `revision` senza commit confermato,
  `resolution` fuori da un esito incerto, un commit con meno di quattro
  file, `approved` senza `committed`, `not_approved` o `outcome_unknown`
  senza il loro esito, e un `awaiting_decision` dopo un tentativo che non
  sia `not_published`.
- `History.tsx`, `historical.ts`: formato del report (radio come in «Salva
  il report»), «Approva…» e «Abbandona candidato» solo con un candidato in
  attesa; avanzamento durante l'approvazione, senza seconda decisione;
  esito dell'approvazione e file salvati come Rust li riporta; messaggi per
  conferma rifiutata, scelta annullata e destinazione non ammessa. Il
  testo APPROVE della conferma non compare nella pagina.

## Rollback e ambiguità

Il desktop non dichiara mai un rollback. Le uscite sono quelle del core:
- `committed`: il core ha scritto la revisione mostrata;
- `publication_failed`, `cancelled`, `generation_conflict`,
  `technical_failure`: il core non ha scritto il candidato. Il CAS è del
  core (`GenerationConflict` con base cambiata). Salvo l'annullamento, il
  job termina come errore tecnico (rework R1-03);
- `commit_outcome_unknown`: la scrittura è ambigua. Una riconciliazione in
  sola lettura dice `published` (con la revisione), `not_published` (nuova
  decisione esplicita), `conflicting_submission` o `unavailable`; negli
  ultimi due casi la GUI dice di verificare l'archivio.

I file pubblicati prima di un conflitto restano dove sono e vengono
elencati, mai nascosti.

## Criteri di accettazione

| Criterio | Evidenza | Esito |
| --- | --- | --- |
| Approvazione di un candidato verificato | quattro file pubblicati prima del commit, generazione 1, contenuto di report e audit coerente con la preview (`an_approval_publishes_the_four_files_then_commits_the_reviewed_candidate`) | PASS |
| Nessuna scrittura senza conferma, destinazione e file completi | conferma rifiutata, scelta annullata, destinazione nell'archivio, estensione sbagliata, file di audit che è una cartella (`an_approval_needs_both_native_choices_and_an_allowed_destination`); pubblicazione fallita senza transazione (`a_failed_publication_opens_no_transaction`); destinazioni protette (`a_destination_is_never_protected_data`) | PASS |
| CAS corretto | due istanze sullo stesso archivio e la stessa generazione: la seconda approvazione è `generation_conflict` e l'archivio resta alla prima (`a_concurrent_commit_is_a_generation_conflict_and_the_archive_keeps_it`) | PASS |
| Rollback e ambiguità esplicite | `settle` per ogni esito, con `NotPublished` come unica nuova decisione e nessuna riconciliazione fuori dall'esito incerto (`settle_reports_cas_outcomes_without_retry_or_invented_rollback`); decoder e vista TS | PASS |
| Snapshot immutabile | stesso ID di invio dopo l'approvazione: rifiuto del core, nessun nuovo commit (seconda parte del test di approvazione) | PASS |
| Niente percorsi, record o dati clinici nel JS | il renderer invia solo riferimento, conferma e formato; un campo `path` è `IPC_INVALID_MESSAGE` (Rust e TS) | PASS |

`CommitOutcomeUnknown` non si riproduce in un test end-to-end senza un
guasto di I/O iniettato nel core; la mappatura è coperta da `settle` con
risultati costruiti, e la ripresa dopo `NotPublished` dal ciclo `review`
(stesso codice della prima pubblicazione del candidato).

## Verifiche

CI locale Linux sul sorgente finale del rework 2, con i comandi delle workflow (script
`~/.cache/lintra-u-cad-06-tmp/ci.zsh`, riepilogo `ci.summary`, log `ci-*.log`).

La build npm precede i passi desktop, così il binario incorpora la GUI di
questa task.

| Verifica | Esito |
| --- | --- |
| core: fmt, Clippy `-D warnings` (default e all-features), test default, all-features e no-default-features | PASS, exit 0; 1076, 1084 e 1076 test, nessun fallimento (core non modificato) |
| Node: lint, test, build | PASS, 232/232 (227 prima della task; 231 al round 1, +1 nel rework) |
| desktop: fmt, test release | PASS, 143 test (132 prima della task; 140 al round 1, 142 al round 2, +1 nel round 3), 4 ignorati preesistenti |
| desktop: Clippy `--all-targets -D warnings`, build release | PASS |
| `xtask verify-artifact`, smoke nativo Wayland | PASS |
| `verify_contract`, `verify_detail`, `verify_export`, `verify_lifecycle`, `verify_paging`, `verify_parity`, `verify_progress` | PASS |
| `verify_full_contract.py` | FAIL preesistente: stesso errore su `tests/cli_full.rs` già presente su `integration` (U-CAD-03, U-CAD-04, U-CAD-05); questa task non tocca quel file |
| `check_unified_plan.py`, `check_workspace.py`, unittest degli script, `git diff --check 6b1ad2b` | PASS |
| CI remota | NOT_RUN (nessun push) |
| Windows | NOT_RUN |

Node con il binario ufficiale 26.13.0 in `~/.cache/lintra-node-26.13.0`
(il `nodejs` di sistema non si avvia), come per U-CAD-05.

## Test di mutazione

Ogni mutazione è stata applicata, il test ha fallito e il file è stato
ripristinato byte per byte (hash verificato). Script
`~/.cache/lintra-u-cad-06-tmp/mutate.py`, log `mutation-<n>.log`.

| # | Mutazione | Test che fallisce |
| --- | --- | --- |
| 1 | commit anche senza i quattro file pubblicati | `a_failed_publication_opens_no_transaction` |
| 2 | file dell'approvazione ammesso dentro l'archivio | `history::` (destinazioni) |
| 3 | file dell'approvazione ammesso sopra un input protetto | `a_destination_is_never_protected_data` |
| 4 | `NotPublished` chiuso invece di una nuova decisione | `settle_reports_cas_outcomes_…` |
| 5 | conflitto di generazione riportato come commit | `a_concurrent_commit_is_a_generation_conflict_…` |
| 6 | approvazione senza conferma nativa | `an_approval_needs_both_native_choices_…` |
| 7 | approvazione accettata da `history_candidate_decide` | `history::tests` |
| 8 | decoder TS: commit senza i quattro file | `history.test.mjs` |
| 9 | decoder TS: nuova attesa dopo un esito non `not_published` | `history.test.mjs` |
| 10 | GUI: approvazione offerta mentre una è richiesta | `history-view.test.mjs` |
| 11 | GUI: esito incerto mostrato come successo | `history-view.test.mjs` |
| 12 | R1-01: documenti attestati non conservati | `an_attested_document_is_never_an_approval_destination` |
| 13 | R1-01: documenti attestati esclusi dai file protetti | `an_attested_document_is_never_an_approval_destination` |
| 14 | R1-03: approvazione fallita o incerta chiusa come validazione | `history::run::tests` |
| 15 | R1-02: polling che tiene il candidato locale | `history.test.mjs` |
| 16 | R1-02: approvazione fallita che tiene il candidato obsoleto | `history.test.mjs` |
| 17 | R1-03: decoder TS che ignora il terminale del job | `history.test.mjs` |
| 18 | R1-03: GUI con il testo generico della fine tecnica | `history-view.test.mjs` |
| 19 | R2-01: identità ricatturata dal percorso dopo la conferma | `the_protection_follows_the_read_document_not_its_later_path` |

## Rework round 1

Review Codex `U-CAD-06-CODEX-REVIEW.md`, CHANGES_REQUESTED, tre MAJOR.
Verificati sul codice: tutti fondati, tutti corretti.

**R1-01: documento di attestazione sovrascrivibile.** `prepare` proteggeva
solo input della run e file chiave; il documento letto da
`history_origin_attest` non era conservato. Ora `Origins` cattura il
documento attestato come `ProtectedInput` e il preflight lo conserva per
tutta l'istanza (`Preflight::evidence`), come i file chiave: resta protetto
anche dopo un ritiro o un cambio di archivio. L'approvazione usa file
chiave più documenti attestati. Test
`an_attested_document_is_never_an_approval_destination`: attestazione reale
di un'origine, poi approvazione verso il documento e verso un suo hard link.
Esito `destination_not_allowed` prima di ogni consenso, byte invariati,
nessun commit. L'export ordinario (U-OPS-04) non cambia: fuori dallo scope
del rilievo.

**R1-02: candidato obsoleto dopo una risposta persa.** Il polling rileggeva
lo slot solo se il candidato locale non era in attesa. Ora, mentre la run è
`awaiting_decision`, lo rilegge a ogni tick (`awaitedCandidate`). Una
richiesta di approvazione fallita, anche per una risposta persa dopo che
Rust l'ha gestita, rilegge lo slot senza ripetere l'approvazione
(`approveCandidate`). Test in `history.test.mjs` con le funzioni reali
dell'hook e `mockIPC`. Non c'è un harness DOM per l'hook completo: il test
copre le due funzioni che decidono cosa leggere.

**R1-03: commit incerto chiuso come validazione.** `review` restituiva
sempre `Ok`. Ora `terminal` chiude il job come errore tecnico per
`outcome_unknown` (U-CAD-01 D-3, `HISTORICAL_CLI.md`: esito ambiguo exit 1)
e anche per `not_approved`: la CLI esce con 1 per CAS e report non
pubblicati, e la run ordinaria tratta già `generation_conflict` come errore
tecnico. `outcome` e `approval` restano nello stato della run, e il report
precedente resta in Risultati. Decoder TS: `approved` solo con terminale
`validation`, `not_approved` e `outcome_unknown` solo con
`technical_failure`. La GUI mostra il testo dell'approvazione, non quello
generico della fine tecnica. Test `an_uncertain_or_failed_approval_ends_the_job_technically`
(ogni esito di `settle`), più il terminale nei test di conflitto e di
pubblicazione fallita.

## Rework round 2

Review Codex round 2 su `52891ef`: R1-02 e R1-03 chiusi, R1-01 parzialmente
aperto come R2-01 (MAJOR). Verificato sul codice: fondato.

**R2-01: identità catturata dopo la conferma.** `Origins` catturava il
documento dal percorso dopo `confirm_origin`: se durante il dialogo il file
veniva rinominato e il percorso dato a un altro file, era protetto il file
sbagliato. Ora `read_evidence` cattura l'identità prima di aprire il
documento e la ricontrolla dopo la lettura. Se nel frattempo il percorso
nomina un altro file, il documento è rifiutato (`document_unavailable`).
L'identità conservata è quella catturata alla lettura; il percorso non viene
più riletto dopo il dialogo. Test
`the_protection_follows_the_read_document_not_its_later_path`, sullo
scenario di Codex: rinomina e sostituzione durante la conferma, poi
approvazione verso il file rinominato e verso un suo hard link. Esito
`destination_not_allowed` prima di ogni consenso, byte invariati, nessun
commit. Mutazione 19 intercettata. Il ricontrollo dopo la lettura non ha un
test proprio: uno scambio fra la cattura e la lettura non si provoca senza
iniettare un guasto nella lettura.

## Limiti

- Destinazioni condivise e indeterminate: il consenso usa la stessa
  valutazione e lo stesso testo dell'export U-OPS-04, ma i test usano solo
  cartelle locali (nessuna condivisione di rete nell'ambiente di test).
- `CommitOutcomeUnknown` solo con risultati costruiti (vedi sopra).
- Windows NOT_RUN: nessun codice dipendente dalla piattaforma oltre a
  quello già qualificato (dialoghi nativi, `AtomicReportFile`, spool).

## Chiusura

Review Codex in tre round (`lintra-review-handoffs/U-CAD-06-CODEX-REVIEW.md`):
- round 1 su `b734e46`: CHANGES_REQUESTED, R1-01, R1-02 e R1-03 (MAJOR);
- round 2 su `52891ef`: R1-02 e R1-03 chiusi, R1-01 parzialmente aperto come
  R2-01 (MAJOR);
- round 3 su `efa5ada`: **APPROVED**, R2-01 chiuso, nessun BLOCKER, MAJOR o
  MINOR aperto.

Verifiche indipendenti di Codex al round 3: harness dei moduli nativi
`--lib` 118 PASS; due probe Rust (documento rinominato o sostituito durante
la conferma, hard link creato dopo, protezione dopo il ritiro) PASS;
`verify_contract.py`, `check_unified_plan.py`, `git diff --check` PASS. Al
round 2, riusate al round 3 senza modifiche al frontend: Node 50/50 e vero
hook React nel browser con IPC sintetico (risposta persa e `NotPublished`,
riallineamento al candidato nuovo) PASS.

Integrazione autorizzata il 9 dicembre: fast-forward di `integration` da
`6b1ad2b` a `efa5ada`, nessun push. Restano NOT_RUN CI remota, Windows,
riproducibilità e processo Tauri interattivo con dialoghi nativi reali.
`verify_full_contract.py` resta FAIL preesistente (`tests/cli_full.rs`,
identico alla base). Rischi residui: commit incerto provato solo con
risultati costruiti; ricontrollo dell'identità dopo la lettura non
esercitato con uno scambio durante la lettura; destinazioni condivise
provate solo su cartelle locali; l'export ordinario non protegge i
documenti attestati (fuori scope).

## Prossima task

U-CAD-07 (dipende da U-CAD-06, ora DONE; completa G-CADUI2).
