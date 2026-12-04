# T-MIG-P9-08 — Signoff autonomo Full e controllo visibilità capability

Data 4 dicembre 2026. Stato: **DONE** (4 dicembre): review Codex round 2
**APPROVED** su `a80e80c`, R1 e R2 risolti, nessun nuovo rilievo
(`lintra-review-handoffs/T-MIG-P9-08-CODEX-REVIEW.md`). Integrazione per
fast-forward di `integration` a `a80e80c`, senza push. G-MIG-9 resta
NOT_VERIFIED. Il round 1
(`89ee0d0`) è **CHANGES_REQUESTED**, con R1 MAJOR e R2 MINOR
(`lintra-review-handoffs/T-MIG-P9-08-CODEX-REVIEW.md`); la risposta è in
[Rilievi del round 1](#rilievi-del-round-1). Prerequisiti
T-MIG-P9-01 e T-MIG-P7-09 DONE. Branch `work/T-MIG-P9-08` da `integration`
`2baa48d` (chiusura di P9-02), worktree `/home/alberto/Desktop/LINTRA/lintra-p9-08`.

Fonti:
- prompt atomico `MIGRAZIONE_89/T-MIG-P9-08.md` («Accettazione umana esplicita
  di Full, con report referenziato alla stessa source SHA del cutover»);
- `FONTI/MIGRATION_PLAN_V1_1_2026-10-30.md` (riga P9-08, G-MIG-9);
- `MIGRATION_DECISIONS_V1_1` (DEC-MIG-07, RSK-MIG-06, RSK-MIG-10);
- `MIGRATION_SCOPE_PARITY.md` («Profili compilabili e instradamento»: il
  frontend riceve da Rust capability e motivi, storico e approval non esposti);
- `docs/migration/ipc-v1/FULL.md` e `full-cases.json`;
- dossier T-MIG-P7-09 (scorecard Full su `783473c`), T-MIG-P7-02 (audit della
  policy di produzione), T-MIG-P9-01.

Il `TASK_PROMPTS/T-MIG-P9-08.md` originale non è nel kit.

## Esito

**Full accettato dall'autore il 4 dicembre 2026** sullo SHA
`2baa48d46870094df21d46fcca5d93ef9079f7f3`, con i limiti dichiarati:
[report di firma](T-MIG-P9-08-FULL-SIGNOFF.md). G-MIG-9 resta NOT_VERIFIED:
manca il cutover (P9-03).

## Preflight

- **Stato superato.** La scorecard Full di P7-09 è su `783473c`. Dopo, il
  prodotto è cambiato:
  - `main.rs`, con i dati in `%LOCALAPPDATA%\Lintra`;
  - `state/perf.rs`;
  - icone e installer;
  - `src/report/xlsx.rs` e le dipendenze calamine/zip (`2edfe80`).

  Il criterio chiede la stessa source SHA del cutover, quindi la scorecard è
  stata rieseguita sullo SHA attuale.
- **Decisioni dell'autore (4/12), chieste prima di partire:**
  1. Windows: scorecard nativa su CachyOS più i test Full MSVC della CI di
     `2edfe80`; nessuna nuova campagna Windows 11 in VM. La riga Windows della
     scorecard resta PENDING ed è dichiarata.
  2. Legame con il cutover: la firma vale per lo SHA del report. P9-03 può
     usarla solo se i file di prodotto sono identici; la regola e il comando
     sono nel report.
- **Capability.** Nessun documento chiede un nuovo meccanismo: la regola è
  che il frontend non esponga capability non qualificate e che le
  disponibilità vengano da Rust. Si verifica lo stato attuale, senza aggiungere
  codice di prodotto.

## Cosa cambia

- `docs/verification/unified-post-m9/T-MIG-P9-08-FULL-SIGNOFF.md` (nuovo):
  report di firma con SHA, evidenze, visibilità delle capability, limiti e
  firma.
- `apps/lintra-desktop/tests/security_audit.py`: `mozilla.org` tra gli host
  ammessi nel bundle. **Regressione preesistente**: P8-02 (`42bd0e9`, 2/12) ha
  aggiunto `THIRD_PARTY_NOTICES` con il testo MPL-2.0, che contiene tre volte
  `mozilla.org/MPL/2.0/`. È il testo di licenza mostrato in Informazioni,
  come i già ammessi `www.apache.org` e `scripts.sil.org`: una stringa, mai
  caricata (CSP `default-src 'none'`, connessioni solo IPC). L'audit non gira
  in CI e nessun dossier P8 lo ha rieseguito: il fallimento è emerso solo qui.
  Gli altri 26 controlli non cambiano.
- Evidenze in `T-MIG-P9-08-evidence/`.

## Cosa NON cambia

Nessun file di prodotto (core, CLI, adapter, frontend, configurazione Tauri,
lock, workflow). Nessuna rimozione di Slint. Il contratto ratificato
`full-cases.json` resta com'è (la discrepanza di stato è già segnalata in
P7-09).

## Prove

### Build sullo SHA `2baa48d`

Worktree pulito.
- `npm run build`;
- `cargo build` release del desktop (`--features tauri/custom-protocol`);
- `cargo build --release --bin lintra`.

Tutti con exit 0 ([log](T-MIG-P9-08-evidence/linux/build.log.gz)). Desktop
`e4bb92016af4…`; CLI `9f2679a0cc0a…` (`lintra 0.1.1-rc.3 (commit 2baa48d…)`).
Le cache Rust e `node_modules` sono state spostate da worktree chiusi
(`lintra-p7-09/target`, `lintra-p8-08/apps/lintra-desktop/{src-tauri/target,node_modules}`):
il disco era al 97%. Node locale 26.13.1 contro il pin 26.13.0, come in P8.

### Scorecard Full (CachyOS, Hyprland, WebKitGTK)

`python3 tests/full_scorecard.py <lintra-desktop> <lintra> <out>`: exit 1 per
costruzione, perché senza `--windows` la riga Windows è PENDING
([scorecard.json](T-MIG-P9-08-evidence/linux/scorecard.json),
[log](T-MIG-P9-08-evidence/linux/scorecard.log.gz)).

| Sezione | Esito |
|---|---|
| `source_sha` `2baa48d…`, `worktree_clean` true | ok |
| Contratto Full, 18 casi per nome esatto | 18 PASS |
| Bridge desktop Full, 13 test | 13 PASS |
| Nativo: 12 scenari `full-`/`results-full-` più XLSX = CLI | 13 PASS |
| Windows | PENDING (decisione dell'autore) |
| `linux` / `overall` | PASS / `PENDING_WINDOWS` |

### Windows: CI su `2edfe80`

Dai log scaricati con `gh run view --job … --log`, `Verify
(x86_64-pc-windows-msvc)` della CI 47133309429 e `Windows desktop build` della
Desktop 47133317441, entrambe success, mostrano `… ok` per:
- i 18 casi del contratto, con la controparte Windows di `native_path`
  (`WINDOWS_COUNTERPART` della scorecard);
- i 13 test bridge della scorecard.

Totale 31/31 ([riepilogo](T-MIG-P9-08-evidence/windows-ci/windows-ci-full-tests.json),
log gzip nella stessa cartella). È Windows Server, non Windows 11 né WebView2
interattivo.

### Visibilità delle capability

| Prova | Esito |
|---|---|
| `python3 tests/security_audit.py` dopo la build | exit 0, 27/27, `PRODUCTION_POLICY_AUDIT_PASS` ([ricevuta](T-MIG-P9-08-evidence/capability/security-audit.json)); prima della correzione: exit 1 solo sul controllo degli host |
| `cargo test … -- --exact state::tests::invalid_calls_and_forged_intentions_never_advance_state` | exit 0, 1 passed ([log](T-MIG-P9-08-evidence/capability/forged-operations-test.log.gz)) |
| Operazioni del dispatcher (`configuration.rs`, `jobs.rs`, `results.rs`, `exports.rs`, `state.rs`) e chiamate in `src/ipc.ts` | solo configurazione, piano, validazione, budget, risultati, report ed export; nessun riferimento a `HistoricalValidationService`, `validate_snapshot`, approvazione, persistenza o cross-run in `src-tauri/src` fuori dal test sopra |
| Sezioni dell'interfaccia (`shell.ts` `VIEWS`) | Analisi, Risultati, Informazioni |
| Full non degradato e rifiuto visibile | bridge `full_preparation_uses_all_required_inputs_and_never_downgrades_to_local_only` PASS; cattura `full-prepare-refused` PASS |

### Altre verifiche

| Verifica | Esito |
|---|---|
| `python3 -m unittest discover -s scripts/tests` | PASS, 50 test, exit 0 |
| `python3 scripts/check_workspace.py` | PASS, exit 0 |
| `git diff --check` | PASS |
| Rust/Node completi, CI remota | NOT_RUN: prodotto invariato, vale la CI di `2edfe80`; nessun push autorizzato |

## Rischi residui

- Full su Windows 11 nativo non riprovato sullo SHA firmato: c'è solo la CI
  MSVC su Windows Server. L'autore lo ha accettato.
- L'eseguibile Linux provato è una build locale, non l'artefatto CI
  riproducibile.
- La firma decade se P9-03 cambia file di prodotto.
- `security_audit.py` non è in CI: può regredire ancora senza che nessuno se
  ne accorga. Non lo aggiungo alla CI in questa task (fuori scope, workflow).
- Solo fixture sintetiche, nessuna certificazione normativa.

## Rilievi del round 1

- **R1 (MAJOR), fondato e corretto.** La regola di cutover escludeva `*.md`
  in tutto il repository. `apps/lintra-desktop/public/fonts/OFL.md` entra nel
  bundle (`main.tsx`, `?raw`), quindi una sua modifica sarebbe passata come
  «solo documentazione». Ci sono anche README accanto ai dati del prodotto, in
  `schemas/` e `bundles/embedded/`.

  La nuova regola esclude solo tre percorsi: `docs/`, i `*.md` della radice
  (`:(exclude,glob)*.md`, dove il glob non attraversa le cartelle) e
  `apps/lintra-desktop/tests/`. Controllato con `git grep` che nessun codice
  di prodotto, `build.rs` o configurazione Tauri/Vite/Cargo legga `docs/` o i
  Markdown della radice: `docs/` è incluso solo da test del core.

  La [verifica](T-MIG-P9-08-evidence/cutover-rule-check.json) costruisce
  alberi sintetici da `2baa48d`, con un indice temporaneo e senza toccare
  branch o indice:
  - passano: solo documentazione, solo uno script di prova desktop;
  - vengono segnalati: `OFL.md`, un README di schema, il README del bundle
    incorporato, `main.tsx`, `src/bundle.rs`, `tests/cli_full.rs`;
  - la regola vecchia lascia passare i primi tre, riproducendo R1;
  - su `89ee0d0` la nuova regola non stampa nulla.

  È la stessa condizione firmata («file di prodotto identici»), resa
  corretta, non più ampia: la firma resta valida senza una nuova domanda
  all'autore.
- **R2 (MINOR), fondato e corretto nel testo.** Le catture `full-monitor-pass1`
  e `full-monitor-later` mostrano entrambe la prima passata («Controlli sui
  singoli tracciati: tracciato S»): lo scenario «later» aspetta un tempo
  fisso. Il report non dichiara più un monitor nativo nelle due passate. Cita
  i test bridge che coprono la seconda passata
  (`full_progress_is_one_bounded_sample_per_trace_and_pass`,
  `full_cancel_through_ipc_in_each_pass_publishes_nothing_and_leaves_nothing`)
  e aggiunge il limite. Nessuna nuova cattura.

Prossima tecnicamente disponibile dopo l'integrazione: **T-MIG-P9-03**
(cutover: P9-01, P9-02 e P9-08 DONE).
