# T-MIG-P8-03 — Verifier artefatti UI Linux distinto da CLI

Data 2 dicembre 2026. Stato: **DONE** (2 dicembre): review Codex round 1
**APPROVED** su `1dd5bbc` senza rilievi, correzione del test di durabilità
verificata (`lintra-review-handoffs/T-MIG-P8-03-CODEX-REVIEW.md`);
integrazione per fast-forward di `integration` a `1dd5bbc`, senza push.
Rischi residui del rapporto (§8): solo Linux GNU e importazioni dirette
(runtime WebKitGTK a P8-05); verifier Windows e riproducibilità desktop a
P8-04/P8-06/P8-08; allowlist chiusa da aggiornare con motivazione. Prerequisiti
T-MIG-P8-01 e T-MIG-P8-02 DONE (integrate in `6921e64`). Branch
`work/T-MIG-P8-03` da `integration` `6921e64`, worktree
`/home/alberto/Desktop/LINTRA/lintra-p8-03`. Commit funzionale `0f3e734`;
`324b67d` corregge una race del banco di un test del core, fuori scope per
decisione dell'autore (sezione «CI remota»).

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P8-03.md` («UI artifact verifier
eseguito nativo; verifier CLI immutato e verde»); MIGRATION_PLAN v1.1 §6.2
(«xtask/ verifier policy CLI vs UI separata»), MIG-P8 e G-MIG-8 («CI CLI/core
invariata»); ADR-MIG-002 (GUI Linux solo build personale CachyOS; eccezioni
dinamiche GUI-only; nessun path compile-time dell'host nel prodotto);
ratifica CNF-ARTIFACT-LINUX-01 A (policy CLI Linux: solo libc, libm, loader,
libgcc_s; path host e openssl-sys vietati); preflight Slint→Tauri 2 del 30/10
(«non ampliare automaticamente la policy CLI per far passare Tauri»). Il
`TASK_PROMPTS/T-MIG-P8-03.md` originale non è nel kit.

## Preflight: cosa c'era già

- `cargo xtask verify-artifact` (`xtask/src/artifact.rs`) con due policy:
  `cli` (default) e `ui`, cioè l'eseguibile **Slint** `lintra-ui`. Controlla
  formato ELF/PE, librerie importate (DT_NEEDED/import table), path della
  macchina di build (ASCII e UTF-16) e assenza di `openssl-sys` nel grafo.
  `build-release --verify-artifact` lo esegue sulla CLI in `ci.yml` (Linux e
  Windows MSVC), con prova negativa.
- L'eseguibile **Tauri** (`apps/lintra-desktop`, workspace Cargo separato con
  lock proprio) non aveva verifier: `desktop.yml` lo compila, ne fa lo smoke
  e lo carica come artifact.
- Misurato sull'eseguibile Linux di P8-02 (`42bd0e9`): 15 DT_NEEDED (le 4
  della CLI più 11 di WebKitGTK/GTK), interprete `/lib64/ld-linux-x86-64.so.2`,
  **403 path della macchina di build** (`/home/alberto/.cargo/registry/...`,
  `~/.rustup/toolchains/...`, sorgenti del checkout), contrari ad ADR-MIG-002.
  Nessun `/tmp/`, quindi nessun bisogno dell'eccezione X11 di Slint.

## Cosa cambia

- **`xtask/src/main.rs`**: `Product::Desktop` (`--product desktop`, pacchetto
  e binario `lintra-desktop`) e `Product::name()` per la sonda negativa.
  `build-release --product desktop` è rifiutato: l'eseguibile Tauri si
  compila dal suo manifest dopo la build del frontend.
- **`xtask/src/artifact.rs`**, policy desktop:
  - solo `x86_64-unknown-linux-gnu`: musl e Windows MSVC sono rifiutati
    («unsupported verification target for selected product»); la policy
    Windows del desktop non è qualificata da questa task;
  - `DESKTOP_GNU_LIBRARIES`: le 11 SONAME esatte importate da wry su
    WebKitGTK 4.1 (`libwebkit2gtk-4.1.so.0`, `libjavascriptcoregtk-4.1.so.0`,
    `libsoup-3.0.so.0`, `libgtk-3.so.0`, `libgdk-3.so.0`,
    `libgdk_pixbuf-2.0.so.0`, `libcairo.so.2`, `libgio-2.0.so.0`,
    `libgobject-2.0.so.0`, `libglib-2.0.so.0`, `libdbus-1.so.3`), in aggiunta
    alle 4 della CLI. Niente wildcard, niente lettura dall'host;
  - stesso scanner dei path host, senza l'eccezione X11 di Slint;
  - `cargo tree` sul manifest `apps/lintra-desktop/src-tauri/Cargo.toml`, con
    la feature della build distribuita (`tauri/custom-protocol`) più
    `--all-features`: `openssl-sys` deve essere assente.
- **`.github/workflows/desktop.yml`**, job Linux:
  - nuovo passo che scrive in `GITHUB_ENV` `RUSTFLAGS` con
    `--remap-path-prefix` per checkout (`/lintra`), `CARGO_HOME` (`/cargo`) e
    `RUSTUP_HOME` (`/rustup`), prima di test, Clippy e build (stessi flag,
    un solo insieme di dipendenze compilate);
  - nuovo passo `cargo xtask verify-artifact --product desktop` sull'eseguibile
    costruito, prima dello smoke e dell'upload;
  - chiave della cache `Linux-desktop-rust1991-hostpaths-`: le cache compilate
    senza rimappatura non vengono riusate.
- **`scripts/tests/test_ci_gates.py`**: la rimappatura e il verifier desktop
  fanno parte dei gate del job Linux; tre mutazioni nuove (verifier tolto,
  verifier con policy `cli`, rimappatura del checkout tolta) sono rilevate.

## Cosa NON cambia

- Policy CLI e Slint: liste, scanner, eccezione X11 di Slint, prova negativa
  di `build-release`, output `artifact_verified=...` identici. I test
  esistenti passano senza modifiche.
- `ci.yml`, `ui-package.yml`, `release.yml`, core, CLI, golden, adapter Tauri
  e frontend: nessun file toccato.
- Job Windows di `desktop.yml`: invariato (né rimappatura né verifier).
- Il prodotto: la rimappatura cambia solo i path nelle stringhe di panic e
  di debug dell'eseguibile Linux; lo smoke nativo resta PASS.

## Test (locali, CachyOS, albero di `0f3e734`)

Replica in `~/.cache/lintra-T-MIG-P8-03/run.sh`, exit code per passo in
`logs/summary.txt`. Collaudata sul diff non ancora committato su `6921e64`;
`git diff HEAD~1 HEAD` del commit ha lo stesso SHA-256 del diff collaudato
(`8cae9a0e…`), quindi l'albero è lo stesso. Tutti exit 0:

- adapter con `RUSTFLAGS` di rimappatura, come in CI: fmt, test (98 passed,
  4 ignored), Clippy `-D warnings`, build release;
- eseguibile `49287c13aa1bd0417d41b22d5bedec909a1d476251c36419540808d46a7d8712`:
  0 occorrenze di `/home/`, `/root/`, `/tmp/`, `/users/`, `/__w/`;
- `cargo xtask verify-artifact --product desktop` sull'eseguibile:
  `artifact_verified=true`, 15 librerie, `openssl_sys=absent`;
- smoke nativo (`tests/native_smoke.py`) sullo stesso eseguibile:
  `NATIVE_DESKTOP_SMOKE_PASS`;
- test degli script: 43 OK (con `test_ci_gates.py`, 12 mutazioni);
- xtask: fmt, Clippy `-D warnings`, test 21 passed e 1 ignored (il test di
  `bundle_data` che richiede `LINTRA_TEST_BIN`, non toccato);
- **verifier CLI**: `cargo xtask build-release --target
  x86_64-unknown-linux-gnu --verify-reproducible --verify-artifact`:
  `reproducible=true`, `artifact_verified=true` con le 4 librerie,
  `negative_artifact_probe=rejected exit=1`.

Prove negative native (`logs/verify-*.log`), tutte exit 1 con il motivo atteso:

| Caso | Errore |
|---|---|
| Eseguibile di P8-02, non rimappato | `host path detected`, `/home/` |
| Policy `cli`, `ui` e default sull'eseguibile desktop | `forbidden imported library: libcairo.so.2` |
| `/home/...` aggiunto in coda | `host path detected`, `/home/` |
| Letterale X11 `/tmp/.X11-unix/X` aggiunto | `host path detected`, `/tmp/` |
| Import rinominato in `libsoup-2.4.so.1` | `forbidden imported library` |
| Eseguibile troncato a 4 KiB | errore di parsing ELF |
| `--target x86_64-pc-windows-msvc` | `unsupported verification target for selected product` |

Test unitari nuovi (`tauri_desktop_policy_tests`, più il selettore in
`main.rs`): librerie WebKit ammesse solo per `desktop` e mai per `cli`/`ui`;
SONAME vicine rifiutate (WebKitGTK 4.0 e 6.0, GTK 4, maiuscole, path,
suffissi); solo target Linux GNU; nessuna eccezione X11 o path host;
selettore unico; `build-release --product desktop` rifiutato.

### CI remota (push e dispatch autorizzati dall'autore, 2 dicembre)

Primo giro su `f74f053`:
- Desktop [46901785548](https://github.com/UraganoAngelina/lintra/actions/runs/46901785548):
  **success** su Linux e Windows MSVC; nel job Linux la rimappatura e
  `verify-artifact --product desktop` sono passati sul runner Ubuntu 24.04.
- CI [46901793575](https://github.com/UraganoAngelina/lintra/actions/runs/46901793575):
  **failure** solo in Verify Windows, passo Test:
  `report::atomic::durability_tests::actual_kill_before_and_after_rename_preserves_complete_outputs_and_blocks_stale_part_reuse`,
  `left: []` contro `"created"` (riga 167). Verify Linux success; i job
  successivi sono stati saltati.

Causa: race del banco di prova, non del prodotto né di P8-03. Il processo
figlio scriveva `barrier.ready` con `fs::write`, che crea il file e poi lo
riempie; il padre aspetta che il file esista e legge subito la fase, quindi
può trovarlo vuoto. Non risultava fallito prima (sei esecuzioni PASS nella
qualifica U-REL-03). Le barriere SQLite scrivono file vuoti e ne controllano
solo l'esistenza: non hanno la race.

Correzione `324b67d`, decisa dall'autore dentro P8-03: il figlio scrive
`barrier.writing` e lo rinomina in `barrier.ready`. Locale: test del core
160 passed e 5 ignored, il test dei kill ripetuto 6 volte PASS, Clippy del
workspace `-D warnings` exit 0.

**Esito finale su `d47a74a`** (stesso codice di `324b67d`, più il dossier):
- Desktop [46906692787](https://github.com/UraganoAngelina/lintra/actions/runs/46906692787):
  **success** su Linux e Windows MSVC. Job Linux: rimappatura applicata,
  `artifact_verified=true` con le 15 librerie, `NATIVE_DESKTOP_SMOKE_PASS`,
  `SUPPLY_CHAIN_CHECK_PASS` e `SUPPLY_CHAIN_ADVISORIES_PASS`.
- CI [46906701918](https://github.com/UraganoAngelina/lintra/actions/runs/46906701918):
  **success** in tutti i job (Verify Linux e Windows MSVC, riapertura
  snapshot nei due versi, JSONL, pixel; `Qualify UI archives` skipped per il
  suo input opzionale). Il test dei kill passa in Test, Test all features e
  Test core without embedded bundle sui due sistemi. **Verifier CLI
  invariato e verde**: `artifact_verified=true` con le 4 librerie Linux e le
  DLL di sistema Windows, `negative_artifact_probe=rejected exit=1` su
  entrambi.

## Rischi residui

- La policy desktop elenca le librerie **dirette**; le librerie che WebKitGTK
  carica a runtime (e i suoi processi figli) non sono inventariate qui.
  L'inventario dell'ambiente reale è di T-MIG-P8-05 (build e smoke CachyOS).
- La policy desktop vale solo per Linux GNU. L'eseguibile Windows del
  desktop resta senza verifier: da decidere con il packaging NSIS
  (T-MIG-P8-04) o il gate artifact (T-MIG-P8-08).
- Riproducibilità dell'eseguibile desktop non provata (T-MIG-P8-06).
- Una nuova versione di wry/WebKitGTK che importi un'altra libreria fa fallire
  il verifier: è voluto, la lista va aggiornata con motivazione.

Prossima tecnicamente disponibile: T-MIG-P8-04 (dipende da P8-01 e P8-02);
T-MIG-P8-05 dopo l'integrazione di questa task.
