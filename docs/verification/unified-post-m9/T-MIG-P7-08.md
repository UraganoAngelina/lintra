# T-MIG-P7-08 — Gate sicurezza/performance e release candidate (G-MIG-7)

Data 1 dicembre 2026. Stato: **DONE** per decisione dell'autore del
1° dicembre (vedi [Decisione dell'autore](#decisione-dellautore)): G-MIG-7
PASS con gli intervalli di frame su Windows esclusi esplicitamente. Il
rework non è stato rivisto da Codex: l'autore ha autorizzato integrazione e
chiusura senza un secondo round. Integrazione per fast-forward di
`integration` a `8a9cbfc`, senza push; chiusura nello stato unificato. Round 1 (`e380821`) **BLOCKED** da Codex
(`lintra-review-handoffs/T-MIG-P7-08.review-1.md`): misure prestazionali
incomplete (R1), due MAJOR del banco privacy (R2, R3), geometria del 200%
(R4); risposta in [Rework del round 1](#rework-del-round-1). Prerequisiti
T-MIG-P7-01…P7-07 e T-MIG-P7-09 DONE. Branch `work/T-MIG-P7-08` da
`integration` `51d56d9`, worktree `/home/alberto/Desktop/LINTRA/lintra-p7-08`.

**Codice qualificato:** `51d56d90e369d0ff5907a98caa191bc0f432abaa`
(`integration`, pushato con l'autorizzazione dell'autore del 1° dicembre).
Questo branch aggiunge solo strumenti di prova (`apps/lintra-desktop/tests/`)
e documentazione: nessun file di prodotto cambia rispetto a `51d56d9`
(`git diff --stat 51d56d9 HEAD -- ':!apps/lintra-desktop/tests' ':!docs'` vuoto).

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P7-08.md` («Gate
security/performance include scorecard Full end-to-end con 300k/1M
sintetici»); MIGRATION_PLAN v1.1 §10, G-MIG-7 (QG-1..4/QG-6/QG-7 + N-31:
XSS/CSP/PHI/races, qualifica Full end-to-end, benchmark 300k/1M p95/RSS,
native regression SQLite senza dati reali) e §10.1 (misure, nessuna soglia
inventata); dossier P7-01…P7-07, P7-09 e il modello del checkpoint
precedente (`G-MIG-6.md`). Il `TASK_PROMPTS/T-MIG-P7-08.md` originale non è
nel kit.

## Esito

**G-MIG-7 PASS per decisione dell'autore.** L'unica voce non misurata, gli
**intervalli di frame su Windows**, è esclusa esplicitamente dal gate
dall'autore (sotto); prima della decisione il gate era BLOCKED perché
quella voce non è misurabile nella VM. Il protocollo (MIGRATION_PERFORMANCE_BUDGET,
riga 19 e 62) li richiede per OS e una scheda incompleta non rende PASS il
gate; serve una decisione dell'autore (vedi
[Decisione richiesta](#decisione-richiesta)). Tutte le altre voci hanno
un'evidenza sul codice `51d56d9` o su uno SHA con lo stesso codice di
prodotto: CI remota, Windows 11 MSVC/WebView2, Linux, P7-09, P7-07. Nessuna
soglia numerica è ratificata: le misure sono riportate, non giudicate.

| Voce di G-MIG-7 | Evidenza | Esito |
|---|---|---|
| QG-1: fmt/clippy/test workspace e frontend CI | CI46632946691 e Desktop46632953655 su `51d56d9` | PASS |
| QG-2: Linux + Windows MSVC nativi sullo stesso SHA | stesse CI; VM Windows 11 MSVC su `git archive` dello SHA degli strumenti (prodotto = `51d56d9`) | PASS |
| QG-3: vincoli di layer | passo «Verify workspace and core dependency boundary» dei job Verify (Linux, MSVC) | PASS |
| QG-4: golden byte-identici e ordine | CI, confronto byte JSONL Linux/Windows; P7-07 (CLI baseline contro corrente); export Windows `r.jsonl` = CLI | PASS |
| QG-6: memoria in streaming | benchmark 300k/1M sotto: bridge (Linux, MSVC), CLI, binario (WebKitGTK, WebView2), memoria per processo | misurato |
| QG-7: parità visiva semantica | CI, pixel tema e regressione UI; catture WebView2 100% e 200% | PASS |
| XSS/CSP | audit della policy (27 controlli) su Linux; iniezione nativa Linux e **WebView2** con collector loopback a 0 connessioni | PASS |
| PHI (privacy DOM/log/temp/cache) | campagna privacy Linux e **WebView2** (profilo EBWebView, configurazione, TEMP, dump, WER) | PASS, limiti dichiarati |
| Race e cleanup | P7-05; chiusura durante la run su Windows 100% e 200% (exit 0, nessuno spool) | PASS |
| Qualifica Full end-to-end | scorecard P7-09 su `783473c` (prodotto = `51d56d9`), Linux PASS, Windows 53/53 | PASS |
| Benchmark 300k/1M p95/RSS, per fase e per OS | sotto: Linux e Windows (bridge con fasi, binario con latenze e memoria per processo) | misurato |
| Intervalli di frame per OS | Linux: `WAYLAND_DEBUG`, misurati; **Windows: NOT_MEASURED** (VM senza GPU, PresentMon non riceve present) | Linux misurato; Windows **escluso dall'autore** |
| Native regression SQLite senza dati reali | P7-07, golden e storico byte-identici contro la baseline `cb70bee` | PASS |

## Run remote sullo SHA

| Run | Workflow / ref | Esito |
|---|---|---|
| 46632946691 | CI, `workflow_dispatch` su `integration` (`51d56d9`) | success: Verify Linux e Windows MSVC, reopen snapshot nelle due direzioni, pixel del tema e regressione UI, **confronto byte JSONL Linux/Windows**; `Qualify UI archives` skipped (solo con `ui_packaging`) |
| 46632953655 | Desktop adapter, `workflow_dispatch` su `integration` (`51d56d9`) | success: build e smoke Linux X11; build Windows (lint, test e build frontend, fmt/test/Clippy/build MSVC) |

Push di `integration` da `3b21cce` a `51d56d9` (fast-forward, 33 commit)
autorizzato dall'autore il 1° dicembre. Log e metadati in
[T-MIG-P7-08-evidence/ci/](T-MIG-P7-08-evidence/ci/).

## Strumenti aggiunti (solo test)

- `tests/windows_capture.ps1`, per le voci che P7-02, P7-03 e P7-06 avevano
  lasciato al checkpoint:
  - `-Flows` esegue anche `injection-results`, `injection-detail` e
    `injection-domain-values` sul bundle ostile di `native_capture.py`, con
    gli stessi tasti, e un collector TCP loopback sulla stessa porta
    (49183): ogni scenario fallisce se il collector riceve una connessione;
  - `-Privacy -Flows` esegue le sessioni `closed` e `killed` di
    `privacy_capture.py` su WebView2 (dettaglio sotto);
  - `-Scale2 -Flows` aggiunge griglia e valori del dominio di Risultati;
  - uno scenario il cui rendering non si stabilizza lascia due fotogrammi a
    un secondo di distanza; la ricevuta usa `ConvertTo-Json -Depth 10`
    (con 6 i conteggi per file dello spool venivano scritti come nome di tipo).
- `tests/windows_fixtures.py`: bundle e input ostili e del sentinel, con i
  costruttori Linux.

## Windows 11 VM (`Windows11-Lintra-Test`)

Procedura di G-MIG-6 e P7-09: snapshot `LINTRA-P7-09-PRETEST-20261130`,
account standard `lintra-agent`, toolchain 1.99.1 MSVC, root nuovo
`LintraQualification\P7-08`. Sorgenti `git archive 6366512` (zip
`761fe474…`; `6366512` ha il prodotto di `51d56d9`), `dist` compilato su
Linux dagli stessi sorgenti (`fc6524c5…`), fixture di `windows_fixtures.py`.
Autologon temporaneo con Sysinternals Autologon (firma Microsoft valida,
`5d96bbc4…`), task pianificati Interactive/Limited, sessione console 1 non
elevata. Alla fine i task sono stati rimossi, la VM spenta e riportata allo
snapshot.

| Verifica (`windows_full_build.ps1`, root nuovo) | Esito |
|---|---|
| `cargo fmt -- --check`, `test --release` (desktop), `clippy -D warnings`, `build` | PASS (0) ciascuno; `lintra-desktop.exe` `5aa4d66a1b805bf2f5a3eab5917377e5e192c43ae893d041e06c5a40fabc0c71` |
| `clippy --test cli_full` MSVC e i 18 casi del contratto Full | PASS (0) ciascuno, `BUILD_DONE` ([exit code](T-MIG-P7-08-evidence/windows/exit-codes.txt), [manifest](T-MIG-P7-08-evidence/windows/manifest.json)) |

Catture, sempre con l'exe `5aa4d66a…` (hash in ogni ricevuta uguale al manifest):

| Giro | Esito |
|---|---|
| 1, `-Flows` 100% (P5, P6, Full e i 3 di iniezione) | 32/33 PASS, chiusura durante la run PASS (exit 0 in 0,1 s); `budget-warning` FAIL «Rendering did not become stable», vedi sotto ([ricevuta](T-MIG-P7-08-evidence/windows/flows/receipt.json)) |
| `budget-warning` con `live` (banco finale `0a13385`) | PASS, exit 0 ([ricevuta](T-MIG-P7-08-evidence/windows/flows-budget-live/receipt.json)) |
| 2, `-Privacy` | `closed` e `killed` PASS, exit 0 ([ricevuta](T-MIG-P7-08-evidence/windows/privacy/receipt.json)) |
| 3, `-Scale2 -Flows` a 192 DPI (1920×1080, 200%) | 11/11 PASS, chiusura durante la run PASS (exit 0 in 0,11 s) ([ricevuta](T-MIG-P7-08-evidence/windows/scale2/receipt.json)) |

**Iniezione su WebView2.** Nei tre scenari il testo ostile compare letterale
in griglia, nome del campo, messaggio, guida e dominio (`"<a>"`): nessun
elemento attivo nasce dai dati e il collector registra **0 connessioni** per
ciascuno scenario. Controllato a vista sulle tre catture.

**Privacy su WebView2** (sentinel sintetico `ZQPRIVACYSENTINEL7Q3`, cercato in
ASCII e UTF-16LE con lettura condivisa):
- `closed`: con l'app aperta lo spool della run contiene il report con il
  sentinel (2 occorrenze in `errors.jsonl`); dopo la chiusura normale exit 0,
  nessuno spool, nessun file con il sentinel nel profilo
  `%LOCALAPPDATA%\it.lintra.desktop` (EBWebView, 189 file, 4,9 MB, tutti
  letti), nella configurazione `%APPDATA%\it.lintra.desktop`, nel TEMP della
  sessione, in `CrashDumps` e in `WER`. Il dettaglio mostra il valore letto
  (cattura). Nessun collegamento a `sentinel.txt` nei file recenti.
- `killed`: TerminateProcess con il report pubblicato (exit −1). Resta un
  solo spool, proprietario l'account, ACL ereditata con FullControl solo per
  SYSTEM, Administrators e l'account, nessuna regola per Everyone, Users,
  Authenticated Users o Guests. Il nuovo avvio sullo stesso TEMP mostra
  «Nessun report disponibile», esce con 0 e lascia lo spool identico
  (nomi, dimensioni e SHA-256). Nessun sentinel fuori dallo spool dopo il
  kill e dopo il riavvio.
- Crash dump: non provocato (nessun modo esterno di far crashare l'app senza
  un debugger). Registrata la policy: nessuna chiave `LocalDumps` in HKLM o
  HKCU, nessun report WER che nomini l'app.

**200%.** Ogni avvio a 192 DPI, su work area fisica 1280×704: client
1254×632 pixel fisici, cioè viewport 627×316 CSS (ricevuta, primo
scenario; correzione R4: nel round 1 avevo scritto 1920×1080, la risoluzione
della cattura `virsh`, non quella del desktop del guest). Finestra
predefinita dentro la work area;
Risultati (griglia) e valori del dominio senza overflow orizzontale (viste
del difetto corretto in P7-06).

**Export.** I file salvati dall'app su Windows: `r.jsonl` (2672 byte,
`00b012d5…`) è **identico** all'output `--errors` della CLI dello SHA
(`lintra validate` su `fields.txt`, bundle embedded, exit 2 = INVALID,
3 diagnostiche); `rf.xlsx`: `full_xlsx_oracle.py` PASS contro `lintra
validate-flow` (3 diagnostiche, 68 righe di riepilogo).

### Incidenti durante la prova

Nessuno riguarda il prodotto.

1. **`budget-warning` non si stabilizza.** Fallito anche da solo. I due
   fotogrammi conservati dal banco differiscono solo nella barra di
   avanzamento: dal commit `616a281` la barra indeterminata di una run attiva
   è animata in CSS, e una run in attesa della scelta D09 è attiva (dialogo
   modale davanti). In P5-08 lo scenario passava perché la barra era ferma,
   cioè il difetto corretto da `616a281`. Lo scenario ora è `live`, come gli
   altri stati con run attiva; il controllo del cambio di pixel resta.
   Ricevute dei due tentativi in [windows/attempts/](T-MIG-P7-08-evidence/windows/attempts/).
2. **Fixture e launcher.** Il primo `fixtures.zip` non aveva la cartella
   `fixtures/` in testa: estratto nel root, `-Flows ...\fixtures` mancava e
   il banco si è fermato prima del suo `try`, chiudendo anche il launcher
   senza log né exit code. Lo zip è stato rifatto con il prefisso (stesso
   contenuto file per file; il `fixtures_sha256` del manifest, `21ea220f…`,
   è quello dello zip senza prefisso, l'estratto valido è `352cb4ef…`). Il
   [launcher](T-MIG-P7-08-evidence/windows/launch.ps1) intercetta ora un
   errore precoce, lo scrive nel log e registra exit 2.
3. **Banco aggiornato nella VM.** Dopo la build, `tests\windows_capture.ps1`
   nella VM è stato sostituito con le versioni committate `ae63304`,
   `0237187` e infine `0a13385` (SHA-256 verificato dopo ogni copia, parser
   di PowerShell PASS). Il file non entra nell'exe; il giro 1 e il primo
   giro privacy (in `attempts/`, conteggi troncati dalla profondità JSON)
   sono stati eseguiti con `6366512`, gli altri con il banco finale.
4. **Defender.** Dopo il riavvio per l'autologon «Windows Defender Cache
   Maintenance» ha tenuto la VM occupata per oltre 30 minuti. Su
   autorizzazione dell'autore i task pianificati di Defender sono stati
   fermati e disattivati (solo nella VM, annullato dallo snapshot); la
   protezione in tempo reale è rimasta attiva (Tamper Protection). Il
   timeout del monitor era a 0 fin dall'inizio (lezione di P7-09).
5. **Tasti permanenti.** Le pressioni di Shift inviate con `virsh send-key`
   per svegliare il display hanno aperto la richiesta di Sticky Keys durante
   un tentativo di `budget-warning`. Chiusa, scorciatoia disattivata per
   `lintra-agent` (solo VM); nessun giro valido ne è stato toccato.

## Linux (CachyOS, Hyprland, WebKitGTK) sullo SHA

Prima campagna: worktree pulito a `0a13385` (prodotto = `51d56d9`); audit,
iniezione e privacy completati, poi lo script si è fermato con un
`IndexError` nella ricerca dell'eseguibile di test (nome del target). Il
benchmark è stato rieseguito con `campaign-perf.sh`, che ha ricostruito gli
stessi binari (hash verificati) e ha registrato `dirty=1`: l'unico file non
committato era la cartella delle evidenze `docs/…/T-MIG-P7-08-evidence/`
(non codice). Build release
`x86_64-unknown-linux-gnu --features tauri/custom-protocol`: `lintra-desktop`
`81f058d5…`, CLI `6b66ec2b…` (`lintra 0.1.1-rc.3`, commit `0a13385`).
Script e log in [T-MIG-P7-08-evidence/linux/](T-MIG-P7-08-evidence/linux/).

| Verifica | Esito |
|---|---|
| `security_audit.py` (policy, ACL, CSP, devtools, bundle) | PASS, 27 controlli, `PRODUCTION_POLICY_AUDIT_PASS` |
| `native_capture.py`, `LINTRA_CAPTURE_ONLY=injection-` | PASS, 3 scenari + base, collector 0 connessioni |
| `privacy_capture.py` | PASS: `closed` e `killed` come in P7-03; `dumped` registrato (dump di 1,5 GB con il sentinel, limite dichiarato in P7-03) |

### Benchmark 300k/1M del round 1 (protocollo di P7-04)

Le tabelle seguenti sono del round 1. Il rework le completa con fasi,
Windows e intervalli di frame: vedi [Prestazioni per fase e per OS](#prestazioni-per-fase-e-per-os).

Stesse condizioni e stessi limiti di P7-04: portatile non isolato (i7-1185G7,
16 GB, MemAvailable ≈9,5 GB), 5 run per scenario quindi **p95 = massimo**,
latenze del banco con il polling. Input generati dal test ignorato, in sola
lettura, manifest di 19 file verificato dopo ogni percorso. Esiti `complete`,
`truncated: false`, conteggio dell'oracolo; i 5 cancel `cancelled`; nessuno
spool dopo il drop.

**Bridge (dispatcher reale, senza WebView).**

| Scenario | Diagnostiche | Run p50 / max | Pagina 128 p50 / p95 / max (n=200) | Dettaglio p50 / p95 | Query codice / riga p50 | Cancel → terminale p50 | RSS prima → dopo (MiB) | Picco (MiB) |
|---|---:|---|---|---|---|---|---|---:|
| stress-300k | 300.000 | 612 / 619 ms | 2,5 / 2,9 / 5,6 ms | 0,06 / 0,06 ms | 339 / 340 ms | 2,1 ms | 18 → 28 | 30 |
| stress-1m | 1.000.000 | 2.120 / 2.132 ms | 2,5 / 2,8 / 3,3 ms | 0,06 / 0,07 ms | 1.170 / 1.174 ms | 2,2 ms | 18 → 44 | 46 |
| cad-shape-0 | 0 | 307 / 397 ms | — | — | — | — | 18 → 214 | 214 |
| cad-shape-1 | 1.882 | 317 / 373 ms | 2,9 / 3,0 / 4,1 ms | 0,08 / 0,09 ms | 4,4 / 5,5 ms | 2,2 ms | 18 → 214 | 216 |
| cad-shape-100 | 187.926 | 1.409 / 1.419 ms | 3,0 / 3,9 / 6,7 ms | 0,08 / 0,09 ms | 353 / 353 ms | 2,2 ms | 18 → 231 | 234 |

**CLI sugli stessi byte** (`0a13385`, 5 run, exit code e conteggi verificati).

| Scenario | Wall p50 / max | Picco RSS |
|---|---|---:|
| stress-300k | 29,41 / 30,55 s | 20 MiB |
| stress-1m | 101,5 / 101,6 s | 21 MiB |
| cad-shape-0 | 346 / 356 ms | 200 MiB |
| cad-shape-1 | 593 / 601 ms | 201 MiB |
| cad-shape-100 | 24,83 / 26,19 s | 218 MiB |

**Binario di prodotto** (`81f058d5…`, una sessione per stress, exit 0,
nessuno spool residuo).

| Misura | stress-300k | stress-1m |
|---|---|---|
| Avvio → setup della finestra | 274 ms | 277 ms |
| «Avvia analisi» → JSONL pubblicato | 256 ms | 763 ms |
| Selezione → primo cambio visibile, p50 / p95 / max (n=20) | 80 / 114 / 119 ms | 86 / 93 / 94 ms |
| Pagina → primo cambio visibile, p50 / p95 / max (n=10) | 78 / 107 / 107 ms | 81 / 111 / 111 ms |
| RSS / PSS totali a riposo → dopo paging | 439 / 306 → 528 / 392 MiB | 441 / 307 → 513 / 377 MiB |
| di cui WebKitWebProcess (RSS a riposo → fine) | 222 → 290 MiB | 225 → 271 MiB |
| di cui processo app (RSS a riposo → fine) | 154 → 175 MiB | 153 → 179 MiB |

Lettura: stesso quadro di P7-04, con tempi più bassi in questa sessione
(macchina meno carica): memoria del renderer indipendente da N, indice O(N)
nel bridge (28 → 44 MiB da 300k a 1M), query filtrate O(N) (RSK-MIG-01),
≈200 MiB del motore Full sulla forma CAD (uguale nella CLI). Nessuna soglia
ratificata con cui giudicarli; nessuna regressione rispetto a P7-04.

## Rework del round 1

| Rilievo | Esito | Correzione e prova |
|---|---|---|
| R1 BLOCKER: protocollo prestazionale incompleto | Fondato | Tempi per fase nel banco del bridge (`state/perf.rs`, solo test) su Linux e su Windows MSVC; benchmark nativo **WebView2** 300k/1M (`windows_capture.ps1 -Perf`) con latenze p50/p95/max e memoria per processo (app = Rust, processi WebView2 separati); intervalli di frame su **Linux** (`WAYLAND_DEBUG`). **Windows: intervalli di frame NOT_MEASURED**, vedi sotto. |
| R2 MAJOR: processo senza owner se il setup fallisce | Fondato, corretto | `Start-Lintra` termina e raccoglie il processo su qualsiasi errore prima di restituirlo. Negativo `-SelfTest` nella VM: finestra «Lintra» che non si stabilizza mai → errore «Rendering did not become stable», 0 processi rimasti. PASS |
| R3 MAJOR: cartelle non elencabili saltate in silenzio | Fondato, corretto | `Find-Sentinel` registra le cartelle che non può elencare (`unlisted`, superficie non completa, quindi non pulita), file e byte letti, radice assente come tale. Negativi `-SelfTest` nella VM: cartella con ListDirectory negato e una copia del sentinel → incompleta, non pulita; sentinel ASCII e UTF-16LE trovati; cartella pulita completa con 2 file; radice assente segnalata. PASS. Ricevuta privacy rifatta con l'inventario (profilo EBWebView 161–182 file, ~4 MB, completo). |
| R4 MINOR: geometria del 200% | Fondato, corretto | Work area 1280×704, client 1254×632, viewport 627×316 CSS, 192 DPI (sopra). |

Codice del rework: `8931eab` (strumenti), `20c42ad` (il `-Perf` attende lo
stato terminale prima di Risultati). Nessun file di prodotto: il binario
Linux ha lo stesso hash del round 1 (`81f058d5…`).

## Prestazioni per fase e per OS

Stessi input su entrambi gli OS (scritti dal test ignorato, hash
`c68705f8…` per 300k e `5610494f…` per 1M, uguali al manifest Linux), build
release, 5 run per scenario quindi **p95 = massimo** per le run.

### Bridge, dispatcher reale senza WebView, con le fasi

La fase è campionata a ogni polling (2 ms) da `validation_progress`: dice
dove va il tempo, non è un profiler. «finalizing» comprende scrittura e
pubblicazione del report e costruzione dell'indice. `plan_prepare` (catalogo,
configurazione, scelta degli input, preflight) è misurato una volta (n=1):
0,5–1,4 ms su Linux. Linux su `8931eab`, Windows MSVC nella VM (2 vCPU) con
il binario di test dello stesso SHA.

| Scenario | OS | Run p50 / max | Locale p50 | Tra record p50 | Finalizing p50 | Pagina 128 p50 / p95 | Query codice p50 | Cancel p50 |
|---|---|---|---|---|---|---|---|---|
| stress-300k | Linux | 609 / 629 ms | 228 ms | — | 379 ms | 2,5 / 2,9 ms | 339 ms | 2,1 ms |
| stress-300k | Windows | 1.402 / 1.487 ms | 475 ms | — | 922 ms | 5,9 / 9,5 ms | 693 ms | 2,7 ms |
| stress-1m | Linux | 2.035 / 2.064 ms | 791 ms | — | 1.257 ms | 2,5 / 2,8 ms | 1.170 ms | 2,2 ms |
| stress-1m | Windows | 4.404 / 4.899 ms | 1.805 ms | — | 2.597 ms | 5,8 / 7,2 ms | 2.260 ms | 2,7 ms |
| cad-shape-100 | Linux | 1.400 / 1.442 ms | 871 ms | 96 ms | 432 ms | 3,0 / 3,9 ms | 353 ms | 2,2 ms |
| cad-shape-100 | Windows | 3.210 / 3.456 ms | 1.940 ms | 159 ms | 1.088 ms | 6,3 / 7,1 ms | 763 ms | 2,7 ms |

CAD 0% e 1% nelle ricevute (`linux-r2/`, `windows-r2/bridge-perf/`). Esiti
completi, nessun troncamento, conteggi dell'oracolo, 5 cancel `cancelled`,
nessuno spool dopo il drop. Su Windows il banco non legge la memoria del
proprio processo (niente `/proc`): la memoria Windows viene dalla sessione
nativa sotto.

### Binario di prodotto

Linux: `81f058d5…`, WebKitGTK, 1366×768. Windows: `ff48c9e8…`, WebView2,
client 1100×713 a 96 DPI. Latenza = dal tasto al primo fotogramma diverso.
La risoluzione è il tempo di cattura (Linux ≤ 62 ms, Windows ≤ 200 ms nella
VM), registrato nelle ricevute. «Avvio» non è confrontabile fra i due OS:
su Windows include il primo rendering stabile.

| Misura | Linux 300k | Linux 1M | Windows 300k | Windows 1M |
|---|---|---|---|---|
| «Avvia analisi» → spool pubblicato | 254 ms | 782 ms | 564 ms | 1.385 ms |
| Pubblicato → rendering stabile (indice, stato terminale) | — | — | 2.122 ms | 3.159 ms |
| Selezione → primo cambio, p50 / p95 / max (n=20) | 78 / 119 / 128 ms | 83 / 110 / 122 ms | 150 / 211 / 226 ms | 166 / 220 / 238 ms |
| Pagina → primo cambio, p50 / p95 / max (n=10) | 79 / 88 / 88 ms | 82 / 110 / 110 ms | 77 / 112 / 112 ms | 84 / 106 / 106 ms |
| Memoria app (Rust): a riposo → dopo paging | RSS 151 → 173 MiB | RSS 154 → 179 MiB | WS 30 → 63 MiB, privata 4 → 16 MiB | WS 30 → 67 MiB, privata 4 → 20 MiB |
| Memoria renderer: a riposo → dopo paging | WebKitWebProcess RSS 223 → 279 MiB | 226 → 272 MiB | WebView2 renderer WS 75 → 113 MiB | 73 → 110 MiB |
| Totale processi: a riposo → dopo paging | RSS 437 → 515, PSS 303 → 377 MiB | RSS 444 → 514, PSS 307 → 375 MiB | WS 321 → 392, privata 102 → 132 MiB | WS 318 → 389, privata 101 → 139 MiB |

Su Windows i processi WebView2 del profilo (browser, GPU, renderer, utility,
crashpad) sono elencati uno per uno nella ricevuta; working set e privata
non sono RSS e PSS, e i valori non si confrontano fra OS. Il primo giro
`-Perf` è in `windows-r2/attempts/`: a 1M i tasti verso Risultati partivano
prima dello stato terminale e la sessione è rimasta su Analisi (tutti i
campioni in timeout). Correzione del banco in `20c42ad`.

### Intervalli di frame

**Linux** (`WAYLAND_DEBUG=1`, sessione separata perché il log rallenta
l'app). Intervalli fra i `wl_surface.commit` della superficie della finestra:

| Finestra | 300k: commit, p50 / p95 / max | 1M: commit, p50 / p95 / max |
|---|---|---|
| Riposo (2 s) | 0 commit: nessun frame | 0 commit |
| Run (barra animata) | 14, 16,6 / 19,0 / 19,0 ms | 44, 16,7 / 19,3 / 21,9 ms |
| Selezione (20 tasti in 12,6 s) | 277, 16,8 / 416,9 / 482,1 ms | 279, 16,7 / 415,9 / 460,6 ms |
| Paging (10 tasti in 10,5 s) | 217, 16,9 / 292,5 / 404,8 ms | 217, 16,9 / 300,4 / 422,2 ms |

Durante l'animazione la finestra presenta a 60 Hz senza salti oltre 22 ms.
Nelle finestre di selezione e paging il p50 resta a 16,7–16,9 ms. Gli
intervalli lunghi coincidono con le pause del banco fra un tasto e l'altro
(mezzo secondo dopo ogni cambio, più la cattura): sono attese senza nulla
da disegnare, non frame persi. Il banco non separa le due cose.

`WEBKIT_SHOW_FPS`, scelto in origine, non ha effetto con WebKitGTK 2.54.3:
nessuna riga su stderr, nessun overlay, né nel prodotto né nel MiniBrowser
con una pagina animata. `WEBKIT_DRAW_FPS` disegna solo un contatore
aggregato sulla pagina. Nella build di release i canali di log di WebKit
non sono compilati. `WAYLAND_DEBUG` è anch'esso esterno e lascia il prodotto
invariato.

**Windows: NOT_MEASURED.** PresentMon 2.6.0 (`b2a706bc…`, firma Intel
valida) è stato eseguito come task SYSTEM attorno al giro `-Perf` e, come
controllo, senza filtro di processo per 25 s, come SYSTEM e come
amministratore, con l'app avviata nel frattempo. In nessun caso ha
registrato un present, nemmeno di `dwm.exe` (log in
`windows-r2/presentmon/`). La VM usa il **Microsoft Basic Display Adapter**
(nessun driver GPU WDDM), quindi questi eventi non esistono. La cattura
dello schermo non sostituisce la misura: impiega fino a 200 ms per
fotogramma.

## Decisione richiesta

Gli intervalli di frame su Windows servono per il gate (riga 19 del
protocollo) e in questa VM non si possono misurare. Possibilità:
1. ripetere solo il giro `-Perf` con PresentMon su un Windows 11 con GPU
   (macchina fisica o VM con GPU virtuale o passthrough);
2. decisione esplicita dell'autore di rinviare questa voce a un checkpoint
   successivo con hardware reale (G-MIG-8 o U-PERF-02), lasciandola
   NOT_MEASURED senza waiver implicito.

## Decisione dell'autore

1° dicembre 2026, in risposta alla domanda sulla voce bloccata: l'autore
non dispone di un Windows 11 con GPU e autorizza a **non considerare gli
intervalli di frame su Windows** fra le verifiche che il gate deve
assicurare; se è l'ultima verifica mancante, G-MIG-7 è considerato passato
e si procede con integrazione, chiusura e la fase MIG-P8. Era l'ultima.
La voce resta NOT_MEASURED (non misurata, non dichiarata buona) e può
essere ripresa su hardware con GPU in G-MIG-8 o U-PERF-02. Il rework non
ha avuto un secondo round di Codex.

## Release candidate

Il codice qualificato da questo gate, `51d56d9`, è il candidato per la fase
MIG-P8 (CI dual, dipendenze, packaging, installer). Questa task non produce
installer né artefatti di rilascio: NSIS offline, install/update/uninstall e
provenienza sono G-MIG-8; il rilascio agli utenti resta subordinato a G-REL.

## Decisioni aperte per l'autore

Nessuna è una regressione né blocca il gate; vanno registrate.

1. **CLI: JSONL non bufferizzato** (P7-04, preesistente): 29,4 s contro
   0,61 s del desktop a 300k, 101,5 s contro 2,1 s a 1M. Correzione fuori
   dallo scope MIG (core/CLI), byte invariati.
2. **≈200 MiB del motore Full sulla forma CAD** (P7-04): da U-PERF-02/G-PERF.
3. **Barra animata durante l'avviso budget.** Mentre la run attende la
   scelta D09 la barra indeterminata scorre dietro il dialogo e suggerisce
   un avanzamento che non c'è. Osservazione UX, nessuna modifica fatta.
4. **Sonda di esecuzione diretta** (P7-02, R1 di Codex, da valutare qui):
   valutata e non aggiunta. Servirebbe un hook di test nel bundle di
   release, escluso in P7-02; il blocco degli handler inline resta
   sostenuto dalla CSP ispezionata (audit sullo SHA), dalla mutazione di
   P7-02 e ora dall'iniezione su WebView2 con 0 connessioni.
5. **Prova con due account Windows** (P7-03): resta al checkpoint P8.

## Cosa NON cambia

Nessun file di prodotto, contratto, golden, workflow o dipendenza. Nessuna
modifica a CSP, capability, IPC, storage o regole.

## Test e comandi

| Comando | Esito |
|---|---|
| CI46632946691 / Desktop46632953655 su `51d56d9` | success / success |
| VM: `windows_full_build.ps1` (root nuovo) | exit 0, `BUILD_DONE` |
| VM: `windows_capture.ps1 -Flows` / `budget-warning` live / `-Privacy` / `-Scale2 -Flows` | 32/33 + 1 rifatto PASS / PASS / PASS / 11/11 PASS |
| VM: parser PowerShell su banco e builder prima dell'uso | `PARSE_OK` |
| `security_audit.py`, `native_capture.py` (injection-), `privacy_capture.py` su Linux | PASS / PASS / PASS |
| Benchmark (`campaign.sh`, `campaign-perf.sh`) | `CAMPAIGN_P708_DONE`, manifest scritto e verificato 3 volte |
| `full_xlsx_oracle.py <cli> windows/flows/rf.xlsx` / `cmp` di `r.jsonl` con la CLI | PASS / identici |
| Hash delle immagini Windows contro le ricevute | 54 scenari + 5 privacy, nessuna differenza |
| **Rework:** `perf_native.py --self-test`, `presentmon_frames.py --self-test`, `privacy_capture.py --self-test`, `full_scorecard.py --self-test` | PASS ciascuno |
| Rework: `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test` desktop (Linux) | PASS / PASS / 98 passed, 4 ignored |
| Rework, Linux (`linux-r2/campaign-r2.sh` su `8931eab` pulito) | `CAMPAIGN_P708_R2_DONE`, input identici al round 1 |
| Rework, VM: `windows_full_build.ps1` (root nuovo, `git archive 8931eab`) | exit 0, `BUILD_DONE`, exe `ff48c9e8…` |
| Rework, VM: `-SelfTest` / `-Privacy` / `-Perf` (banco `20c42ad` nella VM, hash verificato) | 5/5 PASS / PASS / 300k e 1M MEASURED |
| Rework, VM: banco del bridge con il binario di test MSVC | 5 scenari MEASURED, exit 0 |
| Rework, VM: PresentMon (task SYSTEM, sonde senza filtro come SYSTEM e admin) | nessun present: **NOT_MEASURED** |

## Rischi residui

- Una sola VM Windows e una sola macchina Linux; banco Windows sensibile ai
  servizi della VM (qui Defender), misure su un portatile non isolato.
- WebView2 al 200% verificato sulle viste del banco, non su ogni stato.
- Privacy: il dump dei processi e i file recenti del sistema restano limiti
  dichiarati (P7-03); nessun dato reale (DEC-MIG-09/G-REAL).
- La CI remota qualifica `51d56d9`; i commit di questo branch toccano solo
  strumenti di test e documentazione.

Prossima tecnicamente disponibile: T-MIG-P8-01 (dipende da P7-08).

## Correzione dopo l'ultrareview (30 dicembre 2026)

T-UR-230: in `linux-r2/campaign-r2.sh` un corpus diverso dal round 1 non fermava
la campagna. Ora il confronto con il manifest del round 1 usa
`perf_manifest.py check` e, se fallisce, chiude prima delle misure. Le misure
del rework restano valide: il log riporta «inputs identical to the round 1
manifest» e i due manifest archiviati sono uguali byte per byte. La campagna
non è stata ripetuta.
