# U-CAD-06 — Review esatta e CAS commit

Data 9 dicembre 2026. Stato: **IN_REVIEW** (in attesa della review Codex).
Gate G-CADUI2 NOT_VERIFIED fino alla review. Prerequisiti U-CAD-05 DONE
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
  core (`GenerationConflict` con base cambiata);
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

CI locale Linux sul sorgente finale, con i comandi delle workflow (script
`~/.cache/lintra-u-cad-06-tmp/ci.zsh`, riepilogo `ci.summary`, log `ci-*.log`).

La build npm precede i passi desktop, così il binario incorpora la GUI di
questa task.

| Verifica | Esito |
| --- | --- |
| core: fmt, Clippy `-D warnings` (default e all-features), test default, all-features e no-default-features | PASS, exit 0; 1076, 1084 e 1076 test, nessun fallimento (core non modificato) |
| Node: lint, test, build | PASS, 231/231 (227 prima della task) |
| desktop: fmt, test release | PASS, 140 test (132 prima della task), 4 ignorati preesistenti |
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

## Limiti

- Destinazioni condivise e indeterminate: il consenso usa la stessa
  valutazione e lo stesso testo dell'export U-OPS-04, ma i test usano solo
  cartelle locali (nessuna condivisione di rete nell'ambiente di test).
- `CommitOutcomeUnknown` solo con risultati costruiti (vedi sopra).
- Windows NOT_RUN: nessun codice dipendente dalla piattaforma oltre a
  quello già qualificato (dialoghi nativi, `AtomicReportFile`, spool).

## Prossima task

U-CAD-07, dopo review e integrazione di U-CAD-06.
