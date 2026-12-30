# T-MIG-P8-06 — Immutabilità, checksum e provenienza CI

Data 3 dicembre 2026. Stato: **DONE** (3 dicembre): review Codex round 1
CHANGES_REQUESTED (R1 MAJOR, `+crt-static` perso nei flag Windows), round 2
**APPROVED** su `17c86e2` senza nuovi rilievi, con rettifica della lettura
degli import UCRT del round 1 (`lintra-review-handoffs/T-MIG-P8-06-CODEX-REVIEW.md`);
integrazione per fast-forward di `integration` a `17c86e2`, senza push. Rischi
residui del rapporto (§8): riproducibilità limitata a stessa sorgente,
toolchain, runner e flag; nessun claim su installer NSIS/WebView2 o fra host;
artefatti Actions a 7 giorni, non release immutabile; UCRT dinamica come nella
baseline Tauri. Prerequisiti
T-MIG-P8-03, T-MIG-P8-04 e T-MIG-P8-05 DONE (integrati in `cc2d837`). Branch
`work/T-MIG-P8-06` da `integration` `cc2d837`, worktree
`/home/alberto/Desktop/LINTRA/lintra-p8-06`. Commit funzionale `791f6d6`
(gate, test, policy, evidenze locali), evidenze CI `f2b22de` e `1f120a7`,
rework 1 `5021446` (correzione R1) e il commit delle sue evidenze. Push del solo branch e dispatch di Desktop e CI autorizzati
dall'autore il 3 dicembre.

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

T-UR-197: `02-BUILD.json` riporta come sorgente il solo `cc2d837`, senza le modifiche
della task presenti nel worktree. Prova che le due build confrontate sono identiche, non
che derivino da quel commit. Da questa correzione lo script rifiuta un checkout modificato.

Lo stesso eseguibile `84fe58c5…` è uscito da tre cartelle target diverse
(esperimento, target del job, cartella pulita del gate).

Negativa (`03-negative-tampered.log.gz`, output grezzo in gzip): copia dell'eseguibile con il byte
`0x1000` invertito passata come artefatto → il gate ricompila e fallisce con
`lengths 16741936/16741936, first difference at 0x1000`, exit 1, nessuna
cartella di output.

Deviazioni locali: Node 26.13.1 (pin 26.13.0) con `node_modules` copiato da
P8-05 a lock identico; `-j 4`; `source_sha` in `02-BUILD.json` è HEAD
`cc2d837` con le modifiche non ancora committate (in CI è `GITHUB_SHA`).
Nessun parser YAML locale: il workflow è verificato da `test_ci_gates.py` e
dalla lettura del diff, la sintassi dalla CI remota.

## CI remota su `791f6d6`

Evidenze in `T-MIG-P8-06-ci-47078110159/`.

- Desktop [47078110159](https://github.com/UraganoAngelina/lintra/actions/runs/47078110159):
  **success**, Linux e Windows MSVC (installer skipped, input non richiesto).
  - Windows (`win25-vs2026 20261123.321.1`): `frontend_reproducible=true`,
    **`reproducible=true`** con `/Brepro` e la rimappatura, eseguibile
    `1ded47a2dfa235793aa948b86e777d8c58a70be866d0b884d90d43f626377b32`; smoke
    PASS. Build pulita 5 min 49 s; job 19 min 16 s a cache fredda (nuova
    chiave), contro i 6 min 50 s del run di P8-03.
  - Linux (`ubuntu24 20261122.23.1`): `artifact_verified=true`, smoke PASS,
    `frontend_reproducible=true`, `reproducible=true`, eseguibile
    `66276a436f04864c8377414e24a26e8fbe202f0d48d0e68740fd267a0944b6ac`, supply
    chain check e advisories PASS; job 13 min 40 s.
  - Artefatti scaricati: in entrambi esattamente eseguibile, `BUILD.json` e
    `SHA256SUMS`; `sha256sum --check` OK; `BUILD.json` con SHA `791f6d6`, run
    47078110159, immagine del runner, rustc 1.99.1, node 26.13.0. Nessun path
    del runner (`D:\a\`, `/home/runner`, `runneradmin`, registry cargo) nei
    due eseguibili. Copie di `BUILD.json`/`SHA256SUMS` in `linux/` e
    `windows/`, righe del gate in `gate-lines.log`, log completo
    `desktop-run.log.gz`.
- CI [47078116121](https://github.com/UraganoAngelina/lintra/actions/runs/47078116121):
  **success** in tutti i job (Verify Linux e Windows MSVC, riapertura snapshot
  nei due versi, JSONL, pixel; `Qualify UI archives` skipped). Test degli
  script 48/48 su entrambi, compresi i 5 nuovi e `test_ci_gates`; gate CLI
  invariato e verde (`reproducible=true`, `artifact_verified=true` su Linux e
  Windows). Righe in `ci-47078116121-lines.log`.

L'eseguibile Linux della CI (`66276a43…`) differisce da quello locale
(`84fe58c5…`): host, toolchain e librerie diverse, come prevede la policy.

## Rework 1 (review Codex round 1: CHANGES_REQUESTED, R1 MAJOR)

Evidenze in `T-MIG-P8-06-rework1/`.

**R1 accettato.** In Cargo `RUSTFLAGS` sostituisce `target.x86_64-pc-windows-msvc.rustflags`
di `.cargo/config.toml`: il passo Windows di `791f6d6` toglieva
`-C target-feature=+crt-static` a test, Clippy e alle due build confrontate,
che risultavano comunque identiche fra loro. Prova dei flag
(`crt-static-flags-probe.txt`, `cargo rustc … --print cfg` per il target
MSVC): `crt-static` presente con la sola configurazione del repository,
assente con i flag di `791f6d6`, presente con quelli del rework.

Correzione (`5021446`):
- il passo Windows ribadisce `-C target-feature=+crt-static`, con il motivo
  in commento;
- `desktop_reproducible.py` rifiuta flag MSVC senza `+crt-static` prima di
  qualunque build (`require_static_crt`, nuovo test);
- `test_ci_gates.py` rileva la rimozione del flag (nuova mutazione);
- nuova chiave di cache Windows: quella di `791f6d6` contiene dipendenze
  compilate senza `crt-static`.

CI su `5021446`:
- Desktop [47086727225](https://github.com/UraganoAngelina/lintra/actions/runs/47086727225):
  **success**. Windows `frontend_reproducible=true`, **`reproducible=true`**,
  eseguibile `061cf705a64425c2a63efebd8167941d078505ca75c604af418655fa7a7be88e`
  (diverso da `1ded47a2…`: 752.290 byte cambiano), smoke PASS, job 18 min 56 s.
  Linux invariato (`66276a43…`, come in `791f6d6`), verifier, smoke, gate,
  supply chain check e advisories PASS. Artefatti scaricati: tre file
  ciascuno, `SHA256SUMS` OK, `BUILD.json` con SHA `5021446` e run 47086727225;
  nessun path del runner nell'eseguibile Windows.
- CI [47086733939](https://github.com/UraganoAngelina/lintra/actions/runs/47086733939):
  **success** in tutti i job; test degli script 49/49 su Linux e Windows,
  compreso il nuovo; gate CLI `reproducible=true` e `artifact_verified=true`
  sui due sistemi.

**Import della UCRT** (`windows-imports.txt`). L'eseguibile corretto importa
ancora 54 funzioni `api-ms-win-crt-*`, le stesse, funzione per funzione,
dell'eseguibile Windows di prima di P8-06 (Desktop 46906692787 di P8-03, con
`crt-static` dalla configurazione) e di quello di `791f6d6`; nessuno importa
`VCRUNTIME140.dll`. La causa è `tauri-build` 2.7.4: per MSVC chiama per
default `static_vcruntime::metabuild()` (`src/lib.rs:913-914`), che collega
in statico avvio C e VC runtime e in dinamico la UCRT
(`/NODEFAULTLIB:libucrt.lib`, `/DEFAULTLIB:ucrt.lib`). Per questo eseguibile
gli import della UCRT non distinguono la presenza di `+crt-static`; lo fanno i
flag effettivi. Il rework ripristina i flag della baseline e il profilo di
import della baseline; non cambia il comportamento di `tauri-build`, che resta
quello di prima di P8-06. La differenza di dimensione con la baseline
(18.243.584 contro 18.588.672 byte) viene dal sorgente diverso: `d47a74a`
precede le icone di P8-04.

## Rischi residui

- Prova negativa del gate solo locale su Linux; su Windows il gate è provato
  nel verso positivo (stesso codice di confronto, coperto dai test unitari).
- La riproducibilità vale per lo stesso runner/toolchain; un aggiornamento
  dell'immagine del runner può cambiare i byte senza cambiare il sorgente.
- Installer e WebView2 restano identificati dai digest, non riproducibili.
- Costo CI: una build release pulita in più per job a ogni run (circa 6 min
  su Windows, 4 su Linux).
- L'installer di `desktop-installer.yml` ricompila l'eseguibile senza questi
  flag: il suo eseguibile non coincide con quello dell'artefatto verificato.

Prossima tecnicamente disponibile dopo l'integrazione: T-MIG-P8-07 (dipende da
P8-04, P8-05, P8-06).

## Correzione dopo l'ultrareview (30 dicembre 2026)

T-UR-229: `00-experiment.sh` e `01-linux-job-replica.sh` si fermano prima di ogni
comando se il checkout manca o non è a `cc2d837`. Le versioni eseguite sono
`b00a6393…` e `74f8b054…`; log ed esiti sono i loro e non sono stati rifatti.
