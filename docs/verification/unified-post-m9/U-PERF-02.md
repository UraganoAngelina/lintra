# U-PERF-02 — Profiling end-to-end e bridge React

Data 14 dicembre 2026. Stato: **IMPLEMENTATA, in attesa della review Codex**
(non DONE). Branch `work/U-PERF-02` da `integration` `02d393b`, worktree
`/home/alberto/Desktop/LINTRA/lintra-u-perf-02`. G-PERF resta NOT_VERIFIED
fino a review e integrazione.

Fonti lette: prompt atomico `INTEGRAZIONE_39/U-PERF-02.md`; master plan
(D13, riga U-PERF-02, G-PERF); `MIGRATION_PERFORMANCE_BUDGET.md` (P0-07);
`REPRESENTATIVE_WORKLOADS.md/.json` (U-PERF-01); dossier T-MIG-P7-04 e
T-MIG-P7-08 (misure precedenti e rilievi passati a U-PERF-02); AGENTS.md su
DEC-17 («nessuna nuova campagna/ottimizzazione automatica: prima profiling
reale CAD/SIOC e proposta autorizzata»).

## Decisioni dell'autore (14 dicembre)

- U-PERF-02 prima di U-NORM-04 (la scelta sul join 4.2→4.1 resta aperta).
- **Correzione della CLI dentro U-PERF-02**: il JSONL degli errori non
  bufferizzato (rilievo P7-04/P7-08) viene corretto qui.
- G-OPS2 PASS con limiti (registrato nello stato, fuori da questa task).

## Cosa restava da misurare

P7-04 e P7-08 hanno misurato bridge, CLI e binario nativo sul flusso
sintetico con la forma CAD, con i tempi per fase. Hanno lasciato a U-PERF-02:

1. il costo del **profilo CAD83 vero** (le sue regole, l'esecutore storico,
   preview e approvazione), che il desktop di allora non chiamava;
2. l'attribuzione dei **≈200 MiB** del motore Full sulla forma CAD;
3. la CLI 17–50 volte più lenta del desktop a parità di byte.

A questi si aggiunge il confronto con P7-08 per eventuali regressioni del
runtime cambiato dopo (G-MIG-8/9, U-CAD, U-OPS).

## Cosa cambia

| File | Modifica | Perché |
|---|---|---|
| `src/cli/command.rs`, `src/cli/historical.rs` | `JsonlSink` su `io::BufWriter` dello spool degli errori | Una scrittura di sistema per diagnostica; `finish()` già fa flush e riporta l'errore |
| `tests/jsonl_sink.rs` | `buffered_write_failures_surface_at_finish` | Un errore trattenuto nel buffer emerge da `finish`, mai come successo |
| `apps/lintra-desktop/src-tauri/src/state/cad_e2e/perf.rs` (solo test) | Banco CAD83: generatore della forma osservata, chiamata diretta e bridge, T1 e T2 | Punto 1 |
| `apps/lintra-desktop/src-tauri/src/state/perf.rs` (solo test) | `terminal_phases` registra VmRSS/VmHWM a ogni fase | Punto 2 |
| `apps/lintra-desktop/src-tauri/src/state/cad_e2e.rs` (solo test) | `mod perf`; attesa di `until` da 60 s a 1800 s | L'approvazione della forma osservata dura minuti |
| `docs/verification/unified-post-m9/U-PERF-02*` | Dossier, campagna, ricevute | Evidenze |

Nessuna modifica a regole, golden, contratti IPC, schemi, dipendenze o
workflow. L'unico codice di prodotto è la CLI (due righe).

### Banco CAD83 (`state/cad_e2e/perf.rs`)

- **Generatore.** Parte dai template pubblici di `tests/support/cad83_records.rs`
  e scrive la forma di REPRESENTATIVE_WORKLOADS: A 2.748, B1 2.825, C 45.104,
  D 137.249 record (187.926), larghezze del profilo, B2 vuoto. Per evento:
  un'anagrafica, una valutazione iniziale (01012026, come in `rows`), 77
  rivalutazioni nel trimestre, accessi e prestazioni distribuiti sugli
  eventi, ogni prestazione su un accesso del suo evento. Progressivi unici
  per evento in entrambi i trimestri. `counts.json` accompagna i file ed è
  l'oracolo della misura.
- **B2 vuoto, non assente.** Un tracciato assente richiede il consenso
  PROCEED e lascia la run non approvabile: l'approvazione non sarebbe
  misurabile. Il lavoro di validazione di B2 è nullo in entrambi i casi.
- **Diretta**: `HistoricalValidationService::validate_snapshot` e
  `approve_reviewed` come il worker (`history/run.rs`), sullo stesso bundle
  dell'operatore e su un archivio creato dal core; callback di export vuota.
- **Bridge**: la stessa run attraverso `AppState::handle` con i frame del
  client e i dialoghi nativi scriptati di `cad_e2e`; l'approvazione scrive i
  quattro file (report, riepilogo, audit, riepilogo di audit).
- **Oracolo prima del tempo.** Ogni run deve essere `completed_valid`, senza
  diagnostiche, non troncata, con tutti i record elaborati; il bridge
  verifica anche esito `committed` e riepilogo `VALID` dei file.
- **T1/T2.** T1 = primo trimestre su archivio vuoto. T2 = secondo
  trimestre sulla T1 approvata (non cronometrata) dello stesso archivio,
  dove C1 e invarianti dei progressivi leggono SQLite. Archivio nuovo a ogni
  ripetizione.
- Test sempre attivo `cad83_shape_generator_matches_the_counts_and_the_profile_accepts_it`:
  conteggi e larghezze alla scala osservata; a scala ridotta (12 eventi,
  197 record) T1 e T2 valide e approvate sia in diretta sia nel bridge.
  Tiene il generatore allineato alle regole CAD83.

## Protocollo

[`U-PERF-02-perf/campaign.sh`](U-PERF-02-perf/campaign.sh), [log](U-PERF-02-perf/campaign.log):
input scritti una volta e resi di sola lettura, manifest SHA-256 di 30 file
([manifest.json](U-PERF-02-perf/manifest.json)) verificato dopo ogni percorso
(5 × `PERF_MANIFEST_OK`), uno scenario per processo (VmHWM dello scenario).
Binari in [binaries.sha256](U-PERF-02-perf/binaries.sha256): banco
`lintra_desktop-47477b12…`, CLI base `29097b35…` (`integration` `02d393b`) e
CLI con buffer `b166104b…`. Build release, `--features tauri/custom-protocol`.

Ripetizioni: CAD83 **n=3** (una ripetizione T2 approva prima la T1: minuti),
bridge sintetico n=5, CLI n=5. Con n ≤ 5 il p95 coincide con il massimo.

**Ambiente.** Intel i7-1185G7 (4 core/8 thread), 16 GB, NVMe, CachyOS kernel
7.3.8-1, portatile non isolato con l'editor aperto (MemAvailable 11,2–11,5 GB
durante la campagna), stato termico non controllato. Disco al 94%. P7-04
ha mostrato una variabilità fra sessioni fino al 60% sullo stesso banco:
i numeri sono ordini di grandezza.

## 1. Profilo CAD83 reale sulla forma osservata

Ricevute `perf-cad83-{t1,t2}-{direct,bridge}.json`. Tutte le run:
`completed_valid`, 0 diagnostiche, 187.926 record, approvazione committed.

| Scenario | Validazione p50 / max | di cui locale | tra record | finale storica | Approvazione p50 / max | Picco RSS |
|---|---|---:|---:|---:|---|---:|
| T1 diretta | 72,6 / 75,5 s | 5,6 s | 1,5 s | 65,5 s | 94,4 / 99,1 s | 1.423 MiB |
| T1 bridge | 74,8 / 77,4 s | 6,1 s | 1,5 s | 67,2 s | 98,0 / 100,6 s | 1.434 MiB |
| T2 diretta | 102,9 / 103,0 s | 5,5 s | 1,5 s | 95,8 s | 129,5 / 150,1 s | 1.620 MiB |
| T2 bridge | 87,9 / 88,0 s | 4,8 s | 1,2 s | 81,6 s | 159,0 / 167,8 s | 1.623 MiB |

«Finale storica» è l'intervallo fra l'evento `FinalizingReport` e la
preview pronta: summary, identità, candidato, preview qualificata, audit
dei diff e manifest (`validate_snapshot_with_missing_origins` dopo il
motore). Nel bridge la validazione va da `history_run_start` allo stato
`awaiting_decision`; l'approvazione da `history_candidate_approve` a
`finished` (polling 20 ms di `cad_e2e`).

**Costo del bridge.** In T1 il bridge aggiunge ≈2 s alla validazione (+3%) e
≈4 s al p50 dell'approvazione (+4%, serie sovrapposte; il bridge scrive anche i quattro file). In T2 la serie
diretta ha due run a 103 s e una a 84 s, quella del bridge 87,4–88,0 s: con
n=3 la differenza fra i due percorsi è sotto la variabilità della diretta
stessa e non la attribuisco a nessuno dei due. L'approvazione T2 del
bridge ha il p50 più alto di ≈30 s, con serie che si sovrappongono
(146–168 s contro 126–150 s): oltre al commit scrive i quattro file, fra
cui l'audit dei diff. In tutti i casi il costo dominante è nel core.

### Come cresce con N (T1 diretta)

Ricevute `scale/t1-direct-d{8,4,2}.json` (n=3) e `scale/t1-direct-d1-run1.json`
(n=5, prima esecuzione con lo stesso generatore e lo stesso codice di
validazione; il binario differiva solo per le manopole del banco).

| Record | Validazione p50 | Finale storica | Approvazione p50 | Picco RSS |
|---:|---:|---:|---:|---:|
| 23.490 | 8,7 s | 7,7 s | 4,3 s | 198 MiB |
| 46.981 | 17,2 s | 15,3 s | 13,6 s | 373 MiB |
| 93.962 | 34,8 s | 31,2 s | 34,7 s | 718 MiB |
| 187.926 | 73,6 s | 66,4 s | 87,7 s | 1.423 MiB |

Validazione e memoria crescono in modo lineare (≈0,35 ms e ≈7,8 KiB di
picco per record). **L'approvazione cresce più che linearmente**: a ogni raddoppio il
tempo si moltiplica per 3,2, 2,6, 2,5.

### Dove va il tempo (campionamento degli stack)

Nessun profiler installato (`perf`, `samply` assenti). Ho campionato gli
stack con `gdb` come processo padre (`ptrace_scope` = 1), SIGUSR1 ogni
0,5 s, su un binario di test identico ma non strippato, T1 diretta a metà
scala (93.962 record): 173 campioni.
[`stacks/gdb_sample.py`](U-PERF-02-perf/stacks/gdb_sample.py),
[campioni](U-PERF-02-perf/stacks/samples-t1-direct-half.txt.gz),
[aggregazione](U-PERF-02-perf/stacks/attribution.json) con
[`attribute.py`](U-PERF-02-perf/stacks/attribute.py). Le percentuali sono
quote di campioni, con la risoluzione di un campionamento a 2 Hz.

- **Finale storica (68 campioni)**: 49 dentro `SQLitePersistenceAdapter`.
  28 in `InvariantValidatedApproval::preview_qualified` (letture per
  identità, `occurrence` 22), 25 in `PreparedHistoricalAudit::write_diffs`.
  **19 campioni (28%) in `SQLitePersistenceAdapter::lock` →
  `storage_version`**: a ogni accesso al repository viene ricompilato ed
  eseguito `PRAGMA user_version` (`sqlite3RunParser`/`Prepare`). È un costo
  per chiamata, non per dato.
- **Approvazione (99 campioni)**: tutti nella `SQLiteTransaction` del commit,
  85 in `sqlite3_step`, 56 in `sqlite3BtreeInsert`, 27 in
  `sqlite3BtreeIndexMoveto`. L'archivio fissa `PRAGMA cache_size=-2048`
  (2 MiB, verificato all'apertura) e le chiavi protette HMAC arrivano in
  ordine casuale: oltre una certa dimensione ogni insert nell'indice tocca
  pagine fuori cache. È coerente con la crescita più che lineare misurata
  sopra e con l'approvazione T2 più lenta della T1 (indice già popolato).

## 2. I ≈200 MiB del motore Full

Memoria del processo campionata a ogni fase (`phase_sequences` delle
ricevute; RSS all'inizio di ogni fase).

| Scenario | Inizio passata 1 | Inizio passata 2 | Fine | Per record trattenuto |
|---|---:|---:|---:|---:|
| Forma CAD sintetica, 0% (bridge) | 23 MiB | 206 MiB | 207 MiB | ≈1,0 KiB |
| CAD83 reale T1 (diretta) | 26 MiB | 1.026 MiB | 1.198 MiB (preview) | ≈5,4 KiB |

La memoria cresce **tutta nella passata 1** e resta per la passata 2: è il
contesto in memoria del Full (`InMemoryContextStore`). Per ogni record
valido conserva un `Arc<ProjectedRecord>` con il `TraceId` (una `String`),
l'identità, una `HashMap` delle chiavi di join e una `HashMap` dei valori
dei campi selezionati (un `Vec<u8>` per campo), più una voce nella
`BTreeMap` delle righe e una nell'indice di join. Il costo dipende dal
numero di record e di campi proiettati, non dalla larghezza del record: la
forma sintetica proietta un campo, CAD83 quelli che servono alle sue regole.
Il motore è lo stesso nella CLI (206–224 MiB di picco sulla forma sintetica,
uguale al bridge): non è un costo del bridge. Nel CAD83 la parte storica
aggiunge ≈175 MiB (identità, candidato) e l'approvazione porta il picco a
1,4 GiB (T1) e 1,6 GiB (T2).

## 3. CLI con buffer

`perf-direct-lintra-cli-{base-02d393b,bufwriter}.json`, n=5, stessi file.

| Scenario | CLI base p50 / max | CLI con buffer p50 / max | Picco RSS base / buffer |
|---|---|---|---|
| stress-300k | 30,73 / 31,38 s | 0,257 / 0,262 s | 21 / 21 MiB |
| stress-1m | 104,6 / 106,1 s | 0,847 / 0,877 s | 21 / 21 MiB |
| cad-shape-0 | 0,363 / 0,384 s | 0,365 / 0,390 s | 201 / 201 MiB |
| cad-shape-1 | 0,628 / 0,632 s | 0,366 / 0,383 s | 201 / 201 MiB |
| cad-shape-100 | 25,58 / 25,78 s | 1,031 / 1,043 s | 219 / 219 MiB |

Byte identici: [`cli_bytes.sh`](U-PERF-02-perf/cli_bytes.sh)
([log](U-PERF-02-perf/cli-bytes.log)) esegue le due CLI su 300k e CAD 100%
e confronta i JSONL con `cmp` (SHA-256 `3058ac2d…` per 300k, 300.000 righe;
`4277f359…` per CAD 100%, 187.926 righe): `CLI_JSONL_IDENTICAL`. Ora la CLI
è più veloce del bridge sugli stessi byte, perché non costruisce l'indice.
Lo stesso buffer è applicato alla preview storica della CLI
(`history preview`); il JSONL di audit dei diff di quel comando resta non
bufferizzato (nessuna misura qui, vedi decisioni aperte).

## 4. Regressioni rispetto a P7-08

Bridge sintetico alla HEAD `02d393b` (con le modifiche di questa task, che
non toccano il percorso misurato), confrontato con P7-08 su `8931eab`,
stessa macchina, stessi generatori.

| Scenario | Run p50 P7-08 → ora | Locale | Finalizing | Pagina 128 p50 | Query codice p50 | Cancel p50 | RSS dopo le run |
|---|---|---|---|---|---|---|---|
| stress-300k | 609 → 640 ms | 228 → 247 | 379 → 388 | 2,5 → 2,8 ms | 339 → 351 ms | 2,1 → 2,2 ms | 28 → 30 MiB |
| stress-1m | 2.035 → 2.240 ms | 791 → 844 | 1.257 → 1.394 | 2,5 → 2,7 ms | 1.170 → 1.268 ms | 2,2 → 2,1 ms | 44 → 46 MiB |
| cad-shape-100 | 1.400 → 1.482 ms | 871 → 924 | 432 → 449 | 3,0 → 3,3 ms | 353 → 373 ms | 2,2 → 2,2 ms | 231 → 233 MiB |
| cad-shape-0 | 307 → 325 ms | — | — | — | — | — | 214 → 215 MiB |

Differenze del 3–10%, nello stesso verso in tutte le fasi, inclusa la
passata locale che nessuna task successiva a P7-08 ha toccato. Sono dentro
la variabilità fra sessioni già documentata (P7-04: 492 contro 781 ms sullo
stesso scenario). **Nessuna regressione attribuibile al codice.**
Esiti completi, conteggi dell'oracolo, 20 cancel `cancelled`, nessuno spool dopo il
drop: invariati.

## 5. DEC-17

La parte parallelizzabile autorizzata in passato (passata 1 fra tracciati)
pesa 5,6 s su 72,6 s di validazione T1 e zero sull'approvazione. Anche
dimezzandola si risparmierebbe meno del 2% del ciclo validazione più
approvazione (≈167 s). Il costo sta nell'accesso sequenziale a SQLite della
parte storica e del commit. **Nessuna prova per riaprire DEC-17**: la
produzione resta sequenziale.

## Decisioni aperte per l'autore (non implementate)

Sono costi attribuiti, non regressioni; nessuna soglia ratificata li rende
blocker. AGENTS.md chiede una proposta autorizzata prima di ottimizzare.

1. **`lock()` riesegue `PRAGMA user_version` a ogni accesso** (28% della fase
   storica finale). Proposta: verificare la versione all'apertura e dopo
   l'upgrade, e in `lock()` controllare solo lo stato della transazione.
   Tocca la persistenza (contratto di versione dell'archivio).
2. **Approvazione più che lineare** (94 s in T1, 130–159 s in T2 sulla forma
   osservata). Proposte da qualificare: `cache_size` più grande per la sola
   transazione di commit, oppure insert ordinati per chiave. Tocca
   un'impostazione SQLite verificata all'apertura.
3. **Memoria del Full CAD83**: ≈5,4 KiB per record, picco 1,4–1,6 GiB sulla
   forma osservata. Su 16 GB è sostenibile; per macchine dei colleghi con
   meno memoria non c'è una misura. Opzione: proiezioni più compatte
   (identificatori condivisi invece di `String`/`HashMap` per record).
4. **Audit JSONL della preview CLI** non bufferizzato (`src/cli/historical.rs`,
   `AuditSink`): stessa forma del rilievo corretto, non misurata qui.

## Limiti

- Una sola macchina Linux, non isolata; nessuna misura Windows. Gli
  intervalli di frame Windows restano esclusi per decisione dell'autore
  (1 dicembre); non c'è hardware Windows con GPU.
- Binario nativo (WebKitGTK) non rimisurato: nessuna modifica al renderer in
  questa task; ultime misure in P7-08.
- CAD83 n=3; il p95 è il massimo.
- SIOC non calibrato (U-PERF-01): nessuna misura SIOC cross-run, e U-NORM-04
  è aperta.
- Il generatore CAD83 riproduce conteggi, larghezze e relazioni, non la
  distribuzione reale degli eventi né un tasso di difetti: solo il caso
  pulito, quello che arriva all'approvazione.
- La serie di scala e la prima T1 diretta sono state eseguite con il binario
  precedente all'aggiunta di `LINTRA_PERF_REPEATS`/`counts.json` (stesso
  generatore, stesso codice di validazione).

## Test e verifiche

CI locale Linux con i comandi ufficiali di `desktop.yml` (job Linux) e
`ci.yml` (matrice Linux), log in `~/.cache/lintra-u-perf-02/ci/`, esiti in
[ci-local-summary.txt](U-PERF-02-perf/ci-local-summary.txt). Tutti exit 0.

| Verifica | Esito |
|---|---|
| `npm run lint` / `npm test` / `npm run build` | PASS / PASS 253 / PASS |
| desktop `cargo fmt --check` / `cargo test --release … --features tauri/custom-protocol` / `clippy --all-targets -D warnings` / `build` | PASS / PASS 166, 7 ignored / PASS / PASS |
| `tests/native_smoke.py` (Wayland locale, non Xvfb) / `scripts/supply_chain.py check` | PASS / PASS |
| `python3 -m unittest discover -s scripts/tests` | PASS |
| `cargo fmt --all --check` / `clippy --workspace --all-targets` / idem `--all-features` (`-D warnings`) | PASS / PASS / PASS |
| `cargo test --workspace` / `--all-features` / `-p lintra --no-default-features` | PASS 1.093, 8 ignored / PASS 1.101, 8 ignored / PASS 1.093, 8 ignored |
| `scripts/check_workspace.py`; smoke dei bench `validation`, `persistence`, `persistence_profiles` | PASS |
| xtask fmt / clippy / test `--include-ignored` | PASS / PASS / PASS 22 |
| Test mirati prima della campagna: `cli_validate`, `cli_history`, `cli_full`, `cli_xlsx`, `golden`, `cross_run_validation`, `jsonl_sink` | PASS |
| `python3 tests/perf_direct.py --self-test` | PASS |
| Byte del JSONL CLI base contro buffer (`cli_bytes.sh`) | PASS, identici |
| Campagna (`campaign.sh`) | exit 0, `CAMPAIGN_DONE`, 5 × `PERF_MANIFEST_OK` |

Prima esecuzione della campagna: FAIL dello scenario T1 bridge per il
timeout di test di 60 s di `until` (l'approvazione ne dura ≈95); corretto il
timeout, rieseguita da capo l'intera campagna. Ricevute della prima
esecuzione conservate fuori dal repository
(`~/.cache/lintra-u-perf-02/out-run1-timeout/`); da lì vengono solo la serie
di scala e il campionamento degli stack, dichiarati sopra.

**NOT_RUN in locale** (eseguiti poi nella CI remota, round 2): job Windows di `ci.yml` e `desktop.yml`; `RUSTFLAGS` di
remap con `cargo xtask verify-artifact` e `desktop_reproducible.py`
(ricompilazione completa); `supply_chain.py advisories` (interroga osv.dev);
`build-release --verify-reproducible`, `readme_smoke.py`, `packaging_probe.py`;
`verify_full_contract.py` (FAIL preesistente di `tests/cli_full.rs`, invariato).
**CI remota:** vedi la sezione «Round 2» (push autorizzato dall'autore).

`npm ci` non eseguito: `node_modules` spostati dal worktree di U-OPS-08 con
lo stesso `package-lock.json` (Node locale 26.13.1 contro il pin 26.13.0).

## Round 2 (review Codex round 1: BLOCKED)

Rapporto `lintra-review-handoffs/U-PERF-02-CODEX-REVIEW.md` su `22d7d73`:
preflight BLOCKED, review tecnica non iniziata.

| Rilievo | Esito |
|---|---|
| R1 BLOCKER: nessuna CI né verifica Windows sul codice consegnato, che cambia la CLI cross-OS | Fondato. Con l'autorizzazione dell'autore (14 dicembre) push del solo `work/U-PERF-02` e `workflow_dispatch` di `ci.yml` e `desktop.yml` (installer no) su `de699af`. Esiti sotto |
| Osservazione: `campaign.log`, `cli-bytes.log`, `ci-local-summary.txt` citati ma non versionati | Fondata: esclusi da `.gitignore` (`*.log`, `*.txt`). Aggiunti con `-f` come il `campaign.log` di T-MIG-P7-04 (`de699af`) |

Nessuna modifica al codice in questo round.

### CI remota su `de699af2726bfb5fc04413aae919c5766e5e7231`

[CI 49273679848](https://github.com/UraganoAngelina/lintra/actions/runs/49273679848)
**success** e [Desktop adapter 49273685062](https://github.com/UraganoAngelina/lintra/actions/runs/49273685062)
**success**. Log dei job compressi e conteggi ricavati dai log in
[`U-PERF-02-perf/remote/`](U-PERF-02-perf/remote/remote-ci.json).

| Job | Esito | Test cargo (tutti gli step) | Test nuovi nel log |
|---|---|---|---|
| Verify (x86_64-pc-windows-msvc) 151598213830 | success | 3.280 passati, 0 falliti, 30 ignored | `buffered_write_failures_surface_at_finish` ok 3 volte (test, all-features, no-default) |
| Verify (x86_64-unknown-linux-gnu) 151598214117 | success | 3.310 passati, 0 falliti, 24 ignored | idem, 3 volte |
| Reopen counterpart snapshot Linux / Windows, Compare Linux and Windows JSONL bytes | success | — | — |
| Linux desktop build and X11 smoke 151598224251 | success | 166 passati, 7 ignored | `cad83_shape_generator_matches_the_counts_and_the_profile_accepts_it` ok |
| Windows desktop build 151598224502 | success | 163 passati, 6 ignored | idem, ok (diretta e bridge a scala ridotta con le regole CAD83 su MSVC) |
| Windows NSIS installer | skipped (`installer=false`) | — | — |

Nei log remoti risultano eseguiti anche i passi che in locale erano NOT_RUN:
`build-release --verify-reproducible`, `readme_smoke.py`, `packaging_probe.py`
e `verify-artifact` (CI, entrambi gli OS); `desktop_reproducible.py` (desktop,
entrambi gli OS); `supply_chain.py advisories` (desktop Linux).

Restano: nessuna prova su Windows 11 o VM (i job sono Windows Server della
CI e non qualificano Windows 11); le misure di prestazione sono solo Linux,
come dichiarato nei limiti.
