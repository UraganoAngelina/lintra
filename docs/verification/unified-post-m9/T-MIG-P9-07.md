# T-MIG-P9-07 — Gate finale e handoff maintenance

Data 4 dicembre 2026. Stato: **DONE** (4 dicembre): review Codex round 1
APPROVED su `92c2d7e` (`lintra-review-handoffs/T-MIG-P9-07-CODEX-REVIEW.md`),
R1 MINOR corretto nella chiusura; integrazione autorizzata con fast-forward di
`integration`; G-MIG-9 **PASS**. Prerequisiti
T-MIG-P9-01…P9-06 e T-MIG-P9-08 DONE (chiusura di P9-06 `7e06a67`). Branch
`work/T-MIG-P9-07` da `integration` `7e06a67`, worktree
`/home/alberto/Desktop/LINTRA/lintra-p9-07`. Task solo documentale.

Fonti:
- prompt atomico `MIGRAZIONE_89/T-MIG-P9-07.md` («G9 soltanto con LocalOnly e
  Full signoff, Windows11 NSIS offline, CachyOS smoke, rollback, diff final e
  change log»; nota: «consegna migration tecnica distinta dalla release
  interna aggregata; aggiorna scoreboard per SIOC/CAD/recovery»);
- `FONTI/MIGRATION_PLAN_V1_1_2026-10-30.md` §10 (definizione di G-MIG-9 e
  QG-1..8), §12 (campi obbligatori dell'handoff), §13 (criteri finali);
- `FONTI/MIGRATION_DECISIONS_V1_1_2026-10-30.md` (RSK-MIG-01..10, procedura di
  ratifica dei gate);
- `MASTER_PLAN_UNIFICATO.md` (G-REL e gate componenti, U-UI-02);
- `DEPENDENCY_GRAPH.json` e stato unificato;
- dossier P9-01…P9-06, P9-08 e il modello `G-MIG-8.md`.

Il `TASK_PROMPTS/T-MIG-P9-07.md` originale non è nel kit.

## Esito

[G-MIG-9](G-MIG-9.md): **PASS proposto** sul codice `39c1ffa` (app
`0.1.1-rc.5`) con sette limiti dichiarati, da confermare con la review e
l'integrazione autorizzata, come per G-MIG-8. Tutte le voci del criterio
hanno un'evidenza:

| Voce del criterio | Dove | Esito |
|---|---|---|
| Signoff LocalOnly | P9-01; sorgenti identici fra `2edfe80` e `39c1ffa` | PASS (campagna a 80 scenari su `2edfe80`) |
| Signoff Full | P9-08, riusato su `39c1ffa` per decisione dell'autore con nuova esecuzione (P9-06) | PASS |
| Windows 11 NSIS offline | P8-04 (due account, ciclo completo) e P9-06 (aggiornamento a rc.5 offline) | PASS |
| CachyOS smoke | P9-06 su `39c1ffa` | PASS |
| Rollback | P9-02 | PASS |
| Diff final | [G-MIG-9 § Diff final](G-MIG-9.md#diff-final), [final-diff.json](T-MIG-P9-07-evidence/final-diff.json) | PASS |
| Change log | [MAINTENANCE_HANDOFF § Change log](../../migration/MAINTENANCE_HANDOFF.md#change-log-della-migrazione) | PASS |
| CI final SHA | [final-ci-runs.json](T-MIG-P9-07-evidence/final-ci-runs.json): CI e Desktop success su `39c1ffa`, tutti i job | PASS |

La migrazione tecnica è distinta dalla release interna: lo scoreboard di
G-MIG-9 elenca i cinque componenti di G-REL (G-MIG-9, G-CADUI3, G-SIOC1,
G-OPS2, G-DUR) con i task mancanti, e a parte G-PERF e G-REAL (dopo R1). RSK-MIG-06 (SIOC/CAD) resta aperto e passa a quei gate.

## Cosa cambia

- `docs/verification/unified-post-m9/G-MIG-9.md` (nuovo): voci del gate,
  QG-1..8 sul codice finale, diff final, RSK-MIG-01..10, scoreboard verso
  G-REL, limiti.
- `docs/migration/MAINTENANCE_HANDOFF.md` (nuovo): handoff con i campi di §12
  (stato e SHA, file e API, verifiche, CI, decisioni, rischi, branch,
  prossime task), manutenzione periodica e change log P0…P9.
- `docs/unified-post-m9/MIGRATION_DECISIONS_CURRENT.md`: esito aggregato dei
  rischi e rinvio al gate nelle righe DEC-MIG-01 e CNF-MIG-01.
- `docs/adr/ADR-MIG-001.md` e `ADR-MIG-002.md`: stato in testa e nota
  d'esito rinviano al gate.
- `MIGRATION_IMPLEMENTATION_STATUS.md` e `IMPLEMENTATION_STATUS.md` (sezione
  «Documenti da aggiornare»: nessuno).
- Evidenze in `T-MIG-P9-07-evidence/`:
  - `final_diff.py` ricalcola da Git i fatti del diff final ed esce con 1 se
    uno non vale; output in `final-diff.json`;
  - `final-ci-runs.json` contiene i metadati delle due run sullo SHA finale.

## Cosa NON cambia

Nessun file di prodotto, test, workflow, lock, schema o asset. Lo stato
unificato (`UNIFIED_IMPLEMENTATION_STATUS.md`, conteggio, riga P9-07 e riga
dei gate G-MIG-9) si aggiorna solo nella chiusura dopo la review. Nessun
tag, push o distribuzione.

## Scelte da verificare

- **LocalOnly sul codice finale.** La firma di P9-01 è su `2edfe80`. Fra
  `2edfe80` e `39c1ffa` nessun file cambia nei sorgenti del core e dell'app,
  in `public`, `index.html`, Vite, schemi, bundle e golden (`final_diff.py`,
  controllo `localonly_sources_identical`). Su `39c1ffa` sono stati
  rieseguiti CI, suite locali e smoke. La campagna nativa a 80 scenari non è
  stata ripetuta: l'ho scritto come limite 1 invece di contarla come PASS.
- **PASS proposto.** La procedura di ratifica vieta di dare un gate per
  approvato senza prove e senza l'approvazione, quando questa è obbligatoria.
  Le due firme richieste ci sono (LocalOnly in P9-01 con il cutover approvato
  dall'autore; Full dell'autore in P9-08). L'esito diventa PASS nello stato
  unificato solo alla chiusura autorizzata.
- **RSK-MIG.** «Chiuso» vale per la migrazione. 07 (SQLite e recovery)
  resta di G-DUR e U-OPS; 06 resta aperto.
- **Attribuzione dei commit del core.** Nel diff final i commit sono
  raggruppati per argomento. Solo dove il commit lo dice nomino il task
  (`git log cb70bee..39c1ffa -- src`).

## Prossima task READY

Dal grafo (`original_dependencies` + `integration_dependencies`), dopo
l'integrazione:
- **U-UI-02** (scorecard LocalOnly/Full e handoff a CAD), che dipende solo da
  T-MIG-P9-07;
- già disponibili U-OPS-03 e U-NORM-04 (WAITING_INTEGRATION) e U-PERF-02.

## Verifiche

| Verifica | Esito |
|---|---|
| `python3 docs/verification/unified-post-m9/T-MIG-P9-07-evidence/final_diff.py <out>` | PASS, exit 0: golden invariati, sorgenti LocalOnly identici, solo documentazione dopo `39c1ffa` |
| `final_diff.py` dopo il commit del task; caso negativo in un worktree usa e getta (una riga aggiunta a `scripts/check_workspace.py` e committata) | PASS, exit 0; negativo exit 1 su `only_docs_after_product` |
| Metadati CI 47354773784 e Desktop 47354781681 (`gh run view`) | success, tutti i job, `head_sha` `39c1ffa` |
| Link relativi dei nuovi documenti | risolti (controllo con script) |
| `python3 scripts/check_unified_plan.py` | PASS |
| `git diff --check` | PASS |
| Suite Rust/Node, CI nuova | NOT_RUN: task solo documentale; le prove del codice finale sono di P9-06 |

## Rischi residui

- G-REL aperto: servono G-SIOC1, G-CADUI3, G-OPS2 e G-DUR, nessun P0/P1, e
  l'autorizzazione di pubblicazione.
- I sette limiti di G-MIG-9: LocalOnly nativo su `2edfe80`, Full Windows da
  CI, Windows 11 parziale su rc.5, rollback verso Slint solo dagli archivi,
  artefatti senza backup né tag, share reale, eccezioni della supply chain.
- Backup: la decisione del 3/12 (nessun backup alla prima distribuzione) va
  riesaminata in U-OPS-06 e G-REL.

## Correzione dopo l'ultrareview (30 dicembre 2026)

T-UR-228: `final_diff.py` elenca anche il percorso rimosso da una rinomina.
Rieseguito su `7e06a67`, produce lo stesso `final-diff.json` ed esce con 0.
