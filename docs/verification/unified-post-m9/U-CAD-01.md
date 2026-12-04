# U-CAD-01 — Scope storico Tauri

Data 4 dicembre 2026. Stato: **IN_REVIEW** (non DONE). Gate G-CADUI0.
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
| Approvazione | `approve_reviewed(&review, token, publish_reports)` | `historical_validation.rs:152` |
| Storico | `PersistentContextRepository`: `load_current_snapshot`, `load_snapshot`, `load_submission`, `load_submission_page`, `load_history_facts`, `current_generation` | `persistence/mod.rs:303` |

L'adapter non apre transazioni (`begin_transaction`), non scrive nello
storico e non ricostruisce identità: l'unica scrittura è `approve_reviewed`.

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
- Gli esiti CAS (`already_committed`, `commit_outcome_unknown`, conflitto)
  vengono mostrati come li dà il core; nessun retry automatico.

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
| Pubblicazione dei report all'approvazione | `approve_reviewed` pubblica tramite callback prima del commit; va collegata allo spool e all'export dell'app | U-CAD-06 |
| DTO e paging dello storico | Tutte le letture rispondono su SQLite; manca il DTO | U-CAD-07 |

## Cosa NON fa

- Non modifica core, adapter, frontend, schemi o test; non aggiunge
  operazioni IPC.
- Non dichiara G-CADUI0 PASS: il gate si chiude con la review e
  l'integrazione.
- Non autorizza dati reali e non dichiara l'app pronta per i colleghi.

## Verifiche

| Verifica | Esito |
|---|---|
| `docs/verification/unified-post-m9/U-CAD-01-evidence/run_probe.sh <out> <target>` | PASS: compila ed esegue la sonda su `3113962`; worktree temporaneo rimosso |
| `python3 docs/verification/unified-post-m9/U-CAD-01-evidence/scope_oracle.py <out>` | PASS, exit 0, cinque controlli veri |
| Casi negativi dell'oracle (worktree usa e getta): `dialog:default` aggiunto alla capability; una riga in testa a `snapshot_validation.rs`; producer del profilo CAD cambiato nel JSON della sonda | falsi rispettivamente `tauri_permissions_minimal`, `citations`, `probe_scope` |
| Caso negativo della sonda: richiesta snapshot passata a `validate_text` | non compila (`expected HistoricalTextValidationRequest, found HistoricalSnapshotValidationRequest`), nessun output |
| `python3 scripts/check_unified_plan.py`, `git diff --check`, link relativi | PASS |
| Suite Rust/Node, CI | NOT_RUN: nessun file di prodotto cambiato |

## Prossima task READY

Dopo l'integrazione: **U-CAD-02** (DTO storici e preview non forgiabile,
G-CADUI1). Già disponibili U-OPS-03, U-NORM-04 e U-PERF-02. U-CAD-03 richiede
anche U-OPS-05 (DONE).

## Rischi residui

- La sonda verifica tipi e letture su un archivio vuoto, non un flusso CAD
  completo: quello è coperto dai test del core (`tests/cad_history_runtime.rs`)
  e andrà provato nell'app in U-CAD-08.
- `adapter_has_no_historical_code` fotografa lo stato prima di U-CAD-02 e
  diventerà falso per costruzione.
- Le citazioni valgono per `3113962`; l'oracle le ricontrolla.
