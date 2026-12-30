# T-MIG-P9-06 — Release finale e prove cross-OS post cleanup

Data 4 dicembre 2026. Stato: **DONE** (4 dicembre): review Codex round 1
APPROVED su `2de1823` (`lintra-review-handoffs/T-MIG-P9-06-CODEX-REVIEW.md`),
integrazione autorizzata con fast-forward di `integration`. Prerequisiti
T-MIG-P9-04 e T-MIG-P9-05 DONE (chiusura `12ec76f`). Branch
`work/T-MIG-P9-06` da `integration` `12ec76f`, worktree
`/home/alberto/Desktop/LINTRA/lintra-p9-06`; branch pushato su autorizzazione
per la CI.

Fonti:
- prompt atomico `MIGRAZIONE_89/T-MIG-P9-06.md` («Suite native Linux e Windows
  verified final SHA; non riusare test pre-rimozione»; nota: «qualifica
  artefatto nativo e provenienza senza tag automatici»);
- `FONTI/MIGRATION_PLAN_V1_1_2026-10-30.md` (riga P9-06, G-MIG-9);
- `MASTER_PLAN_UNIFICATO.md` (G-MIG-9; G-REL separato);
- `RUNBOOK_RELEASE.md` (sezioni P8-06, P9-02, P9-03, P9-04);
- dossier P8-04, P8-05, P8-06, P9-02, P9-03, P9-04, P9-08 e il report
  `T-MIG-P9-08-FULL-SIGNOFF.md`.

Il `TASK_PROMPTS/T-MIG-P9-06.md` originale non è nel kit.

## Esito

Candidato finale dell'app desktop **`0.1.1-rc.5`**, source SHA
**`39c1ffa049e413dccdc2e1aac257fd0d0a34a09c`**, costruito dopo la rimozione
di Slint. Suite Linux e Windows rieseguite su quello SHA, senza riusare prove
precedenti:

| Superficie | Evidenza su `39c1ffa` | Esito |
|---|---|---|
| CI remota | CI 47354773784 (Verify Linux e Windows MSVC, snapshot incrociati, JSONL) e Desktop 47354781681 (build Linux/Windows, smoke, riproducibilità, supply chain, installer) | PASS, success |
| Linux core (CachyOS) | replica parziale del job `verify` di `ci.yml`: 11 passi, [gli altri solo in CI](#passi-linux-eseguiti-solo-in-ci) | PASS |
| Linux desktop (CachyOS) | replica parziale del job Linux di `desktop.yml` ([passi solo in CI](#passi-linux-eseguiti-solo-in-ci)), smoke Wayland e relocated, audit di sicurezza | PASS |
| Full, Linux | `full_scorecard.py` sui binari finali: contratto 18, bridge 13, nativo 13 | PASS (riga Windows PENDING per costruzione) |
| Full, Windows | test Full nei job MSVC della CI di questo SHA: 31/31 | PASS (Windows Server, non Windows 11) |
| Windows 11 (VM) | installer CI: rc.3 poi aggiornamento a rc.5, probe dell'account standard | PASS |

G-MIG-9 resta NOT_VERIFIED: lo chiude T-MIG-P9-07. Nessuna distribuzione
(G-REL aperto), nessun tag.

## Review e chiusura

Review Codex round 1 **APPROVED** su `2de1823`, senza BLOCKER, MAJOR o MINOR.
Codex ha interrogato direttamente CI e Desktop su `39c1ffa`, ricalcolato i
digest di evidenze e artefatti esterni, rieseguito il verificatore Full
Windows (31/31, negative 18/31 e 13/31), ricostruito i 94 percorsi della
regola della firma Full e ritrovato nella sessione le decisioni dell'autore.
Rischi residui del rapporto: G-MIG-9 e G-REL aperti, Windows Full solo dai
test MSVC, artefatti solo locali, build locale distinta dai binari CI.

## Decisioni dell'autore (4/12), chieste prima di agire

1. **Versione:** `0.1.1-rc.5` solo per l'app desktop. La rc.4 era già usata
   come installer di prova in P8-04/P9-02.
2. **Push e CI:** push del solo branch del task, dispatch di `ci.yml` e
   `desktop.yml` con `installer=true`. Niente push di `integration`, merge o
   tag.
3. **Firma Full:** riuso della firma di P9-08 con una nuova esecuzione Full
   sullo SHA finale (sotto).
4. **Spazio disco** (1 GB libero): cancellate le cache Cargo rigenerabili
   `lintra/target/debug` e `lintra/target/x86_64-unknown-linux-gnu`; la cache
   Rust e `node_modules` sono state spostate/copiate da `lintra-p9-08`.

## Cosa cambia

Commit del task:

| SHA | Contenuto |
|---|---|
| `c1efb12` | versione dell'app `0.1.1-rc.3` → `0.1.1-rc.5` in `package.json`, `package-lock.json` (due voci), `tauri.conf.json`, `src-tauri/Cargo.toml` e `src-tauri/Cargo.lock` (voce `lintra-desktop`); SBOM rigenerata con `scripts/supply_chain.py sbom` (versione e digest dei lock); `desktop-installer.yml` costruisce rc.5 e l'installer di prova rc.6 |
| `39c1ffa` | `apps/lintra-desktop/tests/ipc-vectors.json`: il vettore `info` condiviso fissa `app_version`; il test Rust `shared_wire_vectors_match_the_real_dispatcher` lo confronta col dispatcher reale ed era fallito su Linux e Windows (Desktop 47351364104). Il vettore è un input dei test (`include_str!` sotto `#[cfg(test)]`), non entra nell'eseguibile: l'exe locale ha lo stesso digest prima e dopo (`62a1d84d…`) |
| (questo commit) | `RUNBOOK_RELEASE.md`, sezione «candidato finale dopo il cleanup»; dossier ed evidenze |

Il core resta `0.1.1-rc.3`: `validator_version`, report e golden sono
invariati. Le fixture dei test frontend con `app_version` rc.3 sono dati
fittizi dei componenti, non legati alla versione reale, e passano.

## Cosa NON cambia

Sorgenti del core (`src/`), dell'app (`apps/lintra-desktop/src`,
`src-tauri/src`, `public`, `index.html`, configurazione Vite), schemi, bundle,
golden, contratto IPC, CLI, persistenza. Verificato con
`git diff --stat 2baa48d 39c1ffa -- src apps/lintra-desktop/src
apps/lintra-desktop/src-tauri/src apps/lintra-desktop/public
apps/lintra-desktop/index.html apps/lintra-desktop/vite.config.ts schemas
bundles`: vuoto.

## Linux (CachyOS, Hyprland, Wayland)

Script nelle evidenze: `linux/core-ci-replica.sh` (parte del job `verify` di
`ci.yml`) e `linux/desktop-ci-replica.sh` (parte del job Linux di
`desktop.yml`, più la build release della CLI per la scorecard). La tabella
elenca tutti i passi eseguiti in locale. Esiti per passo in
`linux/logs/core-exits.txt` e nel log della replica.

| Passo | Esito su `39c1ffa` |
|---|---|
| `python3 -m unittest discover -s scripts/tests` | PASS, 50 test |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --workspace --all-targets --target x86_64-unknown-linux-gnu --locked -- -D warnings` | PASS |
| `cargo test --workspace … --locked` | PASS, 1071 pass, 8 ignored |
| clippy e test `--all-features` | PASS, 1079 pass, 8 ignored |
| `cargo test -p lintra --no-default-features` | PASS, 1071 pass, 8 ignored |
| `python3 scripts/check_workspace.py` | PASS |
| xtask fmt, clippy, `cargo test … -- --include-ignored` (con `LINTRA_TEST_BIN` come in CI) | PASS, 22 test |
| `npm run lint`, `npm test`, `npm run build` | PASS, 207/207 |
| desktop `cargo fmt`, `cargo test` release, `clippy`, `build` | PASS, 99 pass, 4 ignored |
| `cargo xtask verify-artifact --product desktop` | PASS, `artifact_verified=true`, 15 librerie, `openssl_sys=absent` |
| `python3 scripts/supply_chain.py check` | PASS |
| `cargo build --release --bin lintra` | PASS: `lintra 0.1.1-rc.3 (commit 39c1ffa…)`, `db455afa…` |

Eseguibile desktop locale `62a1d84dcfdd7ad8c85d5f0d0777fb7c610c46e2821ec9fbc746805f6340f44b`
(diverso da quello CI: host, percorsi e toolchain locali; la riproducibilità
binaria è provata in CI da `desktop_reproducible.py`, P8-06).

### Passi Linux eseguiti solo in CI

Le repliche locali non comprendono questi passi, che su `39c1ffa` hanno come
sola prova i job Linux, entrambi success:

| Job | Passi |
|---|---|
| Verify Linux, CI 47354773784 | benchmark `validation`, `persistence` e `persistence_profiles` in modalità smoke; export del database SQLite per l'altro OS; `cargo xtask build-release --verify-reproducible --verify-artifact`; quickstart del README; `bundle-data` e sonda di packaging |
| Desktop Linux, Desktop 47354781681 | `npm ci`; smoke sotto Xvfb/X11 (in locale lo smoke è su Wayland); ricostruzione byte per byte con `desktop_reproducible.py`; `supply_chain.py advisories` |

La build desktop locale inoltre non mappa la cartella target su
`/lintra-build`, come fa invece la CI.

Prove native (`linux/native/`):

| Prova | Esito |
|---|---|
| `native_smoke.py` su Wayland (`GDK_BACKEND=wayland`, senza `DISPLAY`) | PASS: exit 0, `LINTRA_DESKTOP_READY`, stderr vuoto |
| `tauri_runtime_relocated_smoke.py` | PASS, `RELOCATED_NATIVE_SMOKE_PASS independent_cwd embedded_assets` |
| `security_audit.py` | PASS, `PRODUCTION_POLICY_AUDIT_PASS` |
| `full_scorecard.py <lintra-desktop> <lintra> <out>` | `source_sha` `39c1ffa…`, `worktree_clean` true; contratto 18/18, bridge 13/13, nativo 13/13 (12 scenari Full più XLSX = CLI); `linux` PASS, `overall` `PENDING_WINDOWS`, exit 1 per costruzione senza `--windows` (come in P9-08). Catture in `linux/native/captures/` |

Deviazioni dalla CI, come in P8-05/P9-08: Node 26.13.1 di sistema (pin
26.13.0), quindi `node_modules` copiato da `lintra-p9-08` (`2baa48d`) invece
di `npm ci`; `-j 4`; `supply_chain.py advisories` (rete) NOT_RUN in locale,
PASS in CI. Fra `2baa48d` e `39c1ffa` il `package-lock.json` non è identico:
cambiano le due voci di versione del package radice, da rc.3 a rc.5. Le
dipendenze sono le stesse.

## Windows

**CI su `39c1ffa`.** Verify `x86_64-pc-windows-msvc` (fmt, clippy, test,
all-features, export condiviso SMB sintetico, bench smoke, release, README,
bundle) e «Windows desktop build» (lint/test/build frontend, test e clippy
nativi, smoke React/IPC, ricostruzione byte per byte): success.
`windows-ci/windows_ci_full_tests.py` legge i log dei due job e conta i test
Full con le liste della scorecard (`full-cases.json`, `FULL`, controparte
Windows di `native_path`): **31/31**
([riepilogo](T-MIG-P9-06-evidence/windows-ci/windows-ci-full-tests.json)).
Negative: un solo log dà 13/31 o 18/31 ed exit 1. Dal 30 dicembre 2026
(T-UR-227) lo script legge da ogni log job, run e revisione, li registra nel
riepilogo con il digest del log, ed esce con 0 solo per i due job attesi su
`39c1ffa`.

**Windows 11 (VM `Windows11-Lintra-Test`).** Build 26300, snapshot
`LINTRA-P8-04-PRETEST-20261202` ripristinato prima e dopo. Banco
`C:\LintraP906` adattato da P9-02 (script e record in `win11/admin` e
`win11/records`), Internet bloccato in uscita, Autologon Sysinternals con
firma Microsoft `Valid` (`5d96bbc4…`), password casuale mai stampata.

| Passo | Esito |
|---|---|
| Hash degli installer nella VM | rc.3 `7bcead8b…` (cutover P9-03), rc.5 `d388ce9f…` (ricevuta CI 47354781681) |
| Installazione rc.3 `/S` (amministratore) | exit 0, HKLM `0.1.1-rc.3`, exe `45c97a4a…` |
| `lintra-agent`, fase `install` | **PASS**: sessione console 1 non elevata, finestra «Lintra» chiusa con exit 0, smoke `LINTRA_DESKTOP_READY`, profilo WebView2 in `%LOCALAPPDATA%\Lintra\webview`, nessuna cartella Tauri predefinita, Program Files invariato e scrittura negata |
| Aggiornamento a rc.5 `/S` | exit 0, HKLM `0.1.1-rc.5` |
| `lintra-agent`, fase `update` | **PASS**: exe `88cd0e23…` = `installed_exe` della ricevuta CI, `file_version` `0.1.1-rc.5`, finestra e smoke come sopra, budget `f93800cd…` e sentinella `05132be6…` identici alla fase `install` |
| Ripristino | revert dello snapshot; `restore-check`: niente Lintra, banco, regola, task, autologon o dati dell'account; VM spenta |

Note del banco, nessuna del prodotto:
- Il primo `00-prepare` ha perso la connessione SSH (exit 255) dopo aver
  scaricato Autologon; rilanciato, exit 0. Il record del primo tentativo è
  conservato (`00-prepare-attempt1-ssh-reset.json`).
- Nella cattura `update-desktop.png` la finestra della console del task
  pianificato copre parte della finestra di Lintra; titolo, exit e smoke
  sono verificati dal probe.
- Il primo `virsh shutdown` dopo il revert è arrivato durante l'avvio ed è
  stato ignorato; spegnimento poi dall'interno del guest.

Non eseguiti su Windows 11, per la decisione dell'autore dell'1/12 e di P9-08:
scenari Full interattivi nella VM, intervalli di frame, secondo account.

## Firma Full

La regola di T-MIG-P9-08 fra `2baa48d` e `39c1ffa` stampa 94 percorsi
(elenco nel [manifest](T-MIG-P9-06-evidence/release-manifest.json)):
- 67 sono `ui/` e `spikes/ui-prototype/`, rimossi in P9-04;
- 2 sono dello spike `spikes/tauri-runtime/` (`README.md`, `src/style.css`),
  che non è il prodotto;
- gli altri 25: workflow (`ci.yml`, `desktop-installer.yml`, le tre workflow UI rimosse),
  `.gitattributes`, `Cargo.toml` e `Cargo.lock` del workspace (solo
  rimozioni, P9-04), `scripts/` e `xtask/` di release;
- per l'app: versione (`package.json`, `package-lock.json`, `tauri.conf.json`,
  `Cargo.toml`, `Cargo.lock` di `src-tauri`), `sbom.cdx.json`,
  `assets-provenance.json` (sorgente dei font spostata sul tag) e
  `README.md`.

Nessun sorgente di prodotto. Su decisione dell'autore (4/12) il report
firmato di P9-08 vale per questo SHA con la nuova esecuzione Full qui sopra:
scorecard nativa Linux sui binari finali e 31/31 test Full nei job MSVC.

## Artefatti e provenienza

Fuori dal repository, in
`/home/alberto/Desktop/LINTRA/lintra-releases/desktop-0.1.1-rc.5/`:
`installer/` (installer rc.5 e ricevuta), `linux/` e `windows/` (eseguibili
CI con `BUILD.json` e `SHA256SUMS`), `test-only/` (rc.6), `SHA256SUMS`,
`release-manifest.json`. `sha256sum -c` PASS; `source_sha` di entrambi i
`BUILD.json` = `39c1ffa…`.

| Artefatto | SHA-256 |
|---|---|
| `Lintra_0.1.1-rc.5_x64-setup.exe` (303.521.824 byte) | `d388ce9fbfa91fff1a687e67bfaa2ea11a43c7d2faf1e0010cff6595768f98c7` |
| exe installato | `88cd0e238c0689b7e35933627ed9c76286cf290cdb23e476e481133ef31c8525` |
| `linux/lintra-desktop` (CI) | `778e3422c6eeab1514dc70624d2971a2a8e677ea98050c2d464ebf2119087b42` |
| `windows/lintra-desktop.exe` (CI) | `a1dacde7d07cf9b59283a840774ab23fa5c6b400395c56c97b811f6f38f747f2` |
| `test-only/Lintra_0.1.1-rc.6_x64-setup.exe` | `fbe84e0c3065575088bb46814c4dcc630f2e6316d1525c4f86025761914726a8` |

Nel repository: [manifest](T-MIG-P9-06-evidence/release-manifest.json),
copie di `BUILD.json` e della ricevuta, `SHA256SUMS-artifacts`. La cartella
delle evidenze ha un proprio `SHA256SUMS` e un `.gitattributes`
(`-text -whitespace`) che conserva CRLF e spazi dei file Windows e dei log.

## Primo candidato `c1efb12` (non usato come prova)

Sulla prima SHA la suite core locale era tutta PASS, ma la Desktop
47351364104 è fallita sul vettore IPC (sopra) e la CI 47351357934 è stata
annullata. Anche la replica desktop locale falliva sullo stesso test. Log in
`linux/logs/first-candidate-c1efb12/`, compreso il primo `xtask-test`
fallito perché non avevo impostato `LINTRA_TEST_BIN` come fa la CI. Nessuna
prova di quello SHA è usata per l'accettazione.

## Verifiche

| Verifica | Esito |
|---|---|
| CI 47354773784, Desktop 47354781681 su `39c1ffa` | PASS (success, tutti i job) |
| Suite Linux locali su `39c1ffa` | PASS (tabelle sopra) |
| Scorecard Full Linux | PASS, Windows PENDING per costruzione |
| Test Full Windows MSVC (CI) | PASS 31/31 |
| Windows 11 install rc.3 + update rc.5 | PASS |
| `sha256sum -c SHA256SUMS` (evidenze e artefatti) | PASS |
| `python3 scripts/check_unified_plan.py`, `git diff --check` | PASS |

## Rischi residui

- G-MIG-9 NOT_VERIFIED fino a T-MIG-P9-07; G-REL aperto, nessuna consegna ai
  colleghi.
- Artefatti solo in locale, senza backup (decisione del 3/12); gli artefatti
  di Actions scadono dopo 7 giorni (installer) o secondo la retention.
- Il riuso della firma Full poggia su una decisione dell'autore, non su una
  regola vuota.
- Windows 11: niente scenari Full interattivi, frame, secondo account o
  export su condivisione reale in questa task.
- Nessun tag del candidato rc.5: se serve, è una richiesta separata.

Prossima tecnicamente disponibile dopo l'integrazione: T-MIG-P9-07 (gate
finale e handoff maintenance).

## Correzioni dopo l'ultrareview (30 dicembre 2026)

- **T-UR-227:** `windows_ci_full_tests.py` riceve anche la revisione attesa. Il
  riepilogo è stato rigenerato dagli stessi due log archiviati: le 31 righe
  sono invariate e si aggiunge `jobs`. Digest precedenti: script `0a116ba1…`,
  riepilogo `82b1f24d…`.
- **T-UR-229:** `linux/desktop-ci-replica.sh` si ferma se il checkout manca o
  non è a `39c1ffa`. La versione eseguita il 4 dicembre è `5df1440a…`; log ed
  esiti sono i suoi e non sono stati rifatti.
- **T-UR-231:** corretti qui sopra l'ambito delle repliche locali e la
  descrizione del `package-lock.json`. Gli esiti non cambiano.
