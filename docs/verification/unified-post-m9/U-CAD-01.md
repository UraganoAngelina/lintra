# U-CAD-01 — Scope storico Tauri

Data 4 dicembre 2026, rework del round 1 il 7 dicembre. Stato: **DONE**
(review Codex round 2 APPROVED su `b02ea6c`, integrazione autorizzata il
7 dicembre). Gate G-CADUI0 PASS documentale di scope.
Prerequisiti U-UI-02 DONE (chiusura `3113962`) e U-OPS-02 DONE. Branch
`work/U-CAD-01` da `integration` `3113962`, worktree
`/home/alberto/Desktop/LINTRA/lintra-u-cad-01`.

Task di analisi: fissa le funzioni library esatte che l'adapter Tauri userà per
il CAD storico e i permessi con cui le userà, senza duplicare norme Rust.
Consegna una decisione di scope, una sonda Rust compilata con le feature reali
dell'app e un oracle. Nessun file di prodotto cambia: l'implementazione parte
da U-CAD-02.

Fonti:
- prompt `PROMPT_ATOMICI/INTEGRAZIONE_39/U-CAD-01.md` (acceptance: «Funzioni
  library esatte e permessi, no duplicazione norme Rust»);
- `MASTER_PLAN_UNIFICATO.md` §2 punto 3 (CAD storico: namespace, periodo,
  archivio, chiave, origini C1, omissioni e consenso, preview, review,
  approvazione CAS, storico, annullamenti L1; mai approvare o completare per
  default un Partial/Unknown), §6 punti 7 e 9, §7, §9;
- `RATIFICATION_2026-11-10.md`: D01 (nessun bypass library), D03 (filesystem
  locale per account, ACL del sistema operativo, nessun server, cifratura o
  password nuove), D06 (chiave comune esterna di 32 byte, key ID invariato);
  delta sui contratti (Rust possiede job, dati e storage; IPC tipizzato e
  limitato; una validazione attiva per istanza; nessuna norma in JavaScript);
- `PROMPT_ZERO_AGENT.md` punto 5 (niente approvazione da CLI audit-only con
  flag artificiale);
- `MIGRATION_SCOPE_PARITY.md` § «Profili compilabili e instradamento»
  (profili snapshot CAD con `validate_snapshot`, nessun validatore JS);
- handoff di [U-UI-02](U-UI-02.md), `docs/HISTORICAL_CLI.md`,
  `docs/LOCAL_DATA_INVENTORY.md`, `docs/migration/ipc-v1/` (contratto v1),
  `docs/migration/TAURI_PROCESS_OWNERSHIP.md`;
- codice del core (`src/application`, `src/persistence`, `src/schema`,
  `src/cli/historical.rs`), test CAD (`tests/cad_history_runtime.rs`,
  `tests/history_existence.rs`) e adapter (`apps/lintra-desktop/src-tauri`).

## Esito

Scope fissato nelle sei decisioni sotto. Ogni affermazione è verificata in uno
di due modi:
- **sonda** [cad_scope_probe.rs](U-CAD-01-evidence/cad_scope_probe.rs): gira
  come example del crate `lintra` con le feature dell'app
  (`default-features = false`, `embedded-bundle`), lanciata da
  [run_probe.sh](U-CAD-01-evidence/run_probe.sh) in un worktree temporaneo;
  output in [scope-probe.json](U-CAD-01-evidence/scope-probe.json);
- **oracle** [scope_oracle.py](U-CAD-01-evidence/scope_oracle.py): controlla
  l'output della sonda, le feature e i permessi dell'app, l'assenza di codice
  storico nell'adapter e le citazioni file:riga di questo dossier.

Fatti emersi dalla sonda:
- tutte le chiamate dello scope (D-2) compilano contro l'API pubblica con le
  feature dell'app;
- sono `Send + Sync` `SQLitePersistenceAdapter`, `HistoricalReview` e
  `ValidationService`; sono `Send` `HistoricalValidationPreview` e
  `FilePersistenceKeyProvider`;
- il bundle incorporato (`SYNTHETIC/v1`) non ha profili storici. Il profilo
  CAD `CAD/2024-06.runtime-candidate.1` di `schemas/operational` risolve con
  il producer snapshot: all'app arriva solo da un bundle esterno, come già
  avviene per i profili Full;
- su un archivio SQLite vero (chiave sintetica, archivio vuoto) `create` e poi
  `open` riescono, `open` di una cartella assente è un errore e le sei letture
  dello storico rispondono tutte: nessuna ricade sul default
  `StorageUnavailable` del trait.

## Decisioni di scope

### D-1 Producer e capability

- Il CAD storico usa solo `HistoricalValidationService::validate_snapshot`
  (`snapshot_validation.rs:28`) con `HistoricalSnapshotValidationRequest`
  (`snapshot_validation.rs:8`).
- La disponibilità della modalità storica per uno schema la decide il backend
  con `SchemaRegistry::resolve_historical_snapshot` (`registry.rs:115`): se la
  risoluzione fallisce, l'app non offre la modalità e mostra il motivo
  ricevuto da Rust. Nessuna regola nel JS.
- Il producer audit/cross-run (`validate`, `validate_text`) è fuori da U-CAD:
  appartiene a G-SIOC1 (U-NORM-04/05). Non si «promuove» la CLI audit-only.

### D-2 Funzioni library esatte

L'adapter chiama solo queste funzioni pubbliche, nell'ordine del flusso:

| Passo | Funzione | Dove |
|---|---|---|
| Chiave | `FilePersistenceKeyProvider::load(key_id, path)` | `key_file.rs:70` |
| Archivio nuovo (solo su azione esplicita) | `SQLitePersistenceAdapter::create(root, Some(key_id), &provider)` | `sqlite/mod.rs:136` |
| Archivio esistente | `SQLitePersistenceAdapter::open(root, Some(key_id), &provider)` | `sqlite/mod.rs:186` |
| Protector | `SQLitePersistenceAdapter::protector()` | `sqlite/mod.rs:327` |
| Servizio | `HistoricalValidationService::new(&validation, &repository, protector)` | `historical_validation.rs:214` |
| Origini C1 | `HistoricalOriginAttestation::from_document(claim, document, expected)` | `history_existence.rs:51` |
| Consenso alle omissioni | `MissingTraceProceedConsent::new(traces, recorded_at)` | `consent.rs:26` |
| Preview | `validate_snapshot(request, sink, audit_sink, progress, token)` | `snapshot_validation.rs:28` |
| Review | `HistoricalValidationPreview::review()`, `HistoricalReview::confirmation()`, `base_generation()`, `candidate_revision()`, `history_origins()`, `outcome()` | `historical_validation.rs:140`, `historical_validation.rs:119`, `historical_validation.rs:170` |
| Stato della preview (nuovo candidato o replay) | `HistoricalValidationPreview::state() -> Option<SessionState>` | `historical_validation.rs:179` |
| Abbandono di un candidato `Validated` | `HistoricalValidationPreview::cancel()` | `historical_validation.rs:182` |
| Approvazione | `approve_reviewed(&review, token, publish_reports)` | `historical_validation.rs:152` |
| Riconciliazione dopo esito incerto (sola lettura) | `HistoricalValidationPreview::resolve_outcome() -> Result<CommitResolution, _>` | `historical_validation.rs:201` |
| Storico | `PersistentContextRepository`: `load_current_snapshot`, `load_snapshot`, `load_submission`, `load_submission_page`, `load_history_facts`, `current_generation` | `persistence/mod.rs:303` |

L'adapter non apre transazioni (`begin_transaction`), non scrive nello
storico e non ricostruisce identità: l'unica scrittura è `approve_reviewed`.
Non chiama direttamente `PersistentContextRepository::resolve_commit`
(`persistence/mod.rs:354`, presente nella mappa di U-UI-02): `resolve_outcome`
lo usa e aggiorna lo stato della preview, mentre una chiamata diretta
lascerebbe la preview in `Uncertain`.

### D-3 Ciclo di vita nel backend

- Una run storica occupa l'unico posto di validazione attiva dell'istanza,
  come LocalOnly e Full.
- La preview prende in prestito il repository (`HistoricalValidationOutcome<'repo>`):
  non può sopravvivere al repository. Un thread worker possiede
  `ValidationService`, adapter SQLite e preview per tutta la run e riceve la
  decisione (approva o abbandona) da un canale, come già fa il gate del
  budget soft (`jobs.rs:190`). Il JS riceve solo un handle opaco (U-CAD-02).
- La CLI dichiara non riuscita una preview se il sink di audit non ha ricevuto
  il summary (`src/cli/historical.rs:288`). È un controllo tecnico, non una
  norma: l'adapter lo replica.
- Cancellazione con `CancellationToken`; dopo il checkpoint finale del commit
  la cancellazione non annulla una pubblicazione già avvenuta
  (`HISTORICAL_CLI.md`).

**Diramazioni dopo `Preview`.** L'adapter legge `state()` prima di chiedere
un'approvazione, come fa la CLI (`historical.rs:361`):

| `state()` | Significato nel core | Adapter |
|---|---|---|
| `Some(Validated)` | candidato nuovo | mostra la review; su conferma `approve_reviewed` con il callback che pubblica i report; su abbandono `cancel()` |
| `Some(ApprovedImmutable)` | replay di un invio già approvato: il core restituisce la ricevuta esistente | nessuna nuova richiesta di approvazione. Mostra `already_committed` con la revisione esistente, mai come nuovo commit. I report si pubblicano come report di preview (`new_commit=false`), fuori dal callback, come la CLI (`historical.rs:370`). Non chiama `approve_reviewed`: in questo stato restituirebbe la vecchia ricevuta senza invocare il callback (`session.rs:1151`), lasciando i report in staging |
| `None` | preview cancellata o esito tecnico non risolto | nessuna azione di approvazione |

**Esito incerto.** Se la risposta al commit si perde, `approve_reviewed`
restituisce `SessionApprovalError::Persistence(CommitOutcomeUnknown)` e la
preview resta in `Uncertain`: un nuovo `approve_reviewed` restituisce lo stesso
errore senza scrivere (`session.rs:1153`). L'adapter esegue una sola
`resolve_outcome()`, in sola lettura, come la CLI (`historical.rs:426`), e la
run termina comunque con errore tecnico (`HISTORICAL_CLI.md:78`):

| Risoluzione del core | Stato della preview | Adapter |
|---|---|---|
| `Published(receipt)` | `ApprovedImmutable` | mostra `published` con la revisione; non lo presenta come commit riuscito della run |
| `NotPublished` | torna `Validated` (`session.rs:1201`) | mostra `not_published`; un nuovo tentativo solo su nuova decisione esplicita dell'utente, mai automatico. I report sono già stati pubblicati nel callback precedente: come trattarli al secondo tentativo va deciso in U-CAD-06 |
| `ConflictingSubmission` | resta `Uncertain` | mostra `conflicting_submission`; nessuna scrittura |
| errore | invariato | mostra `unavailable` |

Nessun rollback dichiarato e nessun retry di scrittura. Evidenze nel core, già
esistenti e rieseguite per questo rework:
- `cad_progressives::exact_old_quarter_retry_after_later_updates_does_not_publish_again`
  (`cad_progressives.rs:896`): la preview di un replay nasce
  `ApprovedImmutable` e restituisce la ricevuta originale senza avanzare lo
  storico;
- `history_existence::report_abort_cas_and_repeat_approval_preserve_the_exact_unit`
  (`history_existence.rs:696`): la seconda approvazione non richiama il
  callback dei report; un candidato concorrente riceve `GenerationConflict`;
- `session_approval::storage_failure_and_ambiguous_commit_require_explicit_read_only_resolution`
  (`session_approval.rs:591`): commit incerto pubblicato e non pubblicato,
  riconciliazione esplicita in sola lettura.

### D-4 Permessi

- **Tauri:** nessun permesso nuovo. Resta una sola capability (`desktop`,
  finestra `main`, locale) con il solo `allow-lintra-ipc` e un solo comando
  `lintra_ipc`; nessun plugin (fs, dialog, shell). Le operazioni storiche
  saranno nuove operazioni del dispatcher IPC v1.
- **Percorsi:** archivio, chiave e documento d'origine arrivano solo da
  dialoghi nativi aperti in Rust (`native_picker.rs:7`, `native_picker.rs:53`, `native_picker.rs:101`) o dalla
  root per account; il JS non invia né riceve percorsi. Oggi il picker sceglie
  solo file: la scelta di una cartella d'archivio manca (vedi punti aperti).
- **Chiave:** i byte restano nel provider Rust (redazione e zeroize, riga
  «Chiave comune» di `LOCAL_DATA_INVENTORY.md`); il JS
  vede al più il key ID, che non è un segreto (D06).
- **Filesystem:** archivio su filesystem locale dell'account (D03); le
  verifiche di root, file, link e header restano quelle di `create`/`open`.
  Root predefinita `%LOCALAPPDATA%/Lintra/archives` da collegare in U-OPS-03.
- **Chi approva:** l'utente dell'account del sistema operativo che usa l'app.
  La stringa `APPROVE <revisione> <fingerprint>` lega la decisione al
  candidato, non è un'autenticazione (`HISTORICAL_CLI.md`). Nessun ruolo o
  login nuovo (master §6 punto 9).

### D-5 Nessuna duplicazione di norme

- Approvabile significa che il core ha restituito `Preview`; «Only a
  successful audit can construct Preview» (`historical_validation.rs:89`).
  L'app non ricalcola Unknown, Partial o la completezza e non abilita
  l'approvazione su `ValidationOnly`.
- Regole CAD (C1, L1, temporali, progressivi, sospensioni) restano nei
  profili e nel core; l'adapter traduce DTO e non legge il contenuto dei
  record.
- Gli esiti CAS vengono mostrati come li dà il core, con le API di D-2 e le
  diramazioni di D-3: `already_committed` da `state()`,
  `commit_outcome_unknown` con la risoluzione di `resolve_outcome()`,
  conflitto da `GenerationConflict`. Nessun retry automatico.

### D-6 Fuori scope di U-CAD

SIOC cross-run (G-SIOC1), backup e restore (U-OPS-06/08), distribuzione
(G-REL). La sola presenza di una chiave valida non autorizza dati reali né la
condivisione dello storico fra PC.

## Punti aperti, assegnati

| Punto | Fatto verificato | Task |
|---|---|---|
| Scelta della cartella d'archivio | Il picker nativo ha `choose` (file), `save`, `confirm`; nessun selettore di cartella | U-CAD-03 con U-OPS-03 (root per account) |
| Policy dei dati di riferimento | L'app usa `ContinueWithAvailableEvidence` (`jobs.rs:480`); la CLI la chiede esplicitamente (`--reference-policy`); i test CAD usano `Strict`. L'approvazione resta comunque legata a `Preview` | U-CAD-03 |
| Valori di correlazione delle origini C1 | `HistoricalOriginClaim.correlation` contiene identificativi di evento: non devono passare dal JS | U-CAD-04 |
| Profilo CAD nell'app | Solo da bundle esterno; i dati di riferimento del profilo stanno nella sua cartella, non sotto `reference-data/` | U-CAD-03 |
| Pubblicazione dei report all'approvazione | `approve_reviewed` pubblica tramite callback prima del commit; va collegata allo spool e all'export dell'app, con i report del replay e quelli già pubblicati prima di un `NotPublished` (D-3) | U-CAD-06 |
| DTO e paging dello storico | Tutte le letture rispondono su SQLite; manca il DTO | U-CAD-07 |

## Cosa NON fa

- Non modifica core, adapter, frontend, schemi o test; non aggiunge
  operazioni IPC.
- G-CADUI0 si chiude con la review e l'integrazione (vedi «Chiusura»), come
  gate documentale di scope: non prova lo storico nella GUI.
- Non autorizza dati reali e non dichiara l'app pronta per i colleghi.

## Verifiche

| Verifica | Esito |
|---|---|
| `docs/verification/unified-post-m9/U-CAD-01-evidence/run_probe.sh <out> <target>` | PASS: compila ed esegue la sonda su `3113962`; worktree temporaneo rimosso |
| `python3 docs/verification/unified-post-m9/U-CAD-01-evidence/scope_oracle.py <out>` | PASS, exit 0, cinque controlli veri |
| Casi negativi dell'oracle (worktree usa e getta): `dialog:default` aggiunto alla capability; una riga in testa a `snapshot_validation.rs`; producer del profilo CAD cambiato nel JSON della sonda | falsi rispettivamente `tauri_permissions_minimal`, `citations`, `probe_scope` |
| Caso negativo della sonda: richiesta snapshot passata a `validate_text` | non compila (`expected HistoricalTextValidationRequest, found HistoricalSnapshotValidationRequest`), nessun output |
| `python3 scripts/check_unified_plan.py`, `git diff --check`, link relativi | PASS |
| Rework R1: i tre test di D-3, `cargo test --locked --offline --no-default-features --features embedded-bundle --test <file> <nome> -- --exact` | vedi «Rework round 1» |
| Suite Rust/Node, CI | NOT_RUN: nessun file di prodotto cambiato |

## Prossima task READY

**U-CAD-02** (DTO storici e preview non forgiabile,
G-CADUI1). Già disponibili U-OPS-03, U-NORM-04 e U-PERF-02. U-CAD-03 richiede
anche U-OPS-05 (DONE).

## Rischi residui

- La sonda verifica tipi e letture su un archivio vuoto, non un flusso CAD
  completo: quello è coperto dai test del core (`tests/cad_history_runtime.rs`)
  e andrà provato nell'app in U-CAD-08.
- `adapter_has_no_historical_code` fotografa lo stato prima di U-CAD-02 e
  diventerà falso per costruzione.
- Le citazioni valgono per `3113962`; l'oracle le ricontrolla.

## Rework round 1

Review Codex del 7 dicembre: CHANGES_REQUESTED
(`lintra-review-handoffs/U-CAD-01-CODEX-REVIEW.md`).

| Rilievo | Verifica sul codice | Correzione |
|---|---|---|
| R1 MAJOR: API di replay e commit incerto mancanti | Fondato. In `Approved` `approve_commit` restituisce la vecchia ricevuta prima del callback (`session.rs:1151`); in `Uncertain` restituisce di nuovo `CommitOutcomeUnknown` (`session.rs:1153`); solo `resolve_outcome` riconcilia e aggiorna lo stato | D-2 con `state()`, `cancel()`, `resolve_outcome()` e il motivo per cui `resolve_commit` non è chiamato direttamente; D-3 con le diramazioni di replay ed esito incerto; D-5 collegato; sonda e oracle estesi |
| R2 MINOR: stato canonico `NOT_STARTED` | Fondato | Riga U-CAD-01 di `UNIFIED_IMPLEMENTATION_STATUS.md` portata a `IN_REVIEW` con dossier e verifiche; G-CADUI0 resta aperto |

Nessun file di prodotto cambia.

| Verifica del rework (Linux, cargo 1.99.1, target condiviso su disco) | Esito |
|---|---|
| `run_probe.sh <out> <target>` sulla HEAD `84bd4d7` | PASS: la sonda estesa compila con le feature dell'app; output uguale al precedente più `preview_branch_calls` |
| `scope_oracle.py <out>` | PASS, exit 0, cinque controlli veri, 36 citazioni valide |
| `cargo test --locked --offline --no-default-features --features embedded-bundle --test cad_progressives exact_old_quarter_retry_after_later_updates_does_not_publish_again -- --exact` | PASS, exit 0, 1 test |
| idem `--test history_existence report_abort_cas_and_repeat_approval_preserve_the_exact_unit` | PASS, exit 0, 1 test |
| idem `--test session_approval storage_failure_and_ambiguous_commit_require_explicit_read_only_resolution` | PASS, exit 0, 1 test |
| Negativi dell'oracle (worktree usa e getta): riga `session.rs:1151` alterata; una riga in testa a `cli/historical.rs`; `resolve_outcome` tolto da `preview_branch_calls` | exit 1; falsi rispettivamente `citations` (1151), `citations` (361, 370, 426, 288), `probe_scope` |

I test vanno lanciati dalla radice di un checkout che contiene `target/`: i
test creano lì le cartelle temporanee. Senza, falliscono con `NotFound` prima
di qualsiasi asserzione.

## Chiusura

Review Codex round 1 CHANGES_REQUESTED (R1 MAJOR, R2 MINOR), round 2
**APPROVED** su `b02ea6c` (`lintra-review-handoffs/U-CAD-01-CODEX-REVIEW.md`),
con una nota editoriale: le citazioni sono 36, non 37, corretto qui.
Integrazione autorizzata dall'autore il 7 dicembre: fast-forward di
`integration` da `3113962` a `b02ea6c`, nessun push. **DONE**; G-CADUI0 PASS
documentale di scope. G-CADUI1..3, G-SIOC1, G-OPS e G-REL restano aperti.
