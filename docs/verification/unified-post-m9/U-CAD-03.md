# U-CAD-03 — Preflight di archivio, chiave e namespace

Data 7 dicembre 2026. Stato: **DONE** (review Codex round 5 APPROVED su
`ee68313`, integrazione autorizzata). Gate G-CADUI1 NOT_VERIFIED,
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
| Identità unica | archivio legato alla chiave che l'ha verificato (nuova chiave lo fa cadere); stesso Key ID con byte diversi → `key_mismatch`; `archive_ref` nonce nuovo a ogni verifica; il file della chiave non è mai un input ordinario, neppure dopo un cambio di chiave o tramite hard link su Windows, né una destinazione dell'export, neppure caricandola durante un export (rework R1-01, R2-01, R3-01, R3-02, R4-01); `key_and_archive_are_verified_by_the_core_and_no_path_crosses`, `the_key_file_is_never_an_ordinary_input` |
| HMAC verificati | `open` verifica l'audit HMAC; `preflight_snapshot` lo riverifica prima di leggere la generazione; test core `snapshot_preflight_rejects_a_foreign_key_…` |
| Nessun path arbitrario dal JS | nessun DTO ha un campo percorso (decoder esatti, test Rust, fuzz e Node); dialoghi aperti da Rust; nessun percorso nelle risposte (test che cerca la cartella temporanea nell'output); operazioni `history_archive_create/open`, `history_key_load` non registrate |

## Rework round 1

Rapporto Codex `U-CAD-03-CODEX-REVIEW.md`: CHANGES_REQUESTED. Entrambi i
rilievi sono fondati e corretti.

**R1-01 BLOCKER, il file della chiave poteva diventare un input ordinario.**
Con la chiave caricata, lo stesso file scelto nel dialogo degli input veniva
letto, eseguito e finiva a frammenti nei diagnostici e nei report.

Correzione: il file della chiave è riconosciuto con la regola d'identità che
l'export già usa per gli input. È esposta nel core come `ProtectedInput::names`:
stesso percorso canonico (catturato o corrente) e, su Unix, stesso dispositivo
e inode, quindi anche gli hard link. Il desktop la applica in tre punti, tutti
prima di qualsiasi lettura ordinaria:
- `plan_input_choose`: con una chiave caricata, quel file o un suo alias dà
  `IPC_INVALID_STATE` prima dell'anteprima; il piano resta quello di prima;
- `history_key_choose`: un file che è input del piano (bozza o preparato),
  della run corrente o dell'ultimo report è rifiutato con il nuovo motivo
  `key_is_input`, prima che il provider lo legga. I suoi byte possono già
  essere in diagnostici o report;
- `validation_start`: un input diventato alias della chiave dopo essere stato
  scelto blocca l'avvio con `IPC_INVALID_STATE`.

`Jobs` tiene ora i percorsi della run corrente (`input_paths`). Gli input
dell'ultimo report c'erano già (`Report::inputs`). `scope_paths` sostituisce
la chiusura duplicata in `Report::publish`.

Regressione `the_key_file_is_never_an_ordinary_input`:
- chiave caricata, poi la stessa come input, via symlink e via hard link
  (Unix): rifiutata, piano invariato, nessun input assegnato;
- input preparato e poi sostituito da un symlink alla chiave: avvio rifiutato
  (Unix);
- input preparato e poi scelto come chiave: `key_is_input`;
- dopo una run su quel file e con un piano nuovo senza input:
  `key_is_input`, grazie all'ultimo report;
- una chiave estranea resta accettata.

Il core ha il test `a_captured_file_is_named_by_its_aliases_only`.

Mutazioni, ognuna colta dalla regressione e poi ripristinata e ricompilata
(`r1-mutation-*.log`, `r1-restored*.log`):
- `is_key` sempre falso;
- controllo `key_is_input` disattivato;
- guardia di `validation_start` disattivata.

**R1-02 MAJOR, la fixture non compilava su Windows.** La fixture importava
`std::os::unix` senza guardia. Ora segue lo schema dei test CLI del core, già
qualificato sulla CI Windows: la cartella privata la crea
`SQLitePersistenceAdapter::create` con un provider di bootstrap (ACL privata su
Windows, 0700 su Unix). Il file della chiave ne eredita l'ACL; su Unix ha
`mode(0o600)` sotto `#[cfg(unix)]`. Restano solo su Unix i controlli che
dipendono dai bit dei permessi o da `symlink`:
- cartella 0755 → `archive_unsafe`, cartella 0700 vuota → `archive_missing`;
- alias e sostituzione con symlink della regressione R1-01.

I test HMAC, preflight, `key_mismatch`, `key_inside_archive`, `key_is_input`
e input chiave diretto restano su tutti i target.

Prova mirata: il corpo di `Files::key_file`, estratto dal sorgente (unica
sostituzione: la chiamata al core), compila con
`rustc --target x86_64-pc-windows-gnu --emit metadata`, exit 0
(`windows-fixture-probe.rs`). Ogni `std::os::unix` aggiunto nel desktop sta
dentro `#[cfg(unix)]`. Non è una build Windows: quella resta alla CI remota.

## Rework round 2

Rapporto Codex round 2 (`U-CAD-03-CODEX-REVIEW.md`): CHANGES_REQUESTED.
Entrambi i rilievi sono fondati e corretti.

**R2-01 BLOCKER, una scelta di chiave rifiutata toglieva la protezione al
vecchio file.** `history_key_choose` azzera la chiave attiva prima di
controllare il file nuovo, e `is_key` guardava solo la chiave attiva. Dopo una
scelta fallita, o dopo un'altra chiave, il vecchio file tornava accettabile
come input e i suoi frammenti arrivavano a diagnostici e report.

Correzione: `Preflight` tiene l'identità (`ProtectedInput`) di ogni file
caricato con successo come chiave nell'istanza, e `is_key` le controlla
tutte. L'elenco cresce solo con file distinti scelti dall'utente nel dialogo
nativo. Le guardie del round 1 restano: scelta dell'input, avvio della run,
`key_is_input`. Un file rifiutato dal provider non è una chiave e non entra
nell'elenco.

La regressione `the_key_file_is_never_an_ordinary_input` ora, dopo aver
caricato la chiave, sceglie un percorso inesistente (`key_unavailable`, chiave
`null`), poi carica un'altra chiave. Il vecchio file e la nuova chiave sono
entrambi rifiutati come input. La guardia di avvio (Unix) gira dopo il cambio
e quindi copre anche una chiave non più attiva.

Mutazioni, entrambe colte dalla regressione (`src/configuration.rs:1058`),
poi sorgente ripristinato e verificato con `cmp`
(`r2-mutation-*.log`):
- `is_key` limitato alla chiave attiva (comportamento del round 1);
- elenco svuotato a ogni scelta di chiave.

**R2-02 MAJOR, `unused_mut` nel test su Windows.** `let mut aliases` era
modificato solo nel ramo `#[cfg(unix)]`. Ora l'elenco è costruito per target,
senza `mut`: solo la chiave fuori da Unix, chiave, symlink e hard link su Unix.

Prova mirata come quella di Codex: il blocco estratto dal sorgente compila con
`rustc --edition 2024 --emit metadata -D warnings` per
`x86_64-pc-windows-gnu` e `x86_64-unknown-linux-gnu`, exit 0. Lo stesso
blocco preso da `e78dd62` dà ancora `unused_mut`, exit 1, quindi la prova
distingue i due casi (`r2-windows-alias-*.log`). Gli altri blocchi
`#[cfg(unix)]` del desktop non lasciano variabili usate solo su Unix. Non è
Clippy Windows: quello resta alla CI remota.

## Rework round 3

Rapporto Codex round 3 (`U-CAD-03-CODEX-REVIEW.md`): CHANGES_REQUESTED.
R2-01 e R2-02 risultano chiusi; entrambi i nuovi rilievi sono fondati e
corretti. Commit `fd032c4`.

**R3-01 BLOCKER, un export ordinario poteva sovrascrivere il file della
chiave.** Codex ha caricato come chiave un file chiamato `hmac.jsonl` e l'ha
scelto come destinazione di un export JSONL: dopo la conferma di
sostituzione, i 32 byte erano rimpiazzati dal report. Il provider non guarda
il nome del file.

Correzione: l'export protegge come destinazioni, oltre agli input della run,
i file caricati come chiave nell'istanza. `Exports::dispatch` riceve
`Preflight::secrets` a ogni chiamata e li aggiunge a `protected_inputs` del
core, sia in `export_prepare` sia in `export_execute`: il preflight del core
li ricontrolla prima di scrivere, quindi anche una chiave caricata dopo la
preparazione blocca l'esecuzione. Il preflight confronta report e file di
riepilogo con percorso canonico e identità, come per gli input. I controlli
di sovrascrittura e di destinazione condivisa restano invariati.

**R3-02 BLOCKER, su Windows un hard link alla chiave non era un alias.**
`ProtectedInput` non catturava l'identità fuori da Unix. Ora la legge anche su
Windows: numero di serie del volume e indice del file con
`GetFileInformationByHandle`, come fanno già il provider della chiave e
`resource_budget`. L'handle non chiede accesso ai dati e condivide tutto,
quindi funziona anche su un file aperto altrove e su una cartella. Su ReFS
l'indice a 64 bit può non essere univoco: due file diversi possono sembrare lo
stesso, e il caso finisce in un rifiuto in più, mai in un alias perso. La
regola vale anche per la protezione degli input nell'export, che su Windows
ora riconosce gli hard link.

Regressioni:
- `the_key_file_is_never_an_ordinary_input`:
  - l'hard link creato dopo il caricamento è un alias su tutti i target,
    mentre il symlink resta su Unix;
  - export preparato verso un file poi caricato come chiave: l'esecuzione
    termina `failed`, nessun file pubblicato;
  - chiave che coincide con il file di riepilogo del report scelto:
    `destination_not_allowed`, report non creato;
  - chiave precedente, non più caricata: ancora `destination_not_allowed`;
  - i byte di tutte le chiavi restano identici.
- Core: `a_captured_file_is_named_by_its_aliases_only` e
  `hard_links_deleted_and_never_resolved_inputs_are_handled_closed` girano ora
  anche su Windows.

Mutazioni, entrambe colte, poi sorgente ripristinato e verificato con `cmp`
(`r3-mutation-*.log`):
- `Configuration::export` passa un elenco vuoto: l'export preparato prima
  della chiave riesce;
- `export_execute` protegge solo gli input della run: stesso esito.

**Finestra fra avvio e apertura dell'input (Codex round 3, §8).** Il controllo
di `validation_start` e l'apertura del file nel worker non sono atomici. Per
infilare un alias della chiave in quell'intervallo serve poter scrivere nella
cartella dell'input. Lo può fare l'utente stesso, o un processo con i suoi
permessi, che però legge già la chiave direttamente: il file è privato
(0600, ACL privata) proprio per quell'utente. La finestra quindi non dà
accesso a nulla che l'attore non abbia già. Le guardie servono a evitare che
la chiave diventi input o destinazione per errore, non a fermare un processo
con gli stessi permessi. Chiuderla del tutto richiede il controllo
d'identità sul file già aperto dal worker del core, fuori da questo scope. La
decisione resta all'autore.

## Rework round 4

Rapporto Codex round 4 (`U-CAD-03-CODEX-REVIEW.md`): CHANGES_REQUESTED. R3-02
chiuso con le prove native; R3-01 chiuso prima di `export_execute`. Il nuovo
rilievo è fondato e corretto.

**R4-01 BLOCKER, una chiave caricata durante l'export veniva accettata e poi
sovrascritta.** `export_execute` passa al worker una copia dei file protetti,
fissata in quel momento. Codex ha avviato un export XLSX verso `hmac.xlsx`,
non ancora chiave. Mentre l'export era `writing` ha caricato quel file come
chiave e il caricamento è riuscito. Poi il worker l'ha sostituito con il
report.

Correzione: finché un worker di export può ancora scrivere,
`history_key_choose` risponde `IPC_BUSY` prima di aprire il dialogo. Le due
operazioni sono così serializzate. Lo stato dello slot desktop è sotto un
unico lock, tenuto anche mentre il dialogo della chiave è aperto, quindi
nessun export parte nel frattempo. `Exports::writing` legge prima l'esito del
worker: un export finito o annullato non blocca più nulla. Le correzioni dei
round precedenti restano invariate: chiave già nota a `export_prepare`, chiave
caricata fra preparazione ed esecuzione, chiavi precedenti, file di
riepilogo, alias.

Per tenere il worker in `writing` in modo deterministico, i test hanno un
aggancio `#[cfg(test)]` (`Exports::hold`): il worker aspetta un segnale prima
di scrivere. Il codice compilato fuori dai test non cambia.

Regressione `the_key_file_is_never_an_ordinary_input`, export verso
`running/hmac.jsonl` fermo in `writing`:
- `history_key_choose` su quel file: `IPC_BUSY`;
- dopo `export_cancel`, con il worker ancora vivo: ancora `IPC_BUSY`;
- export annullato: file ancora con i 32 byte originali;
- secondo export, completato: `succeeded`, su un file che non è mai
  diventato chiave;
- a export concluso una chiave nuova si carica: nessun blocco permanente.

Mutazioni, entrambe colte, poi sorgente ripristinato e verificato con `cmp`
(`r4-mutation-*.log`):
- guardia disattivata: la chiave viene accettata durante `writing`;
- blocco finché esiste un job, anche concluso: dopo il primo export nessuna
  chiave si carica più.

La modifica non dipende dalla piattaforma. La prova Windows del round 3 vale
per `fd032c4`. Su questo delta non ho rifatto la VM (NOT_RUN).

## Verifiche

Locali, Linux, rieseguite tutte sul sorgente del rework round 4, con gli exit
code letti subito dopo ogni comando (`r4-ci.summary`; round precedenti:
`r3-ci.summary`, `r2-ci.summary`, `r1-ci.summary`). Log in `~/.cache/lintra-u-cad-03-tmp/`.
Comandi completi ed exit code nel handoff `lintra-review-handoffs/U-CAD-03.md`.

| Verifica | Esito |
| --- | --- |
| Core: `cargo fmt --all --check`, clippy `-D warnings` (default e `--all-features`), test del workspace (default, `--all-features`, `--no-default-features`) | PASS, tutti exit 0; `history_existence` 23/23; `a_captured_file_is_named_by_its_aliases_only` e `hard_links_deleted_and_never_resolved_inputs_are_handled_closed` PASS |
| Desktop (comandi di `desktop.yml`, job Linux, stessi `RUSTFLAGS`): fmt, test, clippy `--all-targets -D warnings`, build | PASS; test 115 passati (114 del round 1 più la regressione R1-01, estesa per R2-01, R3-01/02 e R4-01), 4 ignorati già esistenti, nessun warning |
| `cargo xtask verify-artifact --product desktop` | PASS (`artifact_verified=true`) |
| `tests/native_smoke.py` su Wayland (`xvfb-run` assente) | PASS (`NATIVE_DESKTOP_SMOKE_PASS`) |
| `npm run lint`, `npm test`, `npm run build` | PASS; Node 214/214 |
| `docs/migration/ipc-v1/verify_*.py` | 7 PASS; `verify_full_contract.py` FAIL, exit 1, preesistente (anche su `integration` `792ceee`, vedi U-CAD-02) |
| `check_unified_plan.py`, `check_workspace.py`, unittest di `scripts/tests`, `git diff --check` | PASS |
| `cargo check` per `x86_64-pc-windows-gnu` | NOT_RUN: il build script di `libsqlite3-sys` richiede `x86_64-w64-mingw32-gcc`, assente (round 1) |
| Prova mirata R1-02: `rustc --target x86_64-pc-windows-gnu --emit metadata` sul corpo di `Files::key_file` | PASS, exit 0 (non è una build Windows) |
| Prova mirata R2-02: `rustc --edition 2024 --emit metadata -D warnings` sul blocco degli alias, `x86_64-pc-windows-gnu` e Linux | PASS, exit 0; il blocco di `e78dd62` dà `unused_mut`, exit 1 (non è Clippy Windows) |
| Prova mirata Windows 11 del round 3, su `fd032c4` (VM `Windows11-Lintra-Test`, account standard, toolchain 1.99.1 MSVC, `git archive fd032c4` in un root nuovo, hash verificati dopo il trasferimento): `cargo test --lib -- report::export::tests` del core; `cargo test` desktop con i flag di `desktop.yml` filtrato su `key_file_is_never` e `history::preflight`; `cargo clippy` desktop `--all-targets -D warnings` | PASS, tre exit 0, `CHECK_DONE`: core 4/4 (compresi i due test degli hard link), desktop 3/3 (`the_key_file_is_never_an_ordinary_input` con hard link ed export), Clippy senza warning. VM poi riportata allo snapshot `LINTRA-P8-04-PRETEST-20261202` |
| Suite completa Windows MSVC, CI remota, riproducibilità | NOT_RUN: push non autorizzato |

## Oracle precedenti

Non modificati, fotografano la loro base. `U-CAD-01-evidence/scope_oracle.py`
sul branch:
- `adapter_has_no_historical_code` falso, come già con U-CAD-02;
- `citations` falso: le righe citate in `snapshot_validation.rs`,
  `historical_validation.rs`, `tests/history_existence.rs` e `native_picker.rs`
  si spostano per le modifiche di questa task. Nessuna citazione punta a codice
  rimosso.

## Limiti e rischi

- Fra il controllo di `validation_start` e l'apertura degli input da parte del
  worker resta una finestra: un input sostituito proprio in quell'istante non
  viene riverificato. Qualificata sopra (rework round 3); non è un'eccezione
  approvata.
- Su ReFS l'indice del file a 64 bit può non essere univoco: il rischio è un
  rifiuto in più, non un alias perso.

- Codice Windows del dialogo delle cartelle non compilato né eseguito in
  locale: serve la CI remota (NOT_RUN).
- Il dialogo nativo reale non è guidato dai test: i test usano dialoghi finti
  che restituiscono percorsi di fixture.
- `base_generation` può cambiare fra preflight e run; la review della run la
  riporta di nuovo (U-CAD-02).
- Nessuna UI: la presentazione del preflight arriva con U-CAD-04/05.

## Chiusura

Review Codex round 5 **APPROVED** su `ee68313`: R4-01 risolto, nessun nuovo
BLOCKER, MAJOR o MINOR; R1-01/02, R2-01/02 e R3-01/02 restano chiusi.
Verifiche indipendenti di Codex: harness dei moduli nativi 18 PASS, Node 7/7,
probe di produzione `key-export-probe` (anche `--late-key`) e
`key-export-running-probe` PASS, `verify_contract.py` e `git diff --check`
PASS. La prova Windows 11 mirata su `fd032c4` è stata verificata da Codex
nella provenienza; non copre il delta `ee68313`, che non dipende dalla
piattaforma.

Restano:
- NOT_VERIFIED: sostituzione esterna di un input fra `validation_start` e
  l'apertura nel worker (qualificata nel rework round 3, nessuna eccezione
  di sicurezza approvata);
- `verify_full_contract.py` FAIL preesistente, fuori dalla CI e dallo scope;
- CI remota, suite Windows completa, riproducibilità e dialogo reale delle
  cartelle NOT_RUN.

Integrazione autorizzata dall'autore il 7 dicembre: fast-forward di
`integration` da `792ceee` a `ee68313`, nessun push.

## Prossima task

U-CAD-04 (dipende da U-CAD-03, ora DONE).
