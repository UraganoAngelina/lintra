# T-MIG-P8-06 — Immutabilità, checksum e provenienza CI

Data 3 dicembre 2026. Stato: **IN_PROGRESS** (non DONE): prove locali Linux
complete, CI remota (unica prova Windows) non ancora eseguita. Prerequisiti
T-MIG-P8-03, T-MIG-P8-04 e T-MIG-P8-05 DONE (integrati in `cc2d837`). Branch
`work/T-MIG-P8-06` da `integration` `cc2d837`, worktree
`/home/alberto/Desktop/LINTRA/lintra-p8-06`.

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P8-06.md` («SHA reproducibility
policy effettivamente testata, no claim byte-identical unproven WebView
packaging»); `FONTI/MIGRATION_PLAN_V1_1_2026-10-30.md` (riga P8-06; N-23
«nuova catena JS+Rust/installer/WebView ed evidence sulla stessa SHA»);
`MASTER_PLAN_UNIFICATO.md` (riga P8-06, G-MIG-8); `docs/adr/ADR-MIG-002.md`
(N-19/N-20/N-23 invariati, hash e provenienza da verificare nelle task
tecniche); `MASTER_IMPLEMENTATION_PLAN.md` N-23; `docs/RUNBOOK_RELEASE.md`;
gate CLI esistente (`xtask build-release --verify-reproducible`,
`scripts/release.py`); dossier P8-03 (riproducibilità rinviata qui), P8-04
(riproducibilità dell'installer non provata), P8-05. Il
`TASK_PROMPTS/T-MIG-P8-06.md` originale non è nel kit.

## Decisione dell'autore (3 dicembre 2026)

Gate di riproducibilità dell'eseguibile desktop **su Linux e su Windows in
CI**, a ogni run di `desktop.yml`. Su Windows si aggiungono `/Brepro` e la
rimappatura dei path alla build desktop, con una build release pulita in più
sul runner Windows.

## Esperimento preliminare

Prima di scegliere la policy: due build pulite dell'eseguibile Linux in due
cartelle target diverse, ciascuna dopo un nuovo `npm run build`
(`00-experiment.sh`, `00-experiment.txt`). Risultato: `dist/` identici ed
eseguibili identici, `84fe58c5…`. L'hash differisce da quello di P8-05
(`5ee96d3a…`, stessa dimensione) perché P8-05 non rimappava la cartella
target, che finisce nel binario. Ne segue la regola: anche la cartella target
va mappata su un alias fisso.

## Cosa è cambiato

- `scripts/desktop_reproducible.py` (nuovo, solo stdlib): dopo la build del
  job ricompila il frontend e richiede un `dist/` identico, ricompila
  l'eseguibile da una cartella target vuota con i RUSTFLAGS del job più l'alias
  di quella cartella, richiede byte identici (altrimenti fallisce con
  lunghezze e primo offset) e scrive in una cartella nuova l'eseguibile
  confrontato, `BUILD.json` e `SHA256SUMS`. Non sovrascrive cartelle
  esistenti.
- `.github/workflows/desktop.yml`:
  - Linux: alias della cartella target (`/lintra-build`) in coda ai RUSTFLAGS
    di P8-03; nuovo passo di riproducibilità dopo lo smoke; l'artefatto
    caricato è la cartella verificata; timeout da 45 a 75 minuti; nuova chiave
    di cache.
  - Windows: nuovo passo che mappa checkout, cargo, rustup e cartella target
    e linka con `/Brepro`, valido per test, Clippy e build; stesso passo di
    riproducibilità; artefatto = cartella verificata; timeout da 45 a 90;
    nuova chiave di cache.
- `scripts/tests/test_desktop_reproducible.py` (nuovo, 5 test): ordine dei
  flag, confronto con offset, digest di `dist/`, file di provenienza e rifiuto
  di sovrascrivere, rifiuti prima di qualunque build.
- `scripts/tests/test_ci_gates.py`: i due job devono mantenere alias, gate,
  `/Brepro` e rimappatura Windows e caricare solo l'output verificato; 7 nuove
  mutazioni rilevate.
- `docs/RUNBOOK_RELEASE.md`: sezione con la policy (cosa si afferma e cosa no).

**Non cambiati:** codice dell'app, configurazione Tauri, core, CLI e la sua
ricetta di release (`xtask`, `release.py`, `release.yml`, `ci.yml`),
`desktop-installer.yml`, lock, IPC.

## Policy

Per lo stesso SHA, toolchain, immagine del runner e flag, una build pulita
dell'eseguibile desktop è identica byte per byte a quella del job; lo prova
ogni run. L'artefatto contiene solo quei byte, con `BUILD.json` (SHA sorgente,
target, digest di eseguibile e `dist/`, rustc/cargo/node, run e immagine del
runner) e `SHA256SUMS`. **Non** si afferma: riproducibilità fra runner,
toolchain o host diversi; installer NSIS e WebView2 identici byte per byte
(identificati dai digest della ricevuta P8-04; l'installer ricompila
l'eseguibile senza questi flag); build personali uguali a quelle della CI.
Gli artefatti di Actions scadono in 7 giorni: non sono una release immutabile,
che resta a G-REL.

## Prove locali (Linux, CachyOS)

Replica del job Linux con il nuovo gate (`01-linux-job-replica.sh`, log
`01-linux-job-replica.log.gz`), sorgente `cc2d837` più le modifiche della task:

| Passo | Esito |
| --- | --- |
| `npm run lint` / `npm test` / `npm run build` | PASS / 207/207 / PASS |
| `cargo fmt … --check` | PASS |
| `cargo test` release con i nuovi RUSTFLAGS | PASS, 99 pass, 4 ignored |
| `cargo clippy … -D warnings` / `cargo build` | PASS / PASS |
| `cargo xtask verify-artifact --product desktop` | PASS, 15 librerie, `openssl_sys=absent` |
| `tests/native_smoke.py` | PASS |
| `scripts/desktop_reproducible.py` | PASS: `frontend_reproducible=true`, `reproducible=true`, eseguibile `84fe58c5…` (`02-BUILD.json`, `02-SHA256SUMS`) |
| `scripts/supply_chain.py check` | PASS |
| `python3 -m unittest discover -s scripts/tests` | PASS 48/48 |

Lo stesso eseguibile `84fe58c5…` è uscito da tre cartelle target diverse
(esperimento, target del job, cartella pulita del gate).

Negativa (`03-negative-tampered.txt`): copia dell'eseguibile con il byte
`0x1000` invertito passata come artefatto → il gate ricompila e fallisce con
`lengths 16741936/16741936, first difference at 0x1000`, exit 1, nessuna
cartella di output.

Deviazioni locali: Node 26.13.1 (pin 26.13.0) con `node_modules` copiato da
P8-05 a lock identico; `-j 4`; `source_sha` in `02-BUILD.json` è HEAD
`cc2d837` con le modifiche non ancora committate (in CI è `GITHUB_SHA`).
Nessun parser YAML locale: il workflow è verificato da `test_ci_gates.py` e
dalla lettura del diff, la sintassi dalla CI remota.

## CI remota

NOT_RUN: richiede push autorizzato. È l'unica prova del gate Windows (`/Brepro`
e rimappatura su MSVC non sono stati provati); senza di essa la task non può
essere dichiarata pronta.

## Rischi residui

- Windows non ancora provato: se la build MSVC non risulta identica, il gate
  fallisce e la differenza (offset) va analizzata, non normalizzata.
- La riproducibilità vale per lo stesso runner/toolchain; un aggiornamento
  dell'immagine del runner può cambiare i byte senza cambiare il sorgente.
- Installer e WebView2 restano identificati dai digest, non riproducibili.
- Costo CI: una build release pulita in più per job a ogni run.
