# T-MIG-P7-04 — Benchmark 300k/1M e profiling end-to-end

Data 27 novembre 2026. Stato: **IN_REVIEW** (non DONE). Prerequisito
T-MIG-P7-01 DONE. Branch `work/T-MIG-P7-04` da `integration` `325d4d7`,
worktree `/home/alberto/Desktop/LINTRA/lintra-p7-04`.

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P7-04.md`; MIGRATION_PLAN v1.1
riga P7-04 («Mediana/p95/memoria confondenti riportati; soglie già ratificate
soddisfatte o blocker»); MASTER_PLAN_UNIFICATO §5 (300k/1M solo come stress
della UI, più misure sui volumi realistici, nessuna decisione sul
parallelismo); `MIGRATION_PERFORMANCE_BUDGET.md` (P0-07: classi di carico,
protocollo, budget strutturali); `REPRESENTATIVE_WORKLOADS.md/.json`
(U-PERF-01: forma CAD osservata, `product_thresholds: null`); README del
profilo CAD operativo. Il `TASK_PROMPTS/T-MIG-P7-04.md` originale non è nel
kit.

## Preflight

- **Soglie ratificate:** nessuna soglia numerica (ms, FPS, RSS): il manifest
  U-PERF-01 ha `product_thresholds: null` e P0-07 vieta di inventarne. Le
  sole soglie ratificate sono i budget strutturali di P0-07, verificati sotto.
  L'esito della task è quindi la misura con il protocollo dichiarato, senza
  PASS/FAIL su numeri inventati e senza blocker.
- **Forma CAD:** il profilo CAD83 gira solo con l'esecutore storico
  (`validate_snapshot`); la validazione ordinaria, quella del desktop, lo
  rifiuta per contratto. Il volume realistico usa quindi un flusso Full
  sintetico con la **forma** CAD osservata (A 2.748×218, B1 2.825×198,
  C 45.104×45, D 137.249×39 byte; B2 non fornito, come nella fonte), join di
  B1/C/D verso l'evento A e 0%, 1% o 100% di record con un difetto locale
  noto. Ha conteggi, larghezze e cardinalità, non le regole CAD.
- **Strumenti esistenti:** il dispatcher reale era già pilotato dal fuzz
  P7-01; il banco nativo e la campagna privacy forniscono `launch`/`reap`.
  Nessun banco p50/p95 preesistente.
- **Memoria:** su richiesta dell'autore ogni misura parte solo con
  MemAvailable ≥ 1.536 MiB, altrimenti si ferma con `SKIPPED_LOW_MEMORY`.
  Il primo lancio è stato fermato così (≈1,1 GB disponibili per editor e
  checkout di review nel tmpfs); dopo la pulizia dell'autore le misure sono
  partite con ≈7 GB disponibili. Spool, input e uscite sono su disco
  (`~/.cache`), non nel tmpfs `/tmp`.

## Cosa cambia (solo strumenti di misura)

- `src-tauri/src/state/perf.rs` (modulo di test): banco attraverso
  `AppState::handle`, con worker, indice e thread di query reali.
  `perf_end_to_end_through_the_dispatcher` (`#[ignore]`, uno scenario per
  processo tramite `LINTRA_PERF_SCENARIO`, così VmHWM appartiene allo
  scenario); `perf_write_inputs_for_the_direct_call` (`#[ignore]`, scrive su
  disco gli stessi byte per la CLI);
  `cad_shape_inputs_have_the_observed_counts_widths_and_defect_oracle`
  (eseguito sempre: conteggi, larghezze, oracolo dei difetti, eventi
  esistenti, compilazione del flusso). Ogni conteggio di diagnostiche è
  confrontato con l'oracolo prima di tenere un tempo.
- `tests/perf_direct.py`: la chiamata diretta (CLI) sugli stessi input, una
  run per processo figlio con picco RSS da `os.wait4`.
- `tests/perf_native.py`: misure del binario di prodotto (WebKitGTK).
- Nessuna modifica di produzione, dipendenze, contratto IPC, CSP o CI.

## Ambiente e fattori confondenti

Intel i7-1185G7 (4 core, 8 thread), 16 GB RAM, NVMe, CachyOS kernel
7.3.5-2, WebKitGTK 2.54.3, Hyprland, 1366×768 a scala 1. Build release
`x86_64-unknown-linux-gnu --features tauri/custom-protocol`. Durante le
misure erano aperti VSCodium e altre applicazioni dell'autore (MemAvailable
≈7 GB, swap in uso): portatile non isolato, stato termico e di alimentazione
non controllati. Ripetizioni: 5 run per scenario, quindi **il p95 delle run
coincide con il massimo** e va letto come tale; 200 pagine, 50 dettagli, 5
query, 5 cancel. Le latenze del banco includono il polling (2 ms per lo
stato della run, 1 ms per le query). RSS/VmHWM del banco includono il runtime
di test e il generatore degli input; la RSS non scende necessariamente dopo il
drop (l'allocatore trattiene memoria).

## Bridge: dispatcher reale, senza WebView

Binario di test `aa0b4e45…` ([hash](T-MIG-P7-04-perf/bridge-test-binary.sha256)),
ricevute `perf-<scenario>.json`. Tutti gli esiti hanno `completeness:
complete`, `truncated: false` e il conteggio dell'oracolo; tutti i cancel
sono `cancelled` dopo l'avvio della validazione; nessuno spool resta dopo il
drop.

| Scenario | Diagnostiche | Run p50 / max (n=5) | Pagina 128 p50 / p95 / max (n=200) | Dettaglio p50 / p95 | Query per codice p50 | Query per riga p50 | Cancel → terminale p50 | RSS prima → dopo le run (MiB) | Picco (MiB) |
|---|---:|---|---|---|---|---|---|---|---:|
| stress-300k | 300.000 | 492 / 497 ms | 2,0 / 2,5 / 3,0 ms | 0,05 / 0,08 ms | 385 ms | 391 ms | 2,2 ms | 19 → 28 | 30 |
| stress-1m | 1.000.000 | 2.260 / 2.319 ms | 2,8 / 3,3 / 4,3 ms | 0,06 / 0,07 ms | 1.230 ms | 1.232 ms | 2,2 ms | 19 → 45 | 47 |
| cad-shape-0 | 0 | 287 / 353 ms | — | — | — | — | — | 20 → 214 | 214 |
| cad-shape-1 | 1.882 | 310 / 361 ms | 2,4 / 2,8 / 3,3 ms | 0,07 / 0,12 ms | 4,4 ms | 3,4 ms | 2,2 ms | 20 → 215 | 217 |
| cad-shape-100 | 187.926 | 1.204 / 1.242 ms | 2,4 / 3,2 / 4,0 ms | 0,07 / 0,11 ms | 296 ms | 300 ms | 2,1 ms | 20 → 187 | 232 |

La prima query non filtrata risponde in 0,04–0,05 ms: riusa l'indice
costruito alla pubblicazione. Spool su disco: 103 MB (300k), 344 MB (1M),
177 MB (CAD 100%). La run del banco termina allo stato `terminal`, quindi
include la scansione dell'indice alla pubblicazione.

## Chiamata diretta: CLI sugli stessi byte

`perf-direct.json`, CLI allo SHA `325d4d7`, 5 run per scenario, exit code
e `total_errors` verificati.

| Scenario | Wall p50 / max | Picco RSS |
|---|---|---:|
| stress-300k | 32,99 / 33,86 s | 15 MiB |
| stress-1m | 119,5 / 128,6 s | 15 MiB |
| cad-shape-0 | 477 / 491 ms | 201 MiB |
| cad-shape-1 | 807 / 819 ms | 201 MiB |
| cad-shape-100 | 30,97 / 32,16 s | 219 MiB |

Il bundle SYNTHETIC è passato alla CLI come directory esterna con gli stessi
file del bundle embedded (la CLI release non lo include).

## Binario di prodotto (WebKitGTK)

Binario `dbc4e368cf0a68b4df41095223442f2c67b265f1b2d9ed707d1fb8f7df919929`,
[ricevuta](T-MIG-P7-04-perf/native-receipt.json), una sessione per stress,
uscita 0 e nessuno spool residuo.

| Misura | stress-300k | stress-1m |
|---|---|---|
| Avvio → finestra mappata | 810 ms | 625 ms |
| «Avvia analisi» → JSONL pubblicato (prima dell'indice) | 405 ms | 1.171 ms |
| Selezione Home/End → primo cambio visibile, p50 / p95 / max (n=20) | 142 / 159 / 167 ms | 137 / 159 / 162 ms |
| «Pagina 2»/«Pagina 1» → primo cambio visibile, p50 / p95 / max (n=10) | 104 / 149 / 149 ms | 106 / 117 / 117 ms |
| Tempo massimo di un frame grim (risoluzione) | 65 ms | 60 ms |
| RSS / PSS totali a riposo | 435 / 295 MiB | 438 / 294 MiB |
| RSS / PSS totali dopo run, selezioni e paging | 516 / 371 MiB | 530 / 384 MiB |
| di cui WebKitWebProcess (RSS a riposo → fine) | 222 → 283 MiB | 222 → 285 MiB |
| di cui processo app (RSS a riposo → fine) | 151 → 171 MiB | 153 → 183 MiB |

Le latenze native includono il dispatch `hyprctl`, il cambio di focus e la
cattura: la loro risoluzione è il tempo di un frame grim (≤65 ms). I primi
campioni (≈57 ms) indicano il fondo strumentale. I primi due cambi di pagina
non sono in cache, i successivi sì (CACHE_PAGES). Cattura:
[1M paginato](T-MIG-P7-04-perf/stress-1m-paged-1366x768.png).

## Budget strutturali P0-07 (le soglie ratificate)

| Budget | Esito misurato |
|---|---|
| Esito e report invariati | ogni run ha il conteggio dell'oracolo, `complete`, non troncata |
| Un job per istanza, cancel con terminale reale | 20 cancel (4 scenari con diagnostiche × 5), tutti `cancelled`, terminale in ≈2 ms dalla richiesta |
| Input/diagnostici in streaming Rust, nessun bulk in JS | pagine di 128 righe; la RSS del WebKitWebProcess è la stessa a 300k e 1M (283 contro 285 MiB) |
| Indice O(N) dichiarato (8×N) | RSS del bridge da 28 MiB (300k) a 45 MiB (1M) dopo le run |
| Reattività | pagina e dettaglio in pochi ms nel bridge; input→cambio visibile ≈100–160 ms nativo, compresa la risoluzione dello strumento |
| Durata | nessun parallelismo deciso; colli di bottiglia sotto |

## Rilievi

1. **Memoria del motore Full sulla forma CAD.** ≈200 MiB di RSS per 8,7 MB
   di input, con 0 diagnostiche e uguale nella CLI (201 MiB), quindi è il
   motore Full e non il bridge. Non c'è soglia per giudicarlo; è il dato da
   portare in U-PERF-02/G-PERF per il CAD reale.
2. **CLI: scrittura JSONL non bufferizzata (preesistente, core/CLI).**
   `src/cli/command.rs` passa a `JsonlSink` il `File` dello spool senza
   `BufWriter`. Con molte diagnostiche la CLI è da 26 a 67 volte più lenta del
   desktop sugli stessi input (300k: 33 s contro 0,49 s; 1M: 119,5 s contro 2,26 s; CAD 100%: 31 s
   contro 1,2 s). Il desktop bufferizza (`jobs.rs`). La correzione tocca la
   CLI, fuori dallo scope MIG: va decisa dall'autore (P7-07 o una task
   dedicata). I byte prodotti non cambierebbero.
3. **Query filtrate O(N).** Da 0,3 s (188k) a 1,23 s (1M), costruite fuori
   dal thread IPC (P6-02): il RSK-MIG-01 atteso, nessuna regressione.
4. **Renderer bounded.** La memoria WebKit non dipende da N.

## Test

| Verifica | Esito |
|---|---|
| 5 scenari del banco (`LINTRA_PERF_SCENARIO=…`, TMPDIR su disco) | MEASURED, oracolo rispettato |
| `python3 tests/perf_direct.py <cli> <inputs> <out>` | PASS (0), 25 run |
| `python3 tests/perf_native.py <bin> <inputs> <out>` | PASS (0), 2 sessioni |
| `cargo fmt -- --check` / `cargo test --locked --release …` / `cargo clippy … --all-targets -D warnings` / `cargo build …` | PASS / 94 passed, 3 ignored / PASS / PASS |
| `npm run lint` / `npm test` | PASS / 198 PASS |
| `python3 tests/security_audit.py` / `native_smoke.py` | PASS / PASS |
| Windows/WebView2, CI remota | NOT_RUN: checkpoint del blocco P7 |
| GUI nativa sulla forma CAD in Full | NOT_RUN: qualifica Full end-to-end in T-MIG-P7-09 |
| Intervalli di frame (requestAnimationFrame) | NOT_MEASURED: nessuna sonda nel bundle di release |

`npm ci` locale bloccato da engine-strict (Node 26.13.1 contro il pin
26.13.0): `node_modules` copiati dallo stesso lockfile, come in P7-03.

## Rischi residui

- Una sola macchina Linux, non isolata; nessuna misura Windows.
- n=5 per le run: il p95 è il massimo.
- La forma CAD non ha le regole CAD: il costo del profilo reale resta da
  misurare con l'esecutore storico (U-PERF-02).
- Le latenze native hanno la risoluzione di un frame grim.

Prossime tecnicamente disponibili: T-MIG-P7-05, T-MIG-P7-06.
