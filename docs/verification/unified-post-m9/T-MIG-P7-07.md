# T-MIG-P7-07 — Test regressione core/CLI/PERSIST

Data 30 novembre 2026. Stato: **IN_REVIEW** (non DONE). Prerequisiti
T-MIG-P7-03, T-MIG-P7-04 e T-MIG-P7-05 DONE. Branch `work/T-MIG-P7-07` da
`integration` `c223a98`, worktree `/home/alberto/Desktop/LINTRA/lintra-p7-07`.

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P7-07.md`. MIGRATION_PLAN v1.1,
riga P7-07: «Golden byte-stable Linux/Windows; G-MIG-7 vietato se
regressioni senza decisione». MASTER_PLAN_UNIFICATO, riga P7-07 e G-MIG-7.
Workflow `.github/workflows/ci.yml`, job `Verify` e confronti cross-OS.
Dossier T-MIG-P0-01, che fissa la baseline di ingresso della migrazione, e
T-MIG-P7-04, per il corpus sintetico. Il `TASK_PROMPTS/T-MIG-P7-07.md`
originale non è nel kit.

## Preflight

- **Baseline di riferimento:** `cb70bee19f2d470c3ac2e98828343b32e23b3f0a`.
  È la baseline qualificata della migrazione (T-MIG-P0-01, CI42990775714:
  Linux e MSVC, JSONL e riapertura SQLite cross-OS) ed è antenata di
  `c223a98`.
- **Cosa la migrazione ha toccato nel core da `cb70bee`:**
  - Golden (`tests/golden/`), fixture, schemi, bundle, `reference-data`,
    `Cargo.toml` e `Cargo.lock` sono identici (`git diff` vuoto).
  - Nel codice di runtime cambiano 15 file non di test di `src/`: indice JSONL
    condiviso ed export del report (T-MIG-P4-07…P4-10), budget, acquisizione
    del bundle, anteprima dell'input e guida al campo (T-MIG-P4-01, P4-02,
    P5-05). Ci sono anche il consenso per le destinazioni condivise
    (U-OPS-04, `5fbe8cf`) e la durabilità della pubblicazione (`7d4c02e`,
    qualificata in U-OPS-04 con CI43060623511 e codice di U-REL-03).
  - `src/persistence` cambia solo nei test.
- **Ultima CI remota completa:** CI45394234948 su `3057a02` (checkpoint
  G-MIG-5). Da allora nel core è cambiato solo `src/report/index.rs`
  (T-MIG-P6-01): un conteggio per tracciato e un accessor in sola lettura,
  che non cambiano alcun output.
- **Stato storico:** T-PERSIST-08, CAD12 e P18-04 risultano DONE in
  `IMPLEMENTATION_STATUS.md`. I loro test fanno parte della suite eseguita.

## Cosa cambia

- `tests/cli_version_regression.py` (nuovo): confronta due build reali
  della CLI sulle stesse richieste sintetiche. Ogni binario lavora nella
  propria directory.
  - JSONL degli errori e JSONL di audit storico: confronto byte per byte.
  - Summary JSON: uguali dopo aver tolto soltanto i campi che descrivono il
    run, cioè `validator_version`, `started_at` ed `elapsed`. Nell'audit
    storico si tolgono anche `audit.metadata.candidate.created_at`, che
    deriva da `started_at`, e `candidate.fingerprint`: cambiano anche fra
    due run dello stesso binario della baseline (verificato).
  - XLSX: confronto parte per parte. Si azzerano solo le righe del foglio di
    riepilogo il cui puntatore JSON nomina quei campi, e le date
    `created`/`modified` di `docProps/core.xml`.
  - Exit code ed eventi su stdout.

  Lo scenario storico fa creare l'archivio SQLite alla baseline, che vi
  registra un primo invio. Poi ciascun binario, su una copia dello stesso
  archivio, esegue `history check`, la preview e il commit di un secondo
  invio. `--self-test` prova che il confronto rileva un byte cambiato, un
  campo di risultato cambiato e un file in più, e che toglie solo il
  percorso dichiarato.
- Nessuna modifica a sorgenti di prodotto, golden, schemi, workflow CI o
  dipendenze.

## Risultati

### Suite Linux della CI (job `Verify`), su `c223a98`

[Passi ed exit code](T-MIG-P7-07-regression/ci-linux-steps.md), script [suite.sh](T-MIG-P7-07-regression/suite.sh). I conteggi
sono in [summary.json](T-MIG-P7-07-regression/summary.json); i log
compressi sono nella stessa cartella. Tutti i 21 passi replicabili su Linux
escono con 0:

| Passo | Esito |
|---|---|
| test Python degli strumenti, `cargo fmt --all --check` | PASS |
| clippy workspace, default e `--all-features`, `-D warnings` | PASS |
| `cargo test --workspace`, default e `--all-features` | PASS: 129 binari, 1.116 superati, 0 falliti, 9 ignorati (in entrambe) |
| `cargo test -p lintra --no-default-features` | PASS: 1.071 superati, 8 ignorati |
| directory-sync Linux (test ignorato che la CI esegue esplicitamente) | PASS |
| `check_workspace.py`, `check_missing_font.py` | PASS |
| bench smoke `validation`, `persistence`, `persistence_profiles` | PASS |
| export dello snapshot SQLite sintetico | PASS |
| xtask fmt, clippy e test `--include-ignored` (18) | PASS |
| `xtask build-release --verify-reproducible --verify-artifact`, quickstart del README, `bundle-data`, sonda di packaging | PASS, artefatto `03e8d05a…` |

I 9 ignorati sono gli stessi dichiarati: helper di sottoprocesso,
qualifiche manuali (XLSX normativo dell'autore, misura CAD83, sonda di
memoria XLSX), il directory-sync eseguito a parte e le due qualifiche
SQLite cross-OS. I golden (`tests/golden.rs`, CAD12/CAD83, DSL, SIOC,
derivati) passano byte per byte contro gli attesi invariati da `cb70bee`.

### Baseline `cb70bee` contro `c223a98`, CLI di release

Entrambe le CLI sono compilate come le compila `xtask build-release`
(`--features embedded-bundle --target x86_64-unknown-linux-gnu`): baseline
`98bc7667…`, candidato `d1765f72…`.
[Ricevuta](T-MIG-P7-07-regression/cli-version-regression-receipt.json):
**PASS**, 13 scenari, 371 s.

| Scenario | Esito della CLI (baseline = candidato) | Confronto |
|---|---|---|
| 6 golden sintetici (`validate` SYNTHETIC v1) | 0 o 2 | JSONL byte-identici, summary e XLSX uguali senza i campi del run |
| Full CADSHAPE 0% / 1% / 100% (corpus di P7-04) | 0 / 2 / 2 | JSONL byte-identici fino a 177 MB, summary e XLSX uguali |
| stress 300k / 1M (`validate`) | 2 / 2 | JSONL byte-identici, 103 MB e 344 MB |
| storico: `check`, preview e commit sull'archivio creato dalla baseline | 0 | audit JSONL ed errori byte-identici, summary e audit-summary uguali, stessi eventi |

Il corpus è stato rigenerato con il generatore deterministico di P7-04
(`perf_write_inputs_for_the_direct_call`) e confrontato con il manifest già
committato: `PERF_MANIFEST_OK 19 files`.

La sonda di packaging della CI (`embedded`, `external`,
`external-override`) produce JSONL byte-identici con la baseline, con il
candidato e con l'artefatto di release della suite (hash in
[summary.json](T-MIG-P7-07-regression/summary.json)).

### PERSIST

- Il codice di runtime di `src/persistence` non cambia da `cb70bee`.
- La suite comprende i test SQLite: storia, metadati, protezione, formati
  logici v1/v2 con byte v1 invariati, compatibilità legacy-storage-v1 e
  riavvio dei processi. Comprende anche i bench `persistence` e
  `persistence_profiles`.
- Nello scenario storico la CLI corrente legge, verifica ed estende un
  archivio scritto dalla baseline, con risultati identici a quelli della
  baseline stessa.

## Cosa NON è stato eseguito

- **Windows (MSVC):** la parte Windows dell'acceptance («golden
  byte-stable Linux/Windows»), i confronti cross-OS di JSONL, pixel e
  snapshot SQLite, la riapertura dello snapshot dell'altro OS e i test di
  esportazione condivisa su Windows. Servono la CI remota su questo SHA o un
  successivo, cioè push con autorizzazione dell'autore: NOT_RUN, al
  checkpoint del blocco P7. Non attribuisco a questa task un esito Windows.
- La job `ui-package` facoltativa, e i workflow `desktop.yml` e `sqlite.yml`
  non pertinenti a core/CLI/PERSIST.
- `cli_version_regression.py` su Windows: non provato. Il file della chiave
  storica viene creato con permessi POSIX; su Windows serviranno gli ACL che
  la CLI richiede.

## Esito rispetto all'acceptance

- **Linux:** golden byte-stable e nessuna regressione fra la baseline della
  migrazione e `c223a98` su core, CLI e PERSIST. Nessuna differenza da
  decidere.
- **Windows:** NOT_RUN. G-MIG-7 resta NOT_VERIFIED; questa task non lo
  dichiara.

## Test

| Comando | Esito |
|---|---|
| `T-MIG-P7-07-regression/suite.sh` (passi Linux di `ci.yml`, ricevuta sopra) | PASS, 21/21 exit 0 |
| `python3 tests/cli_version_regression.py --self-test` | PASS (0) |
| `python3 tests/cli_version_regression.py <baseline> <candidato> <out> --corpus <corpus>` | PASS (0), 13 scenari |
| lo stesso con la baseline contro sé stessa (controllo dei campi del run) | PASS (0) |
| `tests/packaging_probe.py produce` (baseline, candidato) e `compare` | PASS |
| `apps/lintra-desktop/tests/perf_manifest.py check` sul corpus rigenerato | PASS, 19 file |
| CI remota Linux/Windows | NOT_RUN (serve autorizzazione al push; checkpoint P7) |

## Rischi residui

- Senza la CI Windows la stabilità byte per byte su Windows è dimostrata
  solo fino a `3057a02` (CI45394234948). Il delta successivo del core
  (`src/report/index.rs`) non cambia gli output, ma non è stato eseguito su
  Windows.
- Il confronto fra versioni esclude per percorso i campi del run. Un cambio
  di formato dentro quei soli campi non verrebbe rilevato; i golden li
  fissano con valori di test.
- Una sola macchina Linux.

Prossime tecnicamente disponibili: T-MIG-P7-09; T-MIG-P7-08 dopo P7-09.
