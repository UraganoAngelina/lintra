# T-MIG-P8-01 — CI dual Rust + TypeScript senza abbassare gate

Data 1 dicembre 2026. Stato: **DONE** (2 dicembre): review Codex round 1
**APPROVED** su `950e05f` senza rilievi
(`lintra-review-handoffs/T-MIG-P8-01-CODEX-REVIEW.md`); integrazione per
fast-forward di `integration` a `950e05f`, senza push. Prerequisito
T-MIG-P7-08 DONE (G-MIG-7 PASS per decisione dell'autore). Branch
`work/T-MIG-P8-01` da `integration` `78a37eb`, worktree
`/home/alberto/Desktop/LINTRA/lintra-p8-01`.

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P8-01.md` («QG-1/QG-2 con test
frontend, cargo workspace, TS lint/typecheck, Windows MSVC»); MIGRATION_PLAN
v1.1 §10 (QG-1: `cargo fmt/clippy/test --workspace` e frontend CI; QG-2:
Linux + Windows MSVC nativi sullo stesso SHA; G-MIG-8: «CI CLI/core
invariata»); workflow `ci.yml` e `desktop.yml`; `scripts/release.py`. Il
`TASK_PROMPTS/T-MIG-P8-01.md` originale non è nel kit.

## Preflight: cosa c'era già

- **`desktop.yml`**, job Linux e Windows MSVC: `npm ci` bloccato, lint
  TypeScript stretto (`tsc --noEmit` con `noUnused*` e
  `noFallthroughCasesInSwitch`, `strict: true` nel tsconfig), test frontend
  (`node --test`), build tipata (`tsc` + Vite), `cargo fmt --check`, `test`,
  `clippy -D warnings` e `build` dell'adapter sul target nativo, smoke nativo.
- **`ci.yml`**: workspace cargo (core, CLI, adapter Slint) su Linux e
  Windows MSVC, golden e confronti, test degli script.
- Ultima prova delle due insieme: CI46632946691 e Desktop46632953655 su
  `51d56d9`, success (checkpoint P7).

I passi c'erano; mancava che girassero **insieme**:
- `desktop.yml` partiva solo su push a `work/p1-foundations` che toccasse
  `apps/lintra-desktop/**` e a mano: una pull request non eseguiva mai il gate
  TypeScript/desktop;
- l'adapter compila il crate core e il bundle embedded
  (`lintra = { path = "../../.." }`), ma una modifica del core non rieseguiva
  la CI desktop;
- `ci.yml` partiva sul push a `main`, che non esiste: il branch di default è
  `work/p1-foundations` (`gh repo view`), non protetto.

## Cosa cambia

- `.github/workflows/desktop.yml`: stessi eventi di `ci.yml` (push a `main` e
  a `work/p1-foundations`, ogni pull request, avvio manuale), senza filtro di
  percorso. Job e passi invariati.
- `.github/workflows/ci.yml`: il push copre anche `work/p1-foundations`. Job,
  passi e input invariati: la CI core/CLI non cambia (G-MIG-8).
- `scripts/tests/test_ci_gates.py` (nuovo, eseguito da `ci.yml` con
  `python -m unittest discover -s scripts/tests`): legge le due workflow come
  testo e fallisce se una perde un evento o acquisisce un filtro, o se un job
  desktop, Linux o Windows MSVC, perde un gate (install bloccato, lint,
  test, build, fmt, test, Clippy `-D warnings`, build sul suo target, smoke)
  o tollera i fallimenti. Otto abbassamenti sono verificati come rifiutati.

## Cosa NON cambia

Nessun file di prodotto, nessun passo o job delle workflow, nessuna
dipendenza, nessun gate di rilascio (`release.py` resta su `ci.yml`: il gate
CI/release è T-MIG-P8-08). Nessuna protezione del branch configurata:
richiederebbe un'azione sul repository remoto.

## Test

| Comando | Esito |
|---|---|
| `python3 -m unittest scripts/tests/test_ci_gates.py -v` | PASS (2 test, 8 abbassamenti rifiutati) |
| `check()` sulle workflow di `integration` (prima della modifica) | 4 problemi: `ci.yml` senza il branch di default; `desktop.yml` senza pull request, senza `main`, con filtro di percorso |
| `python3 -m unittest discover -s scripts/tests` | PASS (26 test) |
| Validazione YAML (`uv run --no-project --with pyyaml`, fuori dal repo) | PASS: entrambe le workflow si caricano; `on` = push `[main, work/p1-foundations]`, `pull_request`, `workflow_dispatch`; job invariati |

### Replica locale dei job Linux (2 dicembre 2026, `36514d9`)

Comandi ufficiali di `desktop.yml` (job `linux`) e di `ci.yml` (job `verify`,
target `x86_64-unknown-linux-gnu`), uno per passo con exit code; log in
`~/.cache/lintra-T-MIG-P8-01/logs/`. Tutti exit 0.

| Passo | Esito |
|---|---|
| desktop: `npm run lint`, `npm test`, `npm run build` | PASS (206/206 test frontend) |
| desktop: `cargo fmt --check`, `test`, `clippy -D warnings`, `build` (`--release --target x86_64-unknown-linux-gnu --features tauri/custom-protocol`) | PASS (98 passed, 4 ignored) |
| desktop: `tests/native_smoke.py` sul binario `76444a4f…3f8a` | PASS, `NATIVE_DESKTOP_SMOKE_PASS` |
| core: `cargo fmt --all --check`, `clippy --workspace` (default e `--all-features`) `-D warnings` | PASS |
| core: `cargo test --workspace` (default e `--all-features`) | PASS (1116 passed, 9 ignored ciascuno) |
| core: `cargo test -p lintra --no-default-features` | PASS (1071 passed, 8 ignored) |
| `scripts/check_workspace.py`, xtask `fmt` e `clippy` | PASS |

Scostamenti dalla CI, come nei dossier precedenti: Node di sistema 26.13.1 al
posto del pin 26.13.0, quindi `npm ci` è sostituito da `node_modules` copiati
dal worktree P7-09 con `package-lock.json` identico (verificato con `cmp`);
`xvfb-run` non è installato, quindi lo smoke gira sul display reale
(Hyprland). Benchmark smoke, campagne SMB/export e passi Windows restano
alla CI remota.

### CI remota sullo SHA `36514d9` (1 dicembre 2026, `workflow_dispatch`)

| Run | Esito |
|---|---|
| CI [46692403671](https://github.com/UraganoAngelina/lintra/actions/runs/46692403671) | success: Verify Linux e **Windows MSVC** (tutti i passi success; `test_ci_gates` eseguito su entrambi, 2/2 ok), snapshot incrociati, JSONL e pixel. `Qualify UI archives` skipped: richiede l'input opzionale `ui_packaging`, come al checkpoint P7 |
| Desktop adapter [46692412910](https://github.com/UraganoAngelina/lintra/actions/runs/46692412910) | success: Linux build + smoke X11; **Windows MSVC** lint, test e build frontend, fmt/test/Clippy/build, smoke nativo |

QG-1 (workspace cargo + frontend) e QG-2 (Linux e Windows MSVC sullo stesso
SHA) sono quindi verificati in CI remota su `36514d9`. Il commit successivo
cambia solo questo dossier.

## Rischi residui

- I run remoti sono `workflow_dispatch`. Gli eventi nuovi (push sul branch di
  default, `pull_request` per `desktop.yml`) entreranno in azione solo dopo
  l'integrazione su `work/p1-foundations` o alla prima pull request. GitHub ha
  già caricato le due workflow (i run lo dimostrano) e il blocco `on` è stato
  verificato con PyYAML, ma lo scatto degli eventi non è ancora stato osservato.
- Il branch di default non è protetto: i controlli girano ma non sono
  obbligatori per il merge. Renderli obbligatori è una decisione dell'autore.
- Più run: ogni push e pull request esegue anche i job desktop (Windows).

Prossima tecnicamente disponibile: T-MIG-P8-02 (dipende da P8-01).
