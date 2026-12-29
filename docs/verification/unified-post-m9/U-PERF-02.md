# U-PERF-02 — Profiling end-to-end e bridge React

Data 14 dicembre 2026. Stato: **DONE**. Review Codex round 1 BLOCKED (CI e
Windows mancanti), round 2 CHANGES_REQUESTED (R2–R5), round 3 **APPROVED** su
`8446561` (R6 MINOR documentale, sull'handoff esterno, corretto lì).
Integrazione autorizzata dall'autore il 14 dicembre: fast-forward di
`integration` da `02d393b` a `8446561`, nessun push di `integration`. G-PERF
PASS per decisione dell'autore (14 dicembre), con i limiti di questo dossier:
Windows solo nella VM con n=1, nessun Windows 11 fisico, SIOC non misurato.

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
  D 137.249 record (187.926), larghezze del profilo, più un file B2 vuoto. Per evento:
  un'anagrafica, una valutazione iniziale (01012026, come in `rows`), 77
  rivalutazioni nel trimestre, accessi e prestazioni distribuiti sugli
  eventi, ogni prestazione su un accesso del suo evento. Progressivi unici
  per evento in entrambi i trimestri. `counts.json` accompagna i file ed è
  l'oracolo della misura.
- **Due forme degli stessi file** (round 3, R4):
  - **canonica** (`cad83-canonical-t1-*`), il workload osservato: B2
    **assente**. La run chiede il consenso PROCEED (nel bridge, il rifiuto
    `consent_required`, `history_omissions_consent` e un nuovo avvio,
    dentro il tempo di validazione) e finisce `completed_valid`, `partial`,
    sola validazione, non approvabile. Si misura la validazione; non c'è
    un'approvazione da misurare.
  - **variante approvabile** (`cad83-t1-*`, `cad83-t2-*`), sintetica: B2
    presente e vuoto, run completa, così si misurano l'approvazione e la T2
    sulla T1 approvata. Non è il workload canonico.
  - Nel round 1 c'era solo la variante, motivata come «B2 vuoto, non
    assente»: la review ha chiesto il caso canonico, ora misurato.
- **Diretta**: `HistoricalValidationService::validate_snapshot` e
  `approve_reviewed` come il worker (`history/run.rs`), sullo stesso bundle
  dell'operatore e su un archivio creato dal core; callback di export vuota.
- **Bridge**: la stessa run attraverso `AppState::handle` con i frame del
  client e i dialoghi nativi scriptati di `cad_e2e`; l'approvazione scrive i
  quattro file (report, riepilogo, audit, riepilogo di audit).
- **Oracolo prima del tempo** (`check_direct`, `check_bridge`). Ogni run,
  anche la T1 non cronometrata di una T2, deve essere `completed_valid`,
  senza diagnostiche, non troncata, con completezza `complete` (variante) o
  `partial` (canonica), approvabile o no secondo la forma, e con i record
  **di ogni traccia** uguali a `counts.json` (assente = nessun record). Il
  bridge li legge da `outcome.traces` dello stato della run e verifica
  anche esito `committed` e riepilogo `VALID` dei file. Nel round 1 il
  bridge non confrontava i conteggi e la ricevuta li riportava da
  `counts.json` (review round 2, R3).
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
(quattro controlli riusciti nel log), uno scenario per processo (VmHWM dello scenario).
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

La memoria cresce **tutta nella passata 1** e resta per la passata 2.
Quanto ne tiene ciascuna struttura non è misurato: i campioni sono RSS del
processo ai confini delle fasi, non memoria per struttura (rettifica dopo
la review Codex, round 2, R5).

- **Forma sintetica** (validazione senza storia): in passata 1 cresce solo
  il contesto in memoria del Full (`InMemoryContextStore`). Per ogni record
  valido tiene un `Arc<ProjectedRecord>` con il `TraceId` (una `String`),
  l'identità, una `HashMap` delle chiavi di join e una dei valori dei campi
  proiettati (un `Vec<u8>` per campo), più una voce nella `BTreeMap` delle
  righe e una nell'indice di join. Qui i ≈1,0 KiB per record sono di
  quella struttura e dell'allocatore. Il motore è lo stesso nella CLI
  (206–224 MiB di picco sulla stessa forma, come il bridge): non è un costo
  del bridge.
- **CAD83 storico**: nella stessa passata 1, prima dell'inserimento nel
  contesto, `HistoryCollector::on_record`
  (`src/application/history_existence.rs`) tiene per ogni record anche
  validità della sorgente, proiezione storica, correlazioni e fatti. I
  ≈5,4 KiB per record sono il totale di contesto, collector e memoria
  trattenuta dall'allocatore; la ripartizione non è determinata.
- **Picco**: VmHWM è già al massimo dello scenario al campione `preview`,
  cioè durante la finalizzazione storica e **prima** dell'approvazione.
  Nella prima T1 diretta è 1.433.156 KiB a `preview` contro 1.457.452 KiB a
  fine scenario (tre run, approvazioni comprese); nella prima T2 diretta
  1.655.828 contro 1.659.292 KiB. L'approvazione non porta il picco più su
  in modo apprezzabile. La frase del round 1 («l'approvazione porta il
  picco a 1,4/1,6 GiB») non era sostenuta dai campioni ed è ritirata.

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
3. **Memoria del CAD83 storico**: ≈5,4 KiB per record nella passata 1,
   picco 1,4–1,6 GiB raggiunto nella finalizzazione storica. La quota di
   contesto Full e collector storico non è separata: prima di ottimizzare
   serve una misura che li distingua. Su 16 GB è sostenibile; su macchine
   con meno memoria non c'è una misura (vedi Windows, round 3). Opzioni da
   qualificare: proiezioni più compatte nel contesto (identificatori
   condivisi invece di `String`/`HashMap` per record), meno stato per
   record nel collector.
4. **Audit JSONL della preview CLI** non bufferizzato (`src/cli/historical.rs`,
   `AuditSink`): stessa forma del rilievo corretto, non misurata qui.

## Limiti

- Una sola macchina Linux, non isolata; Windows solo nella VM del round 3 (n=1). Gli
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
| Campagna (`campaign.sh`) | exit 0, `CAMPAIGN_DONE`, quattro controlli del manifest riusciti |

Correzione del 29 dicembre 2026 (T-UR-224): il dossier contava cinque
marcatori. I controlli sono quattro e ognuno ne stampava due, uno da
`perf_manifest.py` e uno dalla shell. Gli script delle due campagne non si
fermavano su un controllo fallito; ora sì. I log registrano tutti i controlli
come riusciti (quattro qui, due nel round 3), quindi le misure restano valide.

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

## Round 3 (review Codex round 2: CHANGES_REQUESTED)

Rapporto `lintra-review-handoffs/U-PERF-02.review-2.md` su `462467b`. R1
del round 1 chiuso da Codex; restano R2–R5. Cambiano il banco (`9280061`),
questo dossier e, su decisione dell'autore, l'avvio della run storica del
desktop (consenso PROCEED, sotto).

| Rilievo | Esito |
|---|---|
| R2 BLOCKER: nessuna misura CAD83 su Windows | Fondato. Decisione dell'autore (14 dicembre): misura nella VM Windows 11. Sezione «Windows 11 in VM» |
| R3 MAJOR: il bridge non confrontava i conteggi e la ricevuta li certificava | Fondato, riprodotto. Oracolo per traccia su entrambi i percorsi (`check_direct`, `check_bridge`), anche per la T1 non cronometrata; prova negativa nel test sempre attivo e end-to-end |
| R4 MAJOR: workload canonico (B2 assente) sostituito da B2 vuoto | Fondato. Scenari `cad83-canonical-t1-{direct,bridge}` con PROCEED ed esito reale (`partial`, non approvabile); la variante con B2 vuoto resta, dichiarata sintetica |
| R5 MAJOR: memoria attribuita al solo `InMemoryContextStore`; picco già prima dell'approvazione | Fondato. Sezione 2 riscritta; nuova misura sotto (forma canonica) |

### R3: prova negativa

[r3/oracle-negative.txt](U-PERF-02-perf/r3/oracle-negative.txt): input a
divisore 200 (938 record) e `counts.json` raddoppiato (1.876), file
invariati. `cad83-t1-bridge`, `cad83-t1-direct` e
`cad83-canonical-t1-bridge` escono 101 con `oracle failed` prima di tenere
un tempo; con i conteggi veri i quattro scenari provati escono 0. Il test
sempre attivo verifica lo stesso rifiuto su entrambi i percorsi a scala
ridotta.

Durante il lavoro su R4 è emerso un difetto del prodotto, preesistente
(U-CAD-04). Dopo una run con B2 assente e PROCEED, la stessa fornitura
reinviata completa (stessi valori di namespace) finiva in errore tecnico
(`invalid_binding`): `configuration.rs` passava al core il consenso salvato
per lo scope anche senza tracce assenti, e il core rifiuta un consenso che
non corrisponde alle tracce assenti. **Corretto in questo round su
decisione dell'autore** (14 dicembre): il consenso parte solo se c'è almeno
una traccia assente, e il controllo esistente garantisce che sia esattamente
quella. Test di regressione
`a_complete_resubmission_after_proceed_for_b2_is_not_bound_to_that_consent`
(`state/cad_e2e.rs`): con il vecchio codice fallisce con `invalid_binding`.
Con la correzione la run completa è `complete`, viene approvata come
revisione 1 e l'omissione risulta chiusa. Il flusso del consenso negli
helper di test (`start_run`) è condiviso con il banco.

### Campagna Linux del round 3

[r3/campaign.sh](U-PERF-02-perf/r3/campaign.sh) sugli stessi input
read-only del round 1 (manifest verificato prima e dopo, 30 file), binario
di `9280061` (`r3/binaries.sha256`), n=3, uno scenario per processo. Nuovo
[r3/io_sample.py](U-PERF-02-perf/r3/io_sample.py): campiona
`/proc/<pid>/io` ogni 0,5 s, ricevute `r3/io-*.json.gz`.

Un primo lancio è stato fermato e scartato: il disco dell'host era al 98%
(5,5 GB liberi su 235, btrfs) e l'approvazione T1 durava 246–302 s invece
di ≈90. Liberati 17 GB effettivi di vecchi artefatti di build del
worktree; la campagna ripartita con 23 GB liberi e un controllo che si
ferma sotto i 15 GB. Ricevute scartate fuori dal repository
(`~/.cache/lintra-u-perf-02/out-r3-diskfull/`).

| Scenario (n=3) | Validazione p50 / max s | Approvazione p50 / max s | Finalizzazione storica p50 s | VmHWM MiB | Scritti su disco, intero processo |
|---|---|---|---|---:|---:|
| canonical-t1-direct | 5,1 / 5,4 | — (non approvabile) | 0,3 | 1.036 | 0,0 GB |
| canonical-t1-bridge | 6,5 / 6,7 | — (non approvabile) | 0,3 | 1.038 | 0,0 GB |
| t1-direct (variante) | 58,5 / 59,0 | 86,4 / 90,1 | 52,5 | 1.433 | 41,1 GB |
| t1-bridge (variante) | 60,8 / 62,5 | 88,9 / 90,6 | 54,4 | 1.430 | 43,3 GB |
| t2-direct (variante) | 88,9 / 91,4 | 114,1 / 121,5 | 83,1 | 1.616 | 89,7 GB (T1 comprese) |
| t2-bridge (variante) | 87,8 / 87,8 | 131,6 / 135,2 | 81,7 | 1.622 | 91,7 GB (T1 comprese) |

Cosa aggiunge al round 1:

- **Workload canonico.** Con B2 assente la run è `completed_valid`,
  `partial`, sola validazione: 187.926 record in 5–7 s, senza
  finalizzazione storica (nessun candidato da costruire) e senza scritture
  su disco. I ≈60–90 s della variante sono il costo di una fornitura
  completa e approvabile.
- **Approvazione = scritture SQLite.** Nella prima T1 diretta la
  validazione non scrive niente su disco (la finalizzazione storica è
  lettura e CPU, come dicevano gli stack); l'approvazione scrive 13,5 GB
  fisici (20,6 GB in `write`) per 187.926 record, ≈72 KB per record, con
  `cache_size` 2 MiB e journal `DELETE`. Il suo tempo dipende quindi dal
  disco: è la causa più probabile dei 246–302 s del lancio scartato e del
  divario fra round (sotto).
- **Memoria (R5).** La forma canonica fa la stessa passata 1 con il
  collector storico attivo e arriva a ≈1.036 MiB: contesto Full,
  collector e allocatore insieme, ancora senza ripartizione. La
  finalizzazione storica della variante aggiunge ≈400 MiB (VmHWM 1.433 MiB
  a `preview`); l'approvazione non alza il picco.
- **Confronto con il round 1.** Validazione T1 58,5 contro 72,6 s e T2
  88,9 contro 102,9 s; approvazione T1 86,4 contro 94,4 s. Stesso codice
  misurato; cambiano il binario (compilato senza `--target`) e lo stato del
  disco. Su una macchina non isolata e con un costo dominato dall'I/O SQLite
  le differenze fra giornate di questa entità non dicono niente sul codice:
  le conclusioni del round 1 (dove va il tempo, nessuna regressione
  attribuibile, DEC-17) restano; i numeri assoluti vanno letti con questa
  variabilità.

### Windows 11 in VM (R2)

Decisione dell'autore (14 dicembre): misura nella VM
`Windows11-Lintra-Test`. Procedura e log in
[U-PERF-02-perf/windows/](U-PERF-02-perf/windows/), script
[run.ps1](U-PERF-02-perf/windows/run.ps1), esiti in
[exit-codes.txt](U-PERF-02-perf/windows/exit-codes.txt).

- **Ambiente.** Guest Windows NT 10.0.26300.0 (Windows 11 Enterprise
  Evaluation), 2 vCPU, 4 GiB, disco qcow2 sull'host btrfs; account standard
  `lintra-agent` via SSH. Snapshot `LINTRA-U-PERF-02-PRETEST-20261214`
  creato a VM spenta e ripristinato alla fine.
- **Sorgente.** `git archive --format=zip 9280061` (il commit del banco,
  stesso codice di prodotto di `d30279c`), SHA-256 `76afa183…646c` uguale
  prima e dopo il trasferimento.
- **Build.** Node 26.13.0 (`npm ci`, `npm run build` per `dist`), Rust
  1.99.1 MSVC da `rust-toolchain.toml`, `cargo test --no-run --release
  --target x86_64-pc-windows-msvc --features tauri/custom-protocol` con le
  `RUSTFLAGS` del job `windows` di `desktop.yml` (remap, `+crt-static`,
  `/Brepro`). Binario `lintra_desktop-64a5b315ed56c89c.exe`, SHA-256
  `307aad86…669f1f`.
- **Input.** Scritti nella VM da `perf_write_cad83_inputs`: gli 11 file
  sono identici (SHA-256 e byte) a quelli del manifest Linux
  (`input-hashes.log`).
- **Misura.** Stessi scenari del round 3, n=1, uno per processo. Il banco
  legge la memoria da `/proc` solo su Linux: su Windows `run.ps1` campiona
  il processo dall'esterno ogni 500 ms (working set e memoria privata,
  `memory-*.txt`) e ne registra i picchi del sistema (`PeakWorkingSet64`,
  `PeakPagedMemorySize64`). Il test sempre attivo del generatore passa
  anche qui (exit 0).
- **Esiti.** Tutti i passi exit 0 tranne `system` (exit 1: `systeminfo` è
  negato all'account standard; i dati di sistema sopra vengono da .NET e
  dalla configurazione della VM). Le sei ricevute sono `MEASURED` con
  l'oracolo per traccia superato.
- **Script.** Il `run.ps1` eseguito nella VM ha SHA-256 `59c1fd23…aefe226e`.
  Per `system`, `versions` e `input-hashes` il suo exit code non copriva i
  comandi intermedi o i cmdlet: per i digest vale il confronto di
  `input-hashes.log` con il manifest. La versione corretta (T-UR-226,
  29 dicembre 2026) registra ogni fallimento e non è stata eseguita nella VM.

| Scenario (n=1) | Validazione s | di cui finalizzazione storica | Approvazione s | Linux p50, validazione / approvazione | Picco working set MiB | Picco memoria privata MiB |
|---|---:|---:|---:|---|---:|---:|
| canonical-t1-direct | 10,7 | 0,5 | — | 5,1 / — | 966 | 995 |
| canonical-t1-bridge | 11,2 | 0,5 | — | 6,5 / — | 968 | 997 |
| t1-direct | 189,9 | 179,5 | 126,5 | 58,5 / 86,4 | 966 | 1.085 |
| t1-bridge | 196,3 | 185,5 | 124,4 | 60,8 / 88,9 | 967 | 1.085 |
| t2-direct | 481,9 | 471,8 | 238,0 | 88,9 / 114,1 | 1.258 | 1.504 |
| t2-bridge | 457,9 | 447,4 | 221,0 | 87,8 / 131,6 | 1.258 | 1.501 |

Lettura:

- **Il workload canonico regge**: 187.926 record in 11 s, picco ≈1 GiB.
- **La finalizzazione storica è il costo che cresce di più su Windows**:
  3,4 volte Linux in T1 e 5,7 in T2, contro 1,7 per la passata 1 locale
  (8,3 contro 4,8 s, la differenza di CPU fra VM e host) e 1,5–2,1 per
  l'approvazione. Sono le letture SQLite della preview e la verifica della
  versione a ogni `lock()` (decisione aperta 1). Ipotesi da qualificare,
  non misurata qui: su Windows ogni accesso al file passa da lock e
  syscall più costosi. Senza un profilo su Windows la causa resta da
  attribuire.
- **Memoria**: picchi più bassi che su Linux (≈1,06 GiB contro 1,43 in T1,
  ≈1,47 contro 1,62 in T2). Le metriche non sono uguali (memoria privata
  di Windows contro RSS di Linux, che include ciò che glibc non restituisce)
  e la VM ha 4 GiB: il confronto dice che la forma osservata sta in una
  macchina da 4 GiB, non quanto pesa ogni struttura.
- **Durata**: una T2 completa (T1 approvata, validazione e approvazione T2)
  sta in circa 17 minuti nella VM.

Limiti: VM con 2 vCPU, disco virtuale su btrfs, nessuna GPU, n=1 per
scenario (nessun p95, nessuna variabilità); non è una macchina Windows
reale e non qualifica Windows 11 fisico. Il controllo dello spazio
sull'host (`watch.sh`, fuori dal repository) è scattato una volta durante
`t2-direct` e i suoi comandi di arresto nella VM sono falliti (accesso
negato ed errore di quoting): la run è proseguita e si è chiusa con exit 0.
Dopo la prima lettura il controllo registrava valori vuoti, quindi non
sappiamo se lo spazio sia davvero sceso sotto 8 GB; a fine prova l'host
aveva 14 GB liberi, 23 dopo il ripristino dello snapshot.

### Verifiche del round 3

| Verifica | Esito |
|---|---|
| Locale, desktop: `cargo fmt --check`, `clippy --release --all-targets -D warnings`, `cargo test --release --features tauri/custom-protocol` su `889b98c` | PASS / PASS / PASS 167, 7 ignored |
| Windows 11 VM su `9280061`: build MSVC del banco, test del generatore, sei scenari | PASS (sezione «Windows 11 in VM») |
| [CI 49315314237](https://github.com/UraganoAngelina/lintra/actions/runs/49315314237) su `889b98c` | success: Verify Windows MSVC 3.280 passati e Linux 3.310, 0 falliti; riapertura degli snapshot e confronto JSONL fra OS success |
| [Desktop adapter 49315323509](https://github.com/UraganoAngelina/lintra/actions/runs/49315323509) su `889b98c` | success: Windows 164 passati, Linux 167, 0 falliti; `a_complete_resubmission_after_proceed_for_b2_is_not_bound_to_that_consent` e il test del generatore ok su entrambi; installer NSIS skipped (`installer=false`) |

Log dei job compressi e conteggi in
[`U-PERF-02-perf/remote-r3/remote-ci.json`](U-PERF-02-perf/remote-r3/remote-ci.json).
Il push del branch e l'avvio della CI sono stati autorizzati dall'autore
(14 dicembre). Restano NOT_RUN: Windows 11 fisico, installer NSIS,
`verify_full_contract.py` (FAIL preesistente, invariato).
