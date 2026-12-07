# U-CAD-03 — Preflight di archivio, chiave e namespace

Data 7 dicembre 2026. Stato: **IN_REVIEW**. Gate G-CADUI1 NOT_VERIFIED,
aggregato con U-CAD-04. Prerequisiti U-CAD-02 (chiusura `792ceee`) e U-OPS-05
DONE. Branch `work/U-CAD-03` da `integration` `792ceee`, worktree
`/home/alberto/Desktop/LINTRA/lintra-u-cad-03`.

Acceptance (prompt): «Identità unica e HMAC verificati; nessun path arbitrario
JS».

Fonti:
- prompt `PROMPT_ATOMICI/INTEGRAZIONE_39/U-CAD-03.md`; `MASTER_PLAN_UNIFICATO.md`
  §2 punto 3 e §7;
- [U-CAD-01](U-CAD-01.md) D-2, D-4 (nessun permesso Tauri nuovo), D-5;
  [U-CAD-02](U-CAD-02.md) e il contratto
  [HISTORY.md](../../migration/ipc-v1/HISTORY.md);
- D06 (Key ID non segreto, file di chiave locale);
- codice: `FilePersistenceKeyProvider::load`, `SQLitePersistenceAdapter::open`,
  `IdentityProtector::verify_audit`, `session::bind_snapshot_context`,
  `HistoricalValidationService::validate_snapshot`, la regola della CLI sulla
  chiave dentro l'archivio (`src/cli/historical.rs`), `native_picker.rs`.

## Decisione dell'autore

Il binding di namespace e periodo era interno al core (`pub(super)`). L'autore
ha scelto, il 7 dicembre, un'**API del core in sola lettura**:
`HistoricalValidationService::preflight_snapshot`. Esegue, con lo stesso
codice di `validate_snapshot`, i controlli che la run fa prima di leggere un
input:
- ID dell'invio;
- risoluzione storica dello schema e policy del profilo;
- binding di namespace e periodo;
- audit HMAC dell'archivio contro la chiave;
- generazione corrente del namespace.

Non legge input, non apre sessioni, non scrive. `validate_snapshot` e il
preflight condividono `snapshot_context`, quindi i due percorsi non possono
divergere.

## Cosa è stato fatto

**Core**
- `src/application/snapshot_validation.rs`: `HistoricalSnapshotPreflight
  {base_generation, year, quarter}` (`non_exhaustive`), `preflight_snapshot`,
  `snapshot_context` estratto da `validate_snapshot` senza cambiare ordine e
  classi d'errore.
- Export in `historical_validation.rs` e `lib.rs`.
- `tests/history_existence.rs`: lo schema di prova passa in
  `tests/support/history_schema.rs`, condiviso con i test del desktop. Due test
  nuovi:
  - il preflight riporta la base che la run osserva (`None`, poi `Some(1)` dopo
    un'approvazione, uguale a `base_generation` della review) e non scrive;
  - chiave estranea (`KeyMismatch`), ID d'invio rifiutati, parametri sconosciuti,
    mancanti o di tipo sbagliato, versione di schema diversa: le stesse classi
    d'errore della run.

**Desktop** (`apps/lintra-desktop/src-tauri/src/history/preflight.rs`, nuovo)
- Cinque operazioni additive di IPC v1, documentate in `HISTORY.md`:
  `history_archive_state`, `history_key_choose`, `history_archive_choose`,
  `history_namespace_parameters`, `history_namespace_check`.
- File della chiave e cartella dell'archivio si scelgono in dialoghi nativi
  aperti da Rust (`native_picker::pick`, cartella con `SelectFolder` su GTK e
  `FOS_PICKFOLDERS` su Windows, creazione di cartelle disattivata su GTK). Il
  renderer manda Key ID, riferimenti opachi, ID d'invio e valori tipizzati;
  non riceve mai un percorso.
- La chiave è verificata da `FilePersistenceKeyProvider::load`, l'archivio da
  `SQLitePersistenceAdapter::open` (header, integrità, audit HMAC contro la
  chiave). L'archivio è tenuto solo con la chiave che l'ha verificato: una
  nuova scelta della chiave lo fa cadere, una scelta rifiutata non lascia
  nulla. Una chiave dentro la cartella dell'archivio è rifiutata, come nella
  CLI.
- Ogni motivo di rifiuto corrisponde a un errore del core.
- Un archivio non viene mai creato qui: `create` richiede una cartella privata
  assente o vuota, che i dialoghi non garantiscono. La creazione resta al
  provisioning per account (U-OPS-03) o a `lintra history init`.
- `history.rs` registra il modulo; `configuration.rs` tiene lo stato del
  preflight per istanza, estrae `catalog_raw` (stessa acquisizione di
  `prepare_selection`) e `parameter_value` (stesso DTO di
  `plan_parameter_set`); `state.rs` aggiunge il dispatch e un test sul
  dispatcher reale; `main.rs` collega i dialoghi della finestra; fuzz a 39
  operazioni.
- Client TS in `ipc.ts`: tipi, allowlist, decoder stretti con motivi chiusi,
  controlli d'uscita (nessuna richiesta parte con un ID vuoto o un intero non
  decimale). Test Node in `tests/history.test.mjs`.

## Scoperta: uno schema CAD non diventa mai un piano

Il compilatore ordinario usato da `configuration_select` e dai piani Full
rifiuta `PersistenceAuditV1`, `PersistenceSnapshotV1`, `HistoryExistenceV1` e
`persistence_policy` («not supported by this compiler subset»). Solo
`resolve_historical_snapshot` li accetta. Il test del desktop lo fissa:
selezionare lo schema storico dà `IPC_TECHNICAL_FAILURE`.

Per questo il preflight del namespace parte dallo schema del catalogo
(`schema_ref`) e da valori tipizzati espliciti, non dal piano. U-CAD-05 dovrà
fare lo stesso per la run: il percorso Full attuale non può ospitarla.

## Criteri di accettazione

| Criterio | Evidenza |
| --- | --- |
| Identità unica | archivio legato alla chiave che l'ha verificato (nuova chiave lo fa cadere); stesso Key ID con byte diversi → `key_mismatch`; `archive_ref` nonce nuovo a ogni verifica; `key_and_archive_are_verified_by_the_core_and_no_path_crosses` |
| HMAC verificati | `open` verifica l'audit HMAC; `preflight_snapshot` lo riverifica prima di leggere la generazione; test core `snapshot_preflight_rejects_a_foreign_key_…` |
| Nessun path arbitrario dal JS | nessun DTO ha un campo percorso (decoder esatti, test Rust, fuzz e Node); dialoghi aperti da Rust; nessun percorso nelle risposte (test che cerca la cartella temporanea nell'output); operazioni `history_archive_create/open`, `history_key_load` non registrate |

## Verifiche

Locali, Linux, sul sorgente consegnato. Log in `~/.cache/lintra-u-cad-03-tmp/`.
Comandi completi ed exit code nel handoff `lintra-review-handoffs/U-CAD-03.md`.

| Verifica | Esito |
| --- | --- |
| Core: `cargo fmt --all --check`, clippy `-D warnings` (default e `--all-features`), test del workspace (default, `--all-features`, `--no-default-features`) | PASS, tutti exit 0; `history_existence` 23/23 |
| Desktop (comandi di `desktop.yml`, job Linux, stessi `RUSTFLAGS`): fmt, test, clippy `--all-targets -D warnings`, build | PASS; test 114 passati, 4 ignorati già esistenti |
| `cargo xtask verify-artifact --product desktop` | PASS (`artifact_verified=true`) |
| `tests/native_smoke.py` su Wayland (`xvfb-run` assente) | PASS (`NATIVE_DESKTOP_SMOKE_PASS`) |
| `npm run lint`, `npm test`, `npm run build` | PASS; Node 214/214 |
| `docs/migration/ipc-v1/verify_*.py` | 7 PASS; `verify_full_contract.py` FAIL, exit 1, preesistente (anche su `integration` `792ceee`, vedi U-CAD-02) |
| `check_unified_plan.py`, `check_workspace.py`, unittest di `scripts/tests`, `git diff --check` | PASS |
| `cargo check` per `x86_64-pc-windows-gnu` | NOT_RUN: il build script di `libsqlite3-sys` richiede `x86_64-w64-mingw32-gcc`, assente |
| Windows MSVC, CI remota, riproducibilità | NOT_RUN: push non autorizzato |

## Oracle precedenti

Non modificati, fotografano la loro base. `U-CAD-01-evidence/scope_oracle.py`
sul branch:
- `adapter_has_no_historical_code` falso, come già con U-CAD-02;
- `citations` falso: le righe citate in `snapshot_validation.rs`,
  `historical_validation.rs`, `tests/history_existence.rs` e `native_picker.rs`
  si spostano per le modifiche di questa task. Nessuna citazione punta a codice
  rimosso.

## Limiti e rischi

- Codice Windows del dialogo delle cartelle non compilato né eseguito in
  locale: serve la CI remota (NOT_RUN).
- Il dialogo nativo reale non è guidato dai test: i test usano dialoghi finti
  che restituiscono percorsi di fixture.
- `base_generation` può cambiare fra preflight e run; la review della run la
  riporta di nuovo (U-CAD-02).
- Nessuna UI: la presentazione del preflight arriva con U-CAD-04/05.

## Prossima task

U-CAD-04 (dipende da U-CAD-03), dopo review e integrazione.
