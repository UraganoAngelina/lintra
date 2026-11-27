# T-MIG-P7-03 — Privacy DOM/log/temp/cache e crash recovery

Data 27 novembre 2026. Stato: **DONE**. Review Codex round 1 CHANGES su
`bbdd354` (R1, cleanup del banco), round 2 APPROVED su `3ed2a93` con R4
documentale recepito in `75f1d7f`
(`lintra-review-handoffs/T-MIG-P7-03.review-{1,2}.md`). Integrazione
autorizzata dall'autore per fast-forward di `integration`, senza push.
Windows/WebView2 e CI remota NOT_RUN, al checkpoint del blocco P7;
G-MIG-7 NOT_VERIFIED. Prerequisiti
T-MIG-P7-01 e T-MIG-P7-02 DONE (`integration` `56d93bb`). Branch
`work/T-MIG-P7-03` da `56d93bb`, worktree
`/home/alberto/Desktop/LINTRA/lintra-p7-03`.

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P7-03.md`; MIGRATION_PLAN v1.1
riga P7-03 («Policy/limitazioni dichiarate; dati veri restano gated
DEC-MIG-09»); ADR-MIG-003 (minaccia «PHI in log/cache/DOM persistente»:
sentinelle sintetiche in log/temp/cache/dump e DOM; temporanei privati;
limiti di runtime e crash dump documentati senza promettere la
cancellazione fisica); ADR-MIG-004 (dati sintetici, root per account);
`docs/migration/ipc-v1/SECURITY.md`; `docs/LOCAL_DATA_INVENTORY.md`;
`docs/MANUAL_DATA_MANAGEMENT.md` (D05/U-OPS-07: dopo un crash non si
presume la rimozione dei temporanei; si identificano e si gestiscono a
mano); dossier U-OPS-03 (root per account non ancora collegata al
desktop). Il `TASK_PROMPTS/T-MIG-P7-03.md` originale non è nel kit.

## Preflight

- Superfici del prodotto: spool della run (`lintra-desktop-run-*` con il
  JSONL canonico, nel TMPDIR di sistema, `jobs.rs`); profilo WebKitGTK
  (`$XDG_DATA_HOME/it.lintra.desktop`) e cache; stdout/stderr; scratch
  XLSX di rust_xlsxwriter; la memoria del processo (crash dump).
- Già presenti: nessuna API di storage nei sorgenti verificati da
  `analysis.test.mjs` e `full.test.mjs` (solo alcuni file); cache delle
  pagine del renderer limitata a `CACHE_PAGES` di una sola query
  (`pages.ts`, `grid.test.mjs`); stderr con i soli contatori del budget;
  spool rimosso alla chiusura durante una run (P5-08).
- Policy D05: nessuna pulizia automatica degli spool lasciati da un
  crash. Il recovery atteso è un riavvio pulito, senza riuso né
  riparazione di quei file.

## Difetto trovato e corretto

La prima campagna nativa (binario `5652b1ef…`, base `56d93bb`) ha
mostrato lo spool di una run con modo **0755** e `errors.jsonl` **0644**:
tempfile 3.27 crea le directory con l'umask del processo, e il TMPDIR di
default è `/tmp`, condiviso fra gli account. Un altro account locale
poteva leggere i valori diagnostici del report, contro l'obbligo di
temporanei privati di ADR-MIG-003.

Correzione (`src-tauri/src/jobs.rs`): `run_spool` crea la directory con
modo 0700 su Unix (`Builder::permissions`). I file interni mantengono il
modo dello scrittore atomico del core: la directory nega già
l'attraversamento agli altri account, e il core resta invariato. Su
Windows lo spool sta in `%TEMP%`, sotto il profilo dell'utente, ed eredita
l'ACL per utente. La prova con due account Windows resta al checkpoint
P8, come da ADR-MIG-003.

Test: `run_spool_is_owner_only_in_the_system_and_in_a_given_temporary_root`
verifica lo spool di una run reale (percorso di produzione, TMPDIR di
sistema) e uno creato in una directory 0777. Senza la correzione fallisce
(`left: 493` = 0755, `right: 448` = 0700); con la correzione passa.

## Cosa cambia

- `src-tauri/src/jobs.rs`: `run_spool` (spool 0700 su Unix) e il relativo
  test.
- `tests/privacy.test.mjs` (2 test): nessun sink persistente, condiviso
  o di log nei sorgenti del renderer (web storage, IndexedDB, cookie,
  Cache API, service/shared worker, BroadcastChannel, history state,
  `window.name`, `console.*`, clipboard); un secondo test verifica che
  ogni pattern intercetti il proprio uso minimo.
- `tests/security_audit.py` (25 → 27 controlli, ricevuta
  [`policy-audit.json`](T-MIG-P7-03-native/policy-audit.json)): nel
  bundle nessuno storage, cookie, Cache API, service worker, broadcast o
  history state; chiamate `console` solo nelle segnalazioni di errore
  delle librerie (6 `error` tra scheduler e react-dom, 1 `warn` di
  @tanstack/virtual), fissate per contesto. Le tre mutazioni in memoria
  sono state rifiutate (exit 1): `localStorage` e `serviceWorker` dal
  controllo storage, `console.log` dal controllo console.
- `tests/privacy_capture.py`: campagna nativa con sentinella.

## Campagna nativa con sentinella

Binario `747f060f1847b514281fa8608e6b8585ce7a771e2505942f0682a912c9aefc09`
(Linux, WebKitGTK, Hyprland; [receipt](T-MIG-P7-03-native/receipt.json)).
La sentinella sintetica `ZQPRIVACYSENTINEL7Q3` è il valore di F2 nell'unico
record di uno schema SYNTHETIC con F2 di 20 byte. Rust la riporta come
valore letto di una diagnostica di dominio, e il dettaglio la mostra
(«Valore letto», [cattura](T-MIG-P7-03-native/closed-detail-1366x768.png)).
Ogni sessione usa XDG_DATA/CONFIG/CACHE e TMPDIR privati. Dopo ogni
sessione si cerca la sentinella, in ASCII e UTF-16LE, in ogni file.

| Sessione | Esito osservato |
| --- | --- |
| Chiusura normale | exit 0. Durante la sessione lo spool è 0700 e contiene la sentinella (2 occorrenze nel JSONL); dopo l'uscita nessuno spool e TMPDIR vuoto. Sentinella assente da stdout/stderr, profilo, cache e configurazione |
| SIGKILL e riavvio | Resta lo spool della run uccisa (0700, uid dell'utente, sentinella nel JSONL), come prevede D05. Il riavvio sulle stesse directory parte senza report («Nessun report disponibile», [cattura](T-MIG-P7-03-native/restart-risultati-1366x768.png)), esce con 0 e lascia lo spool identico (stesso SHA-256): nessun riuso né riparazione. Sentinella assente da tutte le altre superfici |
| SIGABRT e core dump | systemd-coredump conserva la memoria del processo. Il dump (1,6 GB) contiene la sentinella (14 occorrenze): limite registrato, non un controllo superato |

Profilo WebKit dopo le sessioni: solo i file `salt` di CacheStorage,
WebKitCache, mediakeys e storage, più `hsts-storage.sqlite`. Nessun
localStorage, IndexedDB o voce di cache HTTP. La cache contiene solo
`mesa_shader_cache` (shader GPU). stderr contiene un `Gtk-CRITICAL` del
dialogo GTK, senza dati.

## Policy e limiti dichiarati

- **DOM**: mostra la pagina corrente (128 righe), la cache limitata delle
  pagine della stessa query e il dettaglio selezionato. Niente web
  storage, history o log dal renderer. La memoria della pagina vive finché
  vive il processo.
- **Log**: stdout trasporta solo i marcatori di smoke; stderr il budget D09
  a soli contatori e i messaggi di GTK/WebKit. La produzione non ha
  devtools (P7-02). Le `console.error` delle librerie ricevono solo oggetti
  Error di React o del virtualizzatore, mai valori del report. La campagna
  non ha sollevato errori, quindi non prova dove WebKitGTK scriverebbe
  quei messaggi.
- **Temporanei**: spool per run 0700 (Unix) nel TMPDIR, rimosso a ogni
  chiusura normale e quando una nuova run lo sostituisce. Lo scratch XLSX
  dell'export sta nella directory privata dello stesso spool: il desktop
  passa `report.private_root()` e il core applica `with_temp_dir`
  (`src/report/export.rs`). Sono file anonimi `tempfile_in` (0600,
  eliminati alla chiusura e, per costruzione, anche in caso di crash;
  non esercitato dalla campagna). La directory 0700 copre quindi anche
  lo scratch. Lo staging `.part` degli export eredita il confine della
  destinazione (core invariato).
- **Crash recovery**: dopo un crash lo spool resta nel TMPDIR, privato. Il
  prodotto non lo rimuove e non lo riusa (D05): l'operatore chiude le
  istanze e lo gestisce a mano, identificandolo dal prefisso
  `lintra-desktop-run-`. Il riavvio parte pulito.
- **Crash dump**: un dump contiene i dati presenti in memoria. Lintra non
  disattiva i dump: su Linux decide systemd-coredump, su Windows WER.
  Nessuna promessa di cancellazione fisica (ADR-MIG-003).
- **File recenti del sistema**: il dialogo GTK aggiunge il percorso del
  file scelto a `recently-used.xbel` (verificato nella campagna). Il
  contenuto non ci finisce, il nome sì. Un nome file con dati personali
  va quindi evitato (LOCAL_DATA_INVENTORY). Disattivarlo cambierebbe il
  comportamento del dialogo nativo, decisione non ratificata: resta un
  limite dichiarato.
- **Dati reali**: restano soggetti a DEC-MIG-09/G-REAL. Questa campagna
  usa solo dati sintetici.

## Cosa NON cambia

Core, CLI, golden, contratto IPC, CSP, capability, configurazione Tauri,
frontend di produzione, dipendenze, workflow. Lo spool resta nel TMPDIR:
lo spostamento nella root per account `%LOCALAPPDATA%/Lintra/spool`
appartiene a U-OPS-03 (WAITING_INTEGRATION) e non viene anticipato.

## Test

| Verifica | Esito |
| --- | --- |
| `cargo test … run_spool_is_owner_only…` senza la correzione | FAIL atteso (0755 ≠ 0700) |
| `cargo fmt -- --check` / `cargo test --locked --release --target x86_64-unknown-linux-gnu --features tauri/custom-protocol` / `cargo clippy … --all-targets … -D warnings` / `cargo build …` | PASS / 93 passed, 1 ignored / PASS / PASS |
| `npm run lint` / `npm test` / `npm run build` | PASS / 198 PASS (2 nuovi) / PASS |
| `python3 tests/security_audit.py` | PASS (0): 27 controlli |
| Mutazioni in memoria dell'audit (localStorage, console.log, serviceWorker) | 3 rifiutate (exit 1) |
| `python3 tests/native_smoke.py <bin>` | PASS (0), `LINTRA_DESKTOP_READY`, stderr vuoto |
| `python3 tests/privacy_capture.py <bin> <out>` | PASS (0): 3 sessioni, receipt |
| `python3 tests/privacy_capture.py --self-test` (round 2) | PASS (0); con il `launch()` di `bbdd354`: FAIL atteso (processo non raccolto) |
| Windows/WebView2 (profilo EBWebView, %TEMP%, WER), CI remota | NOT_RUN: al checkpoint del blocco P7; prova con due account al checkpoint P8 |

Deviazione locale: `npm ci` è rifiutato da `engine-strict` perché il Node
di sistema è 26.13.1 (aggiornato il 20/11) e il pin è 26.13.0. Ho
riutilizzato i `node_modules` installati dallo stesso `package-lock.json`
(identico byte per byte) nel worktree P7-02. La CI usa il pin.

## Rischi residui

- Prova nativa solo su Linux/WebKitGTK. Su Windows la WebView2 ha il suo
  profilo (EBWebView), `%TEMP%` e WER: campagna al checkpoint P7.
- Lo spool lasciato da un crash resta leggibile dal proprio account finché
  l'operatore non lo rimuove. È la policy D05, non un difetto.
- Le occorrenze di `console` nel bundle sono fissate alle versioni
  bloccate di React, scheduler e @tanstack/virtual: un aggiornamento le
  farà fallire in modo esplicito.
- La ricerca della sentinella trova copie in chiaro (ASCII/UTF-16LE), non
  copie compresse o codificate. Il profilo WebKit osservato non contiene
  file oltre a salt e HSTS.
- Il dump systemd-coredump della campagna (sintetico) resta nello storage
  di sistema finché systemd non lo ruota.

## Round 2 (review Codex round 1: CHANGES)

Rapporto `lintra-review-handoffs/T-MIG-P7-03.review-1.md` su `bbdd354`.
La correzione dello spool è confermata dalla verifica indipendente.

- **R1 (P2, bloccante), corretto.** `launch()` avviava l'app ma, se la
  finestra non compariva o un comando Hyprland falliva, l'eccezione usciva
  prima che il chiamante entrasse nel proprio `try/finally`, e Lintra
  restava in esecuzione. Ora il setup successivo a `Popen` è protetto e
  `reap()` termina il processo, ne svuota le pipe e lo raccoglie (kill dopo
  10 s), poi rilancia l'errore. Prova: `python3 tests/privacy_capture.py
  --self-test` avvia un figlio reale (`sleep 60`) e verifica che sia
  raccolto con SIGTERM in entrambi i guasti (finestra mai mappata, comando
  del compositor fallito), più il fallback kill con un processo che ignora
  SIGTERM. Con il `launch()` di `bbdd354` lo stesso self-test fallisce
  (`returncode` None: processo non raccolto).
- **R2 (P3), recepito.** Il dump si scansiona a blocchi da 16 MiB
  (`file_hits`), con una coda sovrapposta per le occorrenze a cavallo dei
  blocchi. Il self-test confronta il conteggio con quello del buffer intero
  per 12 dimensioni di blocco, da 1 byte in su. La ricevuta archiviata
  resta quella della campagna su `bbdd354`: il conteggio non cambia
  metodo di misura, e la campagna di crash non è stata ripetuta.
- **R3 (MINOR), recepito.** `LOCAL_DATA_INVENTORY.md`: nuova riga per lo
  spool desktop, riga XLSX, riga WebView con quanto osservato su Linux, tenuto
  distinto da Windows, ancora da qualificare.
- Nota: `dumped-results-1366x768.png` è identica a
  `closed-results-1366x768.png` (stesso SHA-256 `9d4afb03…`). La funzione
  `dumped` non ne registra il digest: è una cattura di contesto, non una
  prova.

## Round 2 approvato e R4

Rapporto `lintra-review-handoffs/T-MIG-P7-03.review-2.md`: APPROVE su
`3ed2a93`, con R1 risolto e R2/R3 recepiti. R4 (MINOR documentale):
inventario e dossier dicevano che lo scratch XLSX del desktop usa il temp
OS generico, ma il chiamante reale (`exports.rs`) passa
`report.private_root()` e il core lo applica con `with_temp_dir`. Ho
corretto la riga dell'inventario e la policy «Temporanei» qui sopra,
tenendo distinto il percorso della CLI. Nessuna modifica di produzione.

Prossime tecnicamente disponibili: T-MIG-P7-04, T-MIG-P7-05, T-MIG-P7-06.
