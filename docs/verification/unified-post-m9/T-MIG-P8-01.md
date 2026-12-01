# T-MIG-P8-01 — CI dual Rust + TypeScript senza abbassare gate

Data 1 dicembre 2026. Stato: **IN_REVIEW** (non DONE). Prerequisito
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
| `python3 -m unittest discover -s scripts/tests` | PASS |
| Validazione YAML locale | NOT_RUN: nessun parser YAML né actionlint disponibile; blocco `on:` controllato a vista |
| CI remota su questo SHA (QG-1/QG-2 con i nuovi eventi) | NOT_RUN: richiede un push, da autorizzare |

## Rischi residui

- I nuovi trigger non sono ancora stati eseguiti da GitHub: finché non gira
  una CI su questo SHA, la sintassi e gli eventi sono verificati solo
  localmente.
- Il branch di default non è protetto: i controlli girano ma non sono
  obbligatori per il merge. Renderli obbligatori è una decisione dell'autore.
- Più run: ogni push e pull request esegue anche i job desktop (Windows).

Prossima tecnicamente disponibile: T-MIG-P8-02 (dipende da P8-01).
