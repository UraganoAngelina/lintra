# U-UI-02 — Scorecard LocalOnly/Full e handoff a CAD

Data 4 dicembre 2026. Stato: **DONE** (4 dicembre): review Codex round 1 su
`63de35a` con R1 MAJOR corretto in `f08323b`, round 2 APPROVED su `f08323b`
(`lintra-review-handoffs/U-UI-02-CODEX-REVIEW.md`); integrazione autorizzata
con fast-forward di `integration`. Prerequisito
T-MIG-P9-07 DONE (chiusura `f8a29eb`, G-MIG-9 PASS). Branch `work/U-UI-02` da
`integration` `f8a29eb`, worktree `/home/alberto/Desktop/LINTRA/lintra-u-ui-02`.
Task di analisi: consegna una scorecard verificata da un oracle e l'handoff a
CAD. Nessun file di prodotto cambia.

Fonti:
- prompt `PROMPT_ATOMICI/INTEGRAZIONE_39/U-UI-02.md` (acceptance: «Parità
  reale e installer qualificati, handoff a CAD senza dichiarare
  collega-ready»);
- `MASTER_PLAN_UNIFICATO.md` §2 (risultato d'uso finale, punto 3 CAD storico),
  §6 punto 7 (CAD escluso dalle 89 task, G-REL richiede MM9 e G-CADUI3), §7 e
  §9 (gate G-CADUI0..3, U-CAD-01..09);
- `PROMPT_ZERO_AGENT.md` punto 5 (niente approvazione da CLI audit-only con
  flag artificiale);
- [G-MIG-9](G-MIG-9.md), [T-MIG-P9-01](T-MIG-P9-01.md) (matrice LocalOnly),
  [T-MIG-P9-08-FULL-SIGNOFF](T-MIG-P9-08-FULL-SIGNOFF.md),
  [T-MIG-P9-06](T-MIG-P9-06.md), [U-OPS-02](U-OPS-02.md),
  [U-OPS-04](U-OPS-04.md), [U-OPS-05](U-OPS-05.md);
- `docs/HISTORICAL_CLI.md`, `docs/LOCAL_DATA_INVENTORY.md`, codice del core
  (`src/application`, `src/persistence`, `src/cli/historical.rs`) e dell'app
  (`apps/lintra-desktop/src/ipc.ts`, `src-tauri/src`).

## Esito

- **Parità reale:** LocalOnly e Full sono firmati e valgono sul codice finale
  `39c1ffa` (app `0.1.1-rc.5`). Le righe della matrice di scope ancora aperte
  sono SIOC cross-run (12), CAD storico (13) e backup/restore (15), ciascuna
  con il suo task.
- **Installer qualificato:** l'installer NSIS rc.5 (`d388ce9f…`) è quello
  della CI Desktop 47354781681 ed è stato installato offline nella VM
  Windows 11 (P9-06); ciclo a due account e disinstallazione in P8-04.
- **Handoff a CAD:** sotto, con il punto di partenza verificato (l'app non
  ha nessuna operazione storica) e la mappa delle API del core per
  U-CAD-01..09.
- **Non collega-ready:** G-CADUI0..3, G-SIOC1, G-OPS0/1/2, G-PERF e G-REL
  restano NOT_VERIFIED, le nove U-CAD sono NOT_STARTED.

L'oracle [scorecard_oracle.py](U-UI-02-evidence/scorecard_oracle.py)
ricalcola questi fatti dal repository ed esce con 1 se uno non vale; output
in [scorecard-oracle.json](U-UI-02-evidence/scorecard-oracle.json).

| Controllo dell'oracle | Cosa verifica |
|---|---|
| `full_scorecard_final_sha` | scorecard Full di P9-06 su `39c1ffa`, worktree pulito, Linux PASS, 18+13+13 righe PASS; test Full della CI Windows 31/31. Dal 29 dicembre 2026 (T-UR-225) le righe devono essere quelle dell'inventario di `39c1ffa` ([full_rows.py](U-UI-02-evidence/full_rows.py)). Dal 30 dicembre (T-UR-227) il riepilogo Windows deve anche venire dai due job MSVC riusciti di `39c1ffa` in `final-ci-runs.json`, con i digest dei log archiviati |
| `localonly_sources_identical` | nessun sorgente di core, app, schemi, bundle o golden cambiato fra `2edfe80` (firma LocalOnly) e `39c1ffa` |
| `installer_digest_consistent` | digest dell'installer uguale nella ricevuta CI, in `SHA256SUMS-artifacts` e nel record d'installazione della VM |
| `product_unchanged_since_final` | dopo `39c1ffa` solo documentazione. Dal 30 dicembre (T-UR-228) una rinomina conta anche per il percorso che rimuove |
| `ipc_has_no_historical_operation` | le 32 operazioni del client (`RequestPayloads` in `ipc.ts`) sono tutte gestite dall'adapter e nessuna, né alcun ramo dell'adapter, riguarda storico, archivio, snapshot, approvazione, namespace, origini, consenso o commit |
| `not_colleague_ready` | nello stato unificato G-MIG-9 è PASS, i gate CAD/SIOC/OPS/PERF/REL sono NOT_VERIFIED e U-CAD-01..09 sono NOT_STARTED |
| `cad_handoff_map` | ogni file:riga citato dall'handoff (29) contiene il simbolo indicato; la riga «Preview snapshot CAD» parte da `validate_snapshot` e non da `validate_text`; `validate_snapshot` non ha chiamanti di produzione in `src` e `apps`; la CLI storica chiama `validate_text` e non `validate_snapshot` |

## Scorecard sul codice finale `39c1ffa`

Righe di [MIGRATION_SCOPE_PARITY](../../unified-post-m9/MIGRATION_SCOPE_PARITY.md), come nella matrice di
P9-01. LocalOnly: firma su `2edfe80`, sorgenti identici. Full: firma
dell'autore su `2baa48d` riusata con nuova esecuzione su `39c1ffa` (P9-06).

| # | Capacità | LocalOnly | Full | Aperto in |
|---|---|---|---|---|
| 1 | Catalogo e bundle | PASS (P9-01) | PASS (P9-08, P9-06) | — |
| 2 | Input e preview | PASS | PASS | — |
| 3 | Adapter = invocazione diretta Rust | PASS | PASS (golden SIOC Full, XLSX = CLI) | — |
| 4 | Full multi-tracciato | — | PASS | — |
| 5 | Parametri Full | — | PASS | — |
| 6 | Due passate, progresso, annullamento | PASS | PASS | — |
| 7 | Risultati e filtri | PASS | PASS | — |
| 8 | Dettaglio, guida, domini | PASS | PASS | — |
| 9 | Export e summary | PASS | PASS | share reale non provato |
| 10 | Soft budget | PASS | PASS | — |
| 11 | Namespace, Unknown, Partial | PASS | PASS | — |
| 12 | SIOC D11 cross-run nella UI | FUORI | FUORI | U-NORM-04/05, G-SIOC1 |
| 13 | CAD83/C1/L1 e storico | FUORI | FUORI | U-CAD-01..09, G-CADUI0..3 |
| 14 | Dati per account | PASS con limite | PASS con limite | U-OPS-03 (root di archivi, report, spool nell'app) |
| 15 | Backup/restore, recovery | FUORI | FUORI | U-OPS-06/08, G-OPS2; nessun backup alla prima distribuzione (decisione del 3/12) |
| 16 | Installer, update, uninstall | PASS con limite | PASS con limite | — |

Limiti che restano veri su questa scorecard (dettaglio in G-MIG-9):
- campagna nativa LocalOnly a 80 scenari su `2edfe80`, non ripetuta;
- Full nativo su Windows 11 l'ultima volta in P7-09; su `39c1ffa` solo i
  31 test MSVC della CI;
- rc.5 in Windows 11: installazione e aggiornamento offline, non l'intero
  ciclo a due account (quello è di P8-04, rc.3/rc.4);
- solo fixture sintetiche, nessuna certificazione normativa.

## Handoff a CAD

### Punto di partenza

- L'app non espone nulla dello storico. Il client ha 32 operazioni IPC
  (configurazione, piano, validazione, budget, risultati, dettaglio,
  Informazioni, export); l'adapter non ne accetta altre (`UnknownOperation`).
  La firma Full di P9-08 esclude esplicitamente storico, approvazione,
  persistenza e cross-run.
- L'app non usa chiavi né archivi (`LOCAL_DATA_INVENTORY.md`, riga «Chiave
  comune»). La root target degli archivi per account è
  `%LOCALAPPDATA%/Lintra/archives`, da collegare in U-OPS-03.
- Il core ha due producer storici distinti (R1 della review):
  - **snapshot CAD**: `HistoricalValidationService::validate_snapshot`
    (`src/application/snapshot_validation.rs:28`) con
    `HistoricalSnapshotValidationRequest` (`:8`: `validation`,
    `proceed_consent`, `origins`). Risolve il profilo con
    `resolve_historical_snapshot` (`:53`) e lo compila con
    `compile_historical_snapshot`. Nessun chiamante di produzione: lo usano
    solo i test (`tests/cad_history_runtime.rs:272`,
    `tests/history_existence.rs:211`). È l'ingresso richiesto da
    `MIGRATION_SCOPE_PARITY.md` per i profili snapshot CAD;
  - **audit/cross-run**: `validate` e `validate_text`
    (`src/application/historical_validation.rs:225,241`) risolvono con
    `resolve_historical_validation` (`:288`); il compilatore audit/cross-run
    rifiuta una policy snapshot (`compile_history_bytes`,
    `src/schema/historical.rs:167`). Su un profilo CAD danno un errore prima
    della preview.
- La CLI `lintra history preview` (`docs/HISTORICAL_CLI.md`) chiama solo
  `validate_text` (`src/cli/historical.rs:276`): è audit-only e non copre il
  flusso snapshot CAD. Non va usata come modello del percorso CAD né
  «promossa» con un flag (`PROMPT_ZERO_AGENT.md` punto 5).
- Test del flusso CAD: `tests/cad_*.rs`, `tests/history_existence.rs`,
  `src/schema/cad_golden_tests.rs`; persistenza in `tests/persistence_*.rs`.

### API del core da riusare

| Bisogno | Dove nel core | Nota per la UI |
|---|---|---|
| Aprire archivio e chiave | `FilePersistenceKeyProvider::load` (`src/persistence/key_file.rs:70`), `SQLitePersistenceAdapter::open` (`src/persistence/sqlite/mod.rs:186`); `history init/check` in `src/cli/historical.rs:85,98` | Percorsi scelti dal backend, mai dal JS; custodia e recovery della chiave in U-OPS-05 |
| Preview snapshot CAD | `HistoricalValidationService::validate_snapshot` con `HistoricalSnapshotValidationRequest` (`src/application/snapshot_validation.rs:28,8`) | Solo Full su flow, `submission_id` esplicito; esito `HistoricalValidationOutcome`, comune agli altri producer. Non `validate`/`validate_text`, che sono audit/cross-run |
| Review esatta | `HistoricalValidationPreview::review` → `HistoricalReview` (`src/application/historical_validation.rs:140`), `confirmation()` (`:119`, forma `APPROVE <revisione> <fingerprint>`), `base_generation`, `candidate_revision` | La conferma lega la decisione al candidato mostrato; il candidato resta un handle nel backend (U-CAD-02) |
| Approvazione con CAS | `approve_reviewed` (`src/application/historical_validation.rs:152`; uso CAD in `tests/cad_history_runtime.rs:287`); esiti `already_committed`, `commit_outcome_unknown` e conflitto CAS come li riporta la CLI (`src/cli/historical.rs:432`) | Nessun retry automatico di una scrittura ambigua, nessun rollback inventato |
| Origini C1, omissioni, consenso | In ingresso: campi `origins` (`HistoricalOriginAttestation`, `src/application/history_existence.rs:29`, da `from_document` `:51`) e `proceed_consent` (`MissingTraceProceedConsent`, `src/domain/persistence/consent.rs:10`) della richiesta snapshot. In review: `history_origins()` (`src/application/historical_validation.rs:170`, `HistoricalOriginReview`). Sessione: `absent_traces`, `with_proceed_consent` (`src/application/session.rs:520,530`) | PROCEED non equivale a Complete (U-CAD-04) |
| Audit storico | `HistoricalAuditService` (`src/application/history_audit.rs:132`), `HistoricalAuditSummary` | Diff in streaming, niente bulk nel JS |
| Consultazione storico | `PersistentContextRepository` (`src/persistence/mod.rs:303`): `load_current_snapshot`, `load_snapshot`, `load_submission`, `load_submission_page`, `load_history_facts`, `resolve_commit`, `current_generation` | La CLI non ha un comando di lettura: U-CAD-07 parte da qui, con paging Rust |

### Mappa verso U-CAD

| Task | Gate | Partenza |
|---|---|---|
| U-CAD-01 scope storico Tauri | G-CADUI0 | tabella sopra, a partire da `validate_snapshot`; decide funzioni library e permessi, senza copiare norme in Rust dell'adapter o nel JS |
| U-CAD-02 DTO e preview non forgiabile | G-CADUI1 | handle del candidato nel backend, DTO versionati entro IPC v1 (1 MiB, profondità 32) |
| U-CAD-03 preflight archivio, chiave, namespace | G-CADUI1 | `key_file.rs`, `SQLitePersistenceAdapter::open`, U-OPS-05; nessun percorso arbitrario dal JS |
| U-CAD-04 origini C1, omissioni, consenso | G-CADUI1 | `origins` e `proceed_consent` di `HistoricalSnapshotValidationRequest`; `history_existence.rs`, `consent.rs` |
| U-CAD-05 preview e gating Unknown/Partial | G-CADUI2 | `validate_snapshot` → `HistoricalValidationOutcome`; un Partial/Unknown non è approvabile |
| U-CAD-06 review e commit CAS | G-CADUI2 | `review`, `confirmation`, `approve_reviewed`; export secondo U-OPS-04 |
| U-CAD-07 lettura storico e isolamento account | G-CADUI2 | `PersistentContextRepository`; root per account di U-OPS-03 |
| U-CAD-08 end-to-end T1/T2/T3 | G-CADUI3 | `tests/cad_*.rs` come oracoli; due namespace, annullamenti L1, restart |
| U-CAD-09 gate CAD UI finale | G-CADUI3 | CI Windows/Linux, disclosure delle capability |

### Vincoli che l'handoff non allenta

- Norme e storicizzazione solo nel core; il frontend mostra e raccoglie
  decisioni.
- Nessun default che approvi o completi un Partial/Unknown; nessuna
  approvazione attivata da un flag su un percorso audit-only.
- CAS, snapshot immutabili, replay e golden canonici invariati; errore
  tecnico distinto da violazione.
- Chiave mai nel JS, nei log o nei report; IPC v1 senza dati massivi.
- Solo fixture sintetiche.

## Review Codex

Round 1 su `63de35a`: un MAJOR (R1). L'handoff indicava
`validate`/`validate_text` come preview storica e la CLI come utente del
flusso completo. Verificato sui sorgenti: quei due ingressi risolvono il
profilo con `resolve_historical_validation` e il compilatore audit/cross-run
rifiuta una policy snapshot (`src/schema/historical.rs:167`); il producer CAD
è `validate_snapshot`, che riceve origini e consenso e oggi è usato solo dai
test; la CLI chiama solo `validate_text`. Corretti il punto di partenza, la
tabella delle API (preview, origini e consenso) e le righe U-CAD-01/04/05;
aggiunto all'oracle il controllo `cad_handoff_map`.

## Cosa NON dichiara

- Non dichiara l'app pronta per i colleghi: mancano CAD storico, SIOC
  cross-run nella UI, root per account, backup/restore e G-REL.
- Non apre G-CADUI0 né implementa nulla di U-CAD-01.
- Non ripete prove: riusa quelle di P9-01, P9-06, P9-08 e P8-04 sullo stesso
  sorgente.

## Verifiche

| Verifica | Esito |
|---|---|
| `python3 docs/verification/unified-post-m9/U-UI-02-evidence/scorecard_oracle.py <out>` | PASS, exit 0, sette controlli veri |
| Caso negativo: in un worktree usa e getta, `history_preview` aggiunta a `RequestPayloads` e committata | exit 1: `ipc_has_no_historical_operation` e `product_unchanged_since_final` falsi |
| Casi negativi di `cad_handoff_map` (worktree usa e getta): riga della preview riportata a `validate`/`validate_text`; una riga inserita in testa a `snapshot_validation.rs` | falso in entrambi; nel secondo le cinque citazioni di quel file risultano errate, exit 1 |
| `python3 scripts/check_unified_plan.py` | PASS |
| `git diff --check`, link relativi del dossier | PASS |
| Suite Rust/Node, CI | NOT_RUN: nessun file di prodotto cambiato; le prove del codice finale sono di P9-06 |

## Prossima task READY

Dopo l'integrazione: **U-CAD-01** (dipende da U-UI-02 e U-OPS-02, DONE).
Già disponibili U-OPS-03 e U-NORM-04 (WAITING_INTEGRATION) e U-PERF-02.

## Rischi residui

- Le righe di codice citate nell'handoff valgono per `f8a29eb` (controllate
  da `cad_handoff_map`); U-CAD-01 le deve rileggere sulla propria base.
- L'oracle fotografa lo stato di U-UI-02: quando U-CAD-02 aggiungerà le
  operazioni storiche, `ipc_has_no_historical_operation` diventerà falso per
  costruzione. Riconosce un'operazione storica dal nome: un nome senza
  nessuna delle parole controllate non verrebbe visto.
