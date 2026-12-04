# T-MIG-P9-04 — Rimozione Slint in fase separata

Data 4 dicembre 2026. Stato: **DONE** (4 dicembre): review Codex round 1
APPROVED su `0f7eb5f` (`lintra-review-handoffs/T-MIG-P9-04-CODEX-REVIEW.md`),
integrazione autorizzata con fast-forward di `integration`. Commit di prodotto
`9a95fdd7706750997370e67ea785ba3cece3c641`; questo dossier e le evidenze nel
commit successivo. Prerequisito
T-MIG-P9-03 DONE (chiusura `1ae43d6`). Branch `work/T-MIG-P9-04` da
`integration` `1ae43d6`, worktree `/home/alberto/Desktop/LINTRA/lintra-p9-04`.

Fonti:
- prompt atomico `MIGRAZIONE_89/T-MIG-P9-04.md` («No Slint in product graph,
  archived source/tag accessible, per-OS native CI green»);
- `FONTI/MIGRATION_PLAN_V1_1_2026-10-30.md` (riga P9-04, G-MIG-9 «Slint
  remove last»);
- `RUNBOOK_RELEASE.md` (rollback P9-02, cutover P9-03);
- dossier P9-02 e P9-03, `T-P16-08-qualified-archives.json`.

Il `TASK_PROMPTS/T-MIG-P9-04.md` originale non è nel kit.

## Decisioni dell'autore (4/12, in sessione, prima di agire)

1. Tag di archivio: **entrambi**, con push su origin.
2. Push del branch `work/T-MIG-P9-04` e `workflow_dispatch` di `ci.yml` e
   `desktop.yml` sul branch. Nessun merge, nessun push di `integration`.
3. Spike `spikes/ui-prototype` e `ui-spike.yml`: **rimossi** anch'essi.

## Esito

Slint non è più nel grafo dei prodotti né nel repository. Il sorgente resta
accessibile dai due tag annotati su origin, il rollback dagli archivi
qualificati `lintra-ui 0.1.1-rc.1`. G-MIG-9 resta NOT_VERIFIED: mancano
P9-05..P9-07.

| Criterio | Evidenza | Esito |
|---|---|---|
| No Slint in product graph | lock del workspace senza pacchetti Slint; albero di `lintra` invariato e senza Slint; lock desktop senza Slint; guard in CI su Linux e Windows | PASS |
| Archived source/tag accessible | `ui-v0.1.1-rc.1` e `slint-legacy-final` su origin (`ls-remote`); file dei font letti dal tag con gli stessi digest | PASS |
| Per-OS native CI green | CI 47335283435 e Desktop 47335288990 su `9a95fdd`, Linux e Windows MSVC: success | PASS (CI GitHub, non Windows 11 né CachyOS) |

## Archivio

| Tag | Oggetto | Commit | Contenuto |
|---|---|---|---|
| `ui-v0.1.1-rc.1` | `36450a750310e171b9ee068ffb36c7b0cb33c77d` | `aa7be4f2fc76cf78d0f03fdcaf6d2b653c130829` | sorgente della release legacy qualificata (T-P16-08, CI 41036453232) |
| `slint-legacy-final` | `242959f2d99d280b0a3ce19b88c4f92c245f80f9` | `1ae43d66c75048d1b3bf8a670193c5a07a907ff1` | ultimo `integration` con Slint (chiusura di P9-03) |

`git ls-remote origin` restituisce gli stessi oggetti e commit (verificato
dopo il push). Il push di `slint-legacy-final` ha portato su origin anche gli
oggetti dei commit fino a `1ae43d6`; il ref `origin/integration` non è
cambiato (`c2e52ef`). Binari di rollback:
`/home/alberto/Desktop/LINTRA/lintra-releases/legacy-slint-0.1.1-rc.1/`
(`ffc7655c…` tar.gz, `ac265cc3…` zip, come in T-P16-08).

## Cosa cambia (commit `9a95fdd`)

- **Rimossi** (73 file): `ui/` (crate `lintra-ui`), `spikes/ui-prototype/`,
  `.github/workflows/ui-package.yml`, `ui-results.yml`, `ui-spike.yml`,
  `scripts/ui_package.py`, `scripts/tests/test_ui_package.py`,
  `scripts/tests/test_bootstrap_pixels.py` (caricava `ui/compare_pixels.py`).
- **Workspace.** `Cargo.toml`: `members = ["."]`, `exclude = ["xtask"]`.
  `Cargo.lock`: da 544 a 102 pacchetti. Escono `lintra-ui` e 441 pacchetti
  Slint o solo GUI. Nessun pacchetto aggiunto e nessuna versione cambiata: un
  confronto con `tomllib` mostra che ogni voce rimasta ha perso al massimo
  archi di dipendenza.
- **CI (`ci.yml`).** Tolti l'input `ui_packaging` e il job
  `ui-native-package`, i test `-p lintra-ui` (export condivisi Windows,
  directory-sync Linux), `check_missing_font.py`, i tre upload di pixel e
  catture, i job `compare-ui-pixels` e `compare-ui-regression`, e il passo
  apt di `libfontconfig1-dev` (serviva solo a `yeslogic-fontconfig-sys`, non
  più nel lock). Restano invariati gli altri passi, compresi il test CLI
  degli export condivisi Windows e la sua fixture SMB.
- **Guard (`scripts/check_workspace.py`, in CI).** Membro unico `lintra`;
  fallisce se un pacchetto `slint`, `slint-*` o `i-slint-*` compare
  ovunque nel grafo risolto del core oppure nel lock separato dell'app
  desktop (`apps/lintra-desktop/src-tauri/Cargo.lock`). Test aggiornati:
  grafo pulito, pacchetto Slint raggiungibile o no, secondo membro,
  grafo non risolto o con nodo mancante, lock desktop con e senza Slint.
- **Release tooling.** `scripts/release.py`: solo il prodotto `cli`
  (`ui_licenses` e i rami `product == "ui"` rimossi). `xtask`: niente
  `Product::Ui`, niente lista di librerie Slint (`comctl32`, `DWRITE`,
  `libfontconfig`…), niente eccezione per il literal X11 `/tmp/.X11-unix/X`,
  niente remap di `OUT_DIR`. Le policy CLI e desktop non cambiano; i test
  ora provano che `ui` è un prodotto sconosciuto e che la CLI rifiuta le
  librerie già ammesse per Slint.
- **App desktop (solo test e provenienza).** `assets-provenance.json`: i
  font IBM Plex e `OFL.md` indicano l'origine
  `slint-legacy-final:ui/ui/fonts/…` (`archived_source`) e `tokens.slint`
  passa in `archived_token_sources`. Prima della modifica ho ricalcolato gli
  SHA-256 dei cinque file dal tag: coincidono con quelli dichiarati.
  `assets.test.mjs` controlla il formato dell'origine e il digest delle copie;
  `information.test.mjs` controlla che `ui/` non esista e che né
  `release.py` né le notice citino Slint.
- **Spike Tauri.** `spikes/tauri-runtime/src/style.css` carica i font da
  `apps/lintra-desktop/public/fonts/` (stessi byte) invece che da `ui/`.
- `.gitattributes`: tolte le regole dei file rimossi.
- `docs/RUNBOOK_RELEASE.md`: versione senza `ui/Cargo.toml`, rimandi
  aggiornati e sezione «Slint archiviato (T-MIG-P9-04)» con tag, comandi
  per recuperare il sorgente, binari e provenienza dei font.

## Cosa NON cambia

- Nessun file sorgente del core, della CLI o dell'app desktop
  (`src/`, `schemas/`, `apps/lintra-desktop/src`, `src-tauri`, `public`), e
  l'albero risolto delle dipendenze di `lintra` è identico. La regola di
  firma Full di P9-08 però **non** è vuota, perché il suo perimetro comprende
  lock, workflow e tooling (vedi Verifiche e Rischi).
- Le sonde di rollback `legacy_rollback_smoke.py` e
  `windows_legacy_probe.ps1` restano: lavorano sugli archivi rilasciati, non
  sul sorgente.
- I nomi `lintra-ui.exe` in `src/persistence/key_file/tests.rs` e
  `tests/cad_progressives.rs` sono solo nomi di file di prova.
- Commenti storici con percorsi `ui/…` (`About.tsx`, `analysis.ts`,
  `reports.test.mjs`, `spikes/tauri-runtime/src-tauri/icons/mark.svg`),
  metadati degli strumenti di design (`.hallmark/preflight.json`,
  `.impeccable/design.json`) e il grafo generato `graphify-out/` non sono
  toccati. I documenti di architettura e `INTERNAL_USE.md` sono compito di
  T-MIG-P9-05.

## Verifiche

| Verifica | Esito |
|---|---|
| `cargo fmt --all -- --check` | PASS (exit 0) |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | PASS (exit 0) |
| `cargo test --workspace --all-features --locked` | PASS (exit 0): 2150 passati, 0 falliti, 16 ignorati, 224 binari di test |
| `cargo test -p lintra --no-default-features --locked` | PASS (exit 0) |
| `xtask`: fmt, `clippy --all-targets -D warnings`, `test --locked` | PASS: 21 passati, 1 ignorato |
| `python3 -m unittest discover -s scripts/tests` | PASS, 50 test (i test UI rimossi con i loro script; quelli di workspace e release riscritti o aggiunti) |
| `python3 scripts/check_workspace.py` | PASS: membro unico, nessun pacchetto Slint nel grafo né nel lock desktop |
| `npm test` (app desktop) | PASS 207/207 |
| `npm run lint`, `npm run build` | PASS (exit 0) |
| Workflow analizzate con PyYAML (8 file); job di `ci.yml`: `verify`, `cross-os-snapshots`, `compare-jsonl` | PASS |
| `git diff --check` | PASS |
| Riferimenti rimasti a `ui/`, `lintra-ui`, `ui-prototype` (`git grep`) | solo quelli elencati in «Cosa NON cambia» |
| Regola firma Full: `git diff --name-only 2baa48d 9a95fdd -- . ':(exclude)docs' ':(exclude,glob)*.md' ':(exclude)apps/lintra-desktop/tests'` | **non vuota**: 87 file (i 73 rimossi, lock, workflow, script, xtask, `.gitattributes`, `assets-provenance.json`, CSS dello spike). Nessuno è in `src/`, `schemas/`, `build.rs`, `apps/lintra-desktop/{src,src-tauri,public,index.html,package.json,package-lock.json}` (0 file) |
| Albero delle dipendenze di `lintra` prima (`1ae43d6`) e dopo (`9a95fdd`), con `--all-features`, `--no-default-features` e default, `--target all` | identico in pacchetti e feature, 123 righe, nessun pacchetto Slint ([core-tree-check.json](T-MIG-P9-04-evidence/core-tree-check.json), [core-dependency-tree.txt](T-MIG-P9-04-evidence/core-dependency-tree.txt)) |
| CI 47335283435 su `9a95fdd` (dispatch, branch pushato su autorizzazione) | **success**: Verify Linux (job 145048964866) e Windows MSVC (145048964463), snapshot incrociati Linux e Windows, confronto JSONL. In entrambi i Verify il guard stampa «no Slint package in the core/CLI graph or the desktop lock» |
| Desktop 47335288990 su `9a95fdd` | **success**: build e smoke X11 Linux (145048980616, con `SUPPLY_CHAIN_CHECK_PASS` e `SUPPLY_CHAIN_ADVISORIES_PASS`), build Windows (145048981052). Installer NSIS: skipped (input `installer` non chiesto; nessun file dell'app desktop cambia) |
| Build dello spike `tauri-runtime` | NOT_RUN: la sua workflow parte solo su `work/p1-foundations` o con dispatch, non autorizzato |

## Review e chiusura

Review Codex round 1 **APPROVED** su `0f7eb5f`, senza BLOCKER o MAJOR. R1
(MINOR): `T-MIG-P9-04-evidence/core-dependency-tree.txt` era citato ma non
versionato, perché `.gitignore` esclude `*.txt`. Chiuso nel commit di
chiusura: il file è aggiunto con `git add -f`, con SHA-256
`0bf129eb3f1521011ced0b24bc80e191a4744f92ecca63398879b14859a5c339`, uguale a
`sha256_after` di `--all-features` in `core-tree-check.json`. `.gitignore`
non cambia; un `.gitattributes` nella cartella (`-text -whitespace`) conserva
gli spazi in coda dell'output di `cargo tree`, quindi il digest.

## Rischi residui

- **Firma Full.** La firma di P9-08 vale per il cutover di P9-03 su
  `2edfe80` e non cambia. P9-04 non fa un nuovo cutover. Però la regola,
  applicata a `9a95fdd`, non è vuota. Se P9-06 o P9-07 vorranno riusare la
  firma sullo SHA finale, la regola chiede un nuovo report Full e una nuova
  firma: la decisione spetta all'autore in quelle task. Qui la registro
  soltanto, con l'evidenza che sorgenti di prodotto e grafo di `lintra` non
  cambiano.
- Il messaggio del commit `9a95fdd` dice «lintra-ui and 442 Slint/GUI-only
  packages»: in realtà sono 442 **compreso** `lintra-ui` (544 → 102).

- Le copie dei font dell'app desktop non hanno più un sorgente nel
  repository: l'origine è nel tag e il test controlla il digest delle copie.
  Se il tag sparisse da origin, resterebbe solo il digest.
- Il rollback verso Slint dipende dagli archivi in `lintra-releases/` (copia
  unica, senza backup) e dal tag per ricostruirli.
- Tolte le prove di parità dei pixel Slint fra Linux e Windows: l'app
  desktop ha le sue (P7/P8), non legate a Slint.
- `INTERNAL_USE.md` e i documenti di architettura citano ancora Slint fino
  a P9-05.

Prossima tecnicamente disponibile dopo l'integrazione: **T-MIG-P9-05**
(aggiornamento ARCH/DET/PLAN/ADR e status), che richiede P9-03 e P9-04 DONE.
