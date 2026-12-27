# T-MIG-P7-04 — Benchmark 300k/1M e profiling end-to-end

> **Nota (T-UR-163, 27 dicembre 2026).** Le misure native di questo dossier riguardano il binario
> indicato qui, che incorporava SYNTHETIC. Dalla decisione D-03 il prodotto incorpora solo CAD e
> SIOC: `perf_native.py` e `windows_capture.ps1 -Perf` gli danno SYNTHETIC come bundle esterno e
> leggono nel report pubblicato lo schema della run prima di misurare altro. Non sono state ripetute.

Data 27 novembre 2026. Stato: **DONE**. Review Codex round 1 CHANGES su
`94d02f6` (R1 cleanup del figlio CLI, R2 provenienza degli input), round 2
CHANGES su `4123d94` (R3 setup Windows del banco, R4 documentale), round 3
APPROVED su `3d88894` con i residui R4 recepiti nell'handoff
(`lintra-review-handoffs/T-MIG-P7-04.review-{1,2}.md`,
`T-MIG-P7-04-CODEX-REVIEW.md`). Integrazione autorizzata dall'autore per
fast-forward di `integration`, senza push. Windows/WebView2 e CI remota
NOT_RUN, al checkpoint del blocco P7; G-MIG-7 e G-PERF NOT_VERIFIED.
Prerequisito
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
  `perf_write_inputs_for_the_direct_call` (`#[ignore]`) scrive **una sola
  volta** bundle e input su disco; `perf_end_to_end_through_the_dispatcher`
  (`#[ignore]`, uno scenario per processo tramite `LINTRA_PERF_SCENARIO`,
  così VmHWM appartiene allo scenario) legge quei file
  (`LINTRA_PERF_INPUTS_DIR`) e registra file letti e `schema_hash`
  compilato; `cad_shape_inputs_have_the_observed_counts_widths_and_defect_oracle`
  (eseguito sempre) controlla conteggi, larghezze, oracolo dei difetti,
  eventi esistenti e compilazione del flusso. Ogni conteggio di diagnostiche
  è confrontato con l'oracolo prima di tenere un tempo.
- `tests/perf_manifest.py`: manifest SHA-256 di input e schemi (`write`,
  `check`).
- `tests/perf_direct.py`: la chiamata diretta (CLI) sugli stessi file, una
  run per processo figlio con picco RSS da `os.wait4`; verifica gli hash dei
  file letti contro il manifest prima delle run e registra lo `schema_hash`
  di ogni summary. Termina e raccoglie il figlio se l'attesa viene
  interrotta (`--self-test`).
- `tests/perf_native.py`: misure del binario di prodotto (WebKitGTK), con
  hash dell'input e della sua copia per il dialogo.
- Nessuna modifica di produzione, dipendenze, contratto IPC, CSP o CI.

## Protocollo e provenienza

`T-MIG-P7-04-perf/campaign.sh` (eseguito, [log](T-MIG-P7-04-perf/campaign.log)):
input scritti una volta e resi di sola lettura (`chmod -R a-w`), manifest
di 19 file ([input-manifest.json](T-MIG-P7-04-perf/input-manifest.json)),
poi bridge, CLI e nativo in sequenza; il manifest viene scritto insieme
agli input (`PERF_MANIFEST_WRITTEN`) e verificato dopo ciascuno dei tre
percorsi (3 × `PERF_MANIFEST_OK`). Gli hash si
calcolano fuori dagli intervalli cronometrati.
[provenance.json](T-MIG-P7-04-perf/provenance.json) lega per scenario gli
SHA-256 dei file letti, lo `schema_hash` del bridge e della CLI (uguali in
tutti e 5 gli scenari: `99f89afe…` per SYNTHETIC, `cea5804d…` per la forma
CAD) e, per gli stress, gli hash dell'input e della copia usati dal
binario nativo (uguali al manifest). Binari: banco
`c500e74c…` ([hash](T-MIG-P7-04-perf/bridge-test-binary.sha256)), prodotto
`dbc4e368…`, CLI allo SHA `325d4d7`.

Le misure del round 1 (SHA `94d02f6`) non registravano gli hash degli
input: sono **sostituite** da queste e restano solo nella storia Git; non
attribuisco loro un'identità di input che non hanno verificato.

## Ambiente e fattori confondenti

Intel i7-1185G7 (4 core, 8 thread), 16 GB RAM, NVMe, CachyOS kernel
7.3.5-2, WebKitGTK 2.54.3, Hyprland, 1366×768 a scala 1. Build release
`x86_64-unknown-linux-gnu --features tauri/custom-protocol`. Durante le
misure erano aperti VSCodium e altre applicazioni dell'autore (MemAvailable
6,3–9,5 GB, swap in uso): portatile non isolato, stato termico e di
alimentazione non controllati. La variabilità fra sessioni è grande: lo
stesso banco ha misurato la run 300k a 492 ms nel round 1 e a 781 ms nel
round 2. I numeri valgono come ordine di grandezza, non come riferimento
stabile. Ripetizioni: 5 run per scenario, quindi **il p95 delle run coincide
con il massimo**; 200 pagine, 50 dettagli, 5 query, 5 cancel. Le latenze del
banco includono il polling (2 ms per lo stato della run, 1 ms per le
query). RSS/VmHWM del banco includono il runtime di test; la RSS non scende
necessariamente dopo il drop (l'allocatore trattiene memoria).

## Bridge: dispatcher reale, senza WebView

Ricevute `perf-<scenario>.json`. Tutti gli esiti hanno `completeness:
complete`, `truncated: false` e il conteggio dell'oracolo; tutti i cancel
sono `cancelled` dopo l'avvio della validazione; nessuno spool resta dopo il
drop. La run va dallo start allo stato `terminal`: comprende validazione,
pubblicazione e scansione dell'indice, non separate tra loro.

| Scenario | Diagnostiche | Run p50 / max (n=5) | Pagina 128 p50 / p95 / max (n=200) | Dettaglio p50 / p95 | Query per codice p50 | Query per riga p50 | Cancel → terminale p50 | RSS prima → dopo le run (MiB) | Picco (MiB) |
|---|---:|---|---|---|---|---|---|---|---:|
| stress-300k | 300.000 | 781 / 869 ms | 3,1 / 3,4 / 4,4 ms | 0,07 / 0,12 ms | 457 ms | 441 ms | 2,2 ms | 19 → 28 | 30 |
| stress-1m | 1.000.000 | 2.500 / 2.543 ms | 3,0 / 3,3 / 5,8 ms | 0,07 / 0,13 ms | 1.417 ms | 1.414 ms | 2,2 ms | 19 → 45 | 47 |
| cad-shape-0 | 0 | 425 / 504 ms | — | — | — | — | — | 19 → 214 | 214 |
| cad-shape-1 | 1.882 | 440 / 563 ms | 3,6 / 5,0 / 8,0 ms | 0,10 / 0,10 ms | 6,9 ms | 8,0 ms | 2,2 ms | 19 → 214 | 217 |
| cad-shape-100 | 187.926 | 1.811 / 1.857 ms | 3,6 / 4,3 / 12,3 ms | 0,10 / 0,11 ms | 472 ms | 470 ms | 2,2 ms | 19 → 232 | 234 |

La prima query non filtrata risponde in ≈0,05 ms perché riusa l'indice
costruito alla pubblicazione.

## Chiamata diretta: CLI sugli stessi byte

`perf-direct.json`, CLI allo SHA `325d4d7`, 5 run per scenario, exit code,
`total_errors` e hash degli input verificati.

| Scenario | Wall p50 / max | Picco RSS |
|---|---|---:|
| stress-300k | 36,93 / 37,06 s | 21 MiB |
| stress-1m | 126,2 / 127,2 s | 22 MiB |
| cad-shape-0 | 465 / 491 ms | 201 MiB |
| cad-shape-1 | 785 / 801 ms | 201 MiB |
| cad-shape-100 | 31,15 / 31,43 s | 219 MiB |

Il bundle SYNTHETIC è passato alla CLI come directory esterna con gli stessi
file del bundle embedded (la CLI release non lo include); lo `schema_hash`
coincide con quello del bridge.

## Binario di prodotto (WebKitGTK)

Binario `dbc4e368cf0a68b4df41095223442f2c67b265f1b2d9ed707d1fb8f7df919929`,
[ricevuta](T-MIG-P7-04-perf/native-receipt.json), una sessione per stress,
uscita 0 e nessuno spool residuo.

| Misura | stress-300k | stress-1m |
|---|---|---|
| Avvio → setup della finestra completato (non il primo frame) | 1.002 ms | 560 ms |
| «Avvia analisi» → JSONL pubblicato (prima dell'indice) | 407 ms | 1.203 ms |
| Selezione Home/End → primo cambio visibile, p50 / p95 / max (n=20) | 115 / 146 / 171 ms | 118 / 155 / 162 ms |
| «Pagina 2»/«Pagina 1» → primo cambio visibile, p50 / p95 / max (n=10) | 113 / 168 / 168 ms | 101 / 161 / 161 ms |
| Tempo massimo di un frame grim (risoluzione) | 71 ms | 74 ms |
| RSS / PSS totali a riposo | 435 / 297 MiB | 439 / 298 MiB |
| RSS / PSS totali dopo run, selezioni e paging | 511 / 370 MiB | 524 / 382 MiB |
| di cui WebKitWebProcess (RSS a riposo → fine) | 220 → 275 MiB | 222 → 279 MiB |
| di cui processo app (RSS a riposo → fine) | 152 → 174 MiB | 154 → 183 MiB |

Le latenze native misurano il **primo cambiamento** della finestra, non la
fine del caricamento di dettaglio o pagina; includono dispatch `hyprctl`,
focus e cattura, con la risoluzione di un frame grim (≤74 ms). I primi due
cambi di pagina non sono in cache, i successivi sì (CACHE_PAGES). La misura
di avvio arriva al termine della configurazione della finestra tramite il
compositor (meno la pausa fissa di 3 s), non al primo frame mappato. Cattura:
[1M paginato](T-MIG-P7-04-perf/stress-1m-paged-1366x768.png).

## Budget strutturali P0-07 (le soglie ratificate)

| Budget | Esito misurato |
|---|---|
| Esito e report invariati | ogni run ha il conteggio dell'oracolo, `complete`, non troncata |
| Un job per istanza, cancel con terminale reale | 20 cancel (4 scenari con diagnostiche × 5), tutti `cancelled`, terminale in ≈2 ms dalla richiesta |
| Input/diagnostici in streaming Rust, nessun bulk in JS | pagine di 128 righe; la RSS del WebKitWebProcess è quasi la stessa a 300k e 1M (275 contro 279 MiB) |
| Indice O(N) dichiarato (8×N) | RSS del bridge da 28 MiB (300k) a 45 MiB (1M) dopo le run |
| Reattività | pagina e dettaglio in pochi ms nel bridge; input → primo cambio visibile ≈100–170 ms nativo, compresa la risoluzione dello strumento |
| Durata | nessun parallelismo deciso; colli di bottiglia sotto |

Queste misure non chiudono da sole il protocollo P0-07 né G-MIG-7/G-PERF:
preflight/hash, passate e costruzione dell'indice non sono profilati
separatamente, gli intervalli di frame non sono misurati e manca Windows.

## Rilievi

1. **Memoria del motore Full sulla forma CAD.** ≈200 MiB di RSS per 8,7 MB
   di input, con 0 diagnostiche e uguale nella CLI (201 MiB), quindi è il
   motore Full e non il bridge. Non c'è soglia per giudicarlo; è il dato da
   portare in U-PERF-02/G-PERF per il CAD reale. La forma CAD ha join e
   proiezioni ma nessuna regola cross-record: non esercita le regole CAD.
2. **CLI: scrittura JSONL non bufferizzata (preesistente, core/CLI).**
   `src/cli/command.rs` passa a `JsonlSink` il `File` dello spool senza
   `BufWriter`. Con molte diagnostiche la CLI è da 17 a 50 volte più lenta del
   desktop sugli stessi byte (300k: 36,9 s contro 0,78 s; 1M: 126 s contro
   2,5 s; CAD 100%: 31 s contro 1,8 s). Il desktop bufferizza (`jobs.rs`).
   La correzione tocca la CLI, fuori dallo scope MIG: va decisa dall'autore
   (P7-07 o una task dedicata). I byte prodotti non cambierebbero.
3. **Query filtrate O(N).** Da 0,47 s (188k) a 1,4 s (1M), costruite fuori
   dal thread IPC (P6-02): il RSK-MIG-01 atteso, nessuna regressione.
4. **Renderer bounded.** La memoria WebKit non dipende da N.

## Round 2 (review Codex round 1: CHANGES)

Rapporto `lintra-review-handoffs/T-MIG-P7-04.review-1.md` su `94d02f6`.

- **R1 (P2), corretto.** `perf_direct.run` termina e raccoglie il figlio se
  `os.wait4` esce con un'eccezione o un'interruzione (terminate, kill dopo
  10 s), poi la rilancia; il percorso normale e la misura RSS restano
  invariati. `python3 tests/perf_direct.py --self-test` avvia figli reali,
  aspetta che siano pronti, simula l'interruzione e verifica la raccolta:
  SIGTERM nel caso normale, SIGKILL per un figlio che ignora SIGTERM. Con il
  `run()` di `94d02f6` lo stesso test fallisce (`returncode` None, figlio
  vivo; raccolto poi a mano).
- **R2 (P2), corretto.** Input scritti una volta, manifest verificato prima e
  dopo ogni percorso, bridge sugli stessi file, `provenance.json` con hash e
  `schema_hash` concordanti. Ripetute tutte le misure dei tre percorsi,
  perché le precedenti non avevano provenienza.
- **Osservazioni recepite.** Misura di avvio rinominata
  (`launch_to_setup_ms`); latenze native dichiarate come primo cambiamento
  visibile; run del bridge dichiarate come validazione più pubblicazione;
  forma CAD senza regole cross-record; perimetro P0-07 non chiuso da sola
  questa task.

## Round 3 (review Codex round 2: CHANGES)

Rapporto `lintra-review-handoffs/T-MIG-P7-04-CODEX-REVIEW.md` su `4123d94`.

| Rilievo | Esito |
|---|---|
| R3 MAJOR: su Windows `Bench::new` non segnala pronto il guard delle risorse WebView, quindi il test sempre attivo del generatore riceve `IPC_TECHNICAL_FAILURE` alla prima `app_info` | Corretto in `state/perf.rs`: sotto `cfg(target_os = "windows")` il banco imposta `resource_guard_ready` come gli helper di `state.rs` e `state/fuzz.rs`. Il guard di produzione e il test restano invariati. Su Windows non è stato eseguito nulla: la prova spetta al checkpoint P7 |
| R4 MINOR: la sintesi indicava 4 × `PERF_MANIFEST_OK` e i tempi del round 1 | Corretto: il dossier ora riporta una scrittura e 3 verifiche, come `campaign.log`. La sintesi dell'handoff usa i numeri del round 2. Nessuna nuova campagna |

Verifiche Linux (log in `~/.cache/lintra-p704-out/r3/`): `cargo fmt --check`
PASS (0); `cargo test --locked --release --target x86_64-unknown-linux-gnu
--features tauri/custom-protocol -j 2` PASS (0), 94 passed, 3 ignored;
clippy `--all-targets -D warnings` PASS (0); build PASS (0), binario
`dbc4e368…` invariato (il modulo è `#[cfg(test)]`). Il controllo
`clippy --target x86_64-pc-windows-gnu` è BLOCKED (101): manca
`x86_64-w64-mingw32-gcc` per `libsqlite3-sys`, quindi il ramo Windows non è
stato compilato in locale.

## Test

| Verifica | Esito |
|---|---|
| `campaign.sh` (manifest scritto + 3 verifiche, 5 scenari del banco, CLI, nativo) | PASS (0), `CAMPAIGN_R2_DONE` |
| `python3 tests/perf_direct.py --self-test` | PASS (0); con il `run()` di `94d02f6`: FAIL atteso |
| `cargo fmt -- --check` / `cargo test --locked --release …` / `cargo clippy … --all-targets -D warnings` / `cargo build …` | PASS / 94 passed, 3 ignored / PASS / PASS (binario `dbc4e368…`, identico a quello misurato) |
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
- Le latenze native hanno la risoluzione di un frame grim e misurano il
  primo cambiamento visibile.
- Grande variabilità fra sessioni sulla stessa macchina (vedi ambiente).

Prossime tecnicamente disponibili: T-MIG-P7-05, T-MIG-P7-06.
