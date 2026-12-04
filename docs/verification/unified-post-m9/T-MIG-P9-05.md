# T-MIG-P9-05 — Aggiornamento ARCH/DET/PLAN/ADR e status

Data 4 dicembre 2026. Stato: **IN_REVIEW** (non DONE). Prerequisiti
T-MIG-P9-03 e T-MIG-P9-04 DONE (chiusura `73905f9`). Branch
`work/T-MIG-P9-05` da `integration` `73905f9`, worktree
`/home/alberto/Desktop/LINTRA/lintra-p9-05`.

Fonti:
- prompt atomico `MIGRAZIONE_89/T-MIG-P9-05.md` («QG-8: documenti-to-update
  vuoto, aggiornamenti revisionati e collegati ad ADR»);
- `FONTI/MIGRATION_PLAN_V1_1_2026-10-30.md` (riga P9-05; QG-8 «doc sync e
  registri risolti»);
- `docs/MASTER_IMPLEMENTATION_PLAN.md` §QG-8 (elenco «documenti da aggiornare»
  di `IMPLEMENTATION_STATUS.md` vuoto, nessun CNF aperto per le sezioni toccate);
- ADR-MIG-001..004, `MIGRATION_DECISIONS_CURRENT.md`,
  `CONFLICT_RESOLUTION_MATRIX.md`;
- precedente di metodo: `docs/verification/T-P18-04-document-sync.md`;
- dossier P9-01, P9-02, P9-03, P9-04, P9-08 e i gate G-MIG-1..8 nello stato
  unificato.

Il `TASK_PROMPTS/T-MIG-P9-05.md` originale non è nel kit.

## Esito

Dopo il cutover (P9-03) e il ritiro di Slint (P9-04), i documenti che
descrivevano Slint come GUI corrente sono allineati. Le modifiche sono
collegate ad ADR-MIG-001 (sostituzione N-24) e ADR-MIG-002 (target GUI) e ai
dossier che provano ogni fatto. L'elenco «documenti da aggiornare» è vuoto per
la migrazione. G-MIG-9 resta NOT_VERIFIED (P9-06 e P9-07); G-REL aperto.

| Criterio | Evidenza | Esito |
|---|---|---|
| Documenti-to-update vuoto | gate documentale: 52 documenti che nominano Slint, tutti classificati; `documents_to_update: []` ([inventario](T-MIG-P9-05-doc-inventory.json)); sezione «Documenti da aggiornare» di `IMPLEMENTATION_STATUS.md` | PASS |
| Collegati ad ADR | ARCH §39D, DET Addendum B, N-24 del PLAN, `MIGRATION_DECISIONS_CURRENT` e CNF-03 rinviano ad ADR-MIG-001; ADR-MIG-001 registra l'esito con i link ai dossier; ADR-MIG-002 rinvia a G-MIG-1/8 | PASS |
| Aggiornamenti revisionati | review Codex | in attesa |

## Metodo

Ogni modifica è una nota datata o una correzione puntuale. Il testo
ratificato resta leggibile: niente riscritture della storia, delle ratifiche
o delle sezioni legacy. Le sezioni Slint di ARCH §39D e DET Addendum B
restano come storia, con uno stato in testa. Nessun nuovo fatto senza un
dossier che lo provi.

Classi dell'inventario:
- `UPDATED in T-MIG-P9-05` (24): descrizione corrente corretta qui;
- `UPDATED in T-MIG-P9-04` (2): runbook e provenienza degli asset;
- `STATUS_AT_CLOSURE` (1): `UNIFIED_IMPLEMENTATION_STATUS.md`, che si aggiorna
  nel commit di chiusura dopo la review;
- `HISTORICAL` (15), `RECEIVED_SOURCE` (3), `CONTRACT_CONTEXT` (4),
  `RULE_SATISFIED` (1), `TOOL_METADATA` (2): invariati, con il motivo per
  file nel JSON.

Restano fuori dalla ricerca, perché storici per costruzione: dossier di
verifica, fonti ricevute e storico del kit, prompt delle task, rapporti di
design, proposte e preflight Slint→Tauri.

## Cosa cambia

- **ARCH** (`docs/ARCHITECTURE.md`): delta in testa (Slint ritirato), stato
  4/12 in testa a §39D (sottosezioni = storia del prodotto legacy, sorgente nei
  tag), decisione Slint di §39 marcata storica con rinvio ad ADR-MIG-001.
- **DET** (`docs/DETAILED_DESIGN.md`): delta in testa, Milestone J, stato 4/12
  in testa all'Addendum B.
- **PLAN** (`docs/MASTER_IMPLEMENTATION_PLAN.md`): testa, riga N-24, fase P16
  marcata storica (due punti). Le righe DEC/CNF/RSK del piano originale sono
  la sua storia chiusa e non cambiano.
- **ADR**: ADR-MIG-001 ha una sezione «Esito: cutover e ritiro di Slint» con
  i link a P9-01, P9-08, P9-02, P9-03, P9-04. Non è una nuova decisione.
  ADR-MIG-002: riga della vecchia GUI e nota sulle prove G-MIG-1/8.
- **Registri**: `MIGRATION_DECISIONS_CURRENT.md` (residui di DEC-MIG-01/02 e
  CNF-MIG-01/02), CNF-03 in `CONFLICT_RESOLUTION_MATRIX.md` superata da
  ADR-MIG-001.
- **Status**: `IMPLEMENTATION_STATUS.md` («Documenti da aggiornare»: nessuno
  per la migrazione, con rinvio all'inventario), `MIGRATION_IMPLEMENTATION_STATUS.md`
  (nota datata).
- **Documenti operativi**: `README.md` (struttura con `apps/lintra-desktop/`,
  link rotto a `ui/README.md` rimosso, guard del workspace),
  `INTERNAL_USE.md` (GUI corrente e tabella delle superfici con i gate reali),
  `LOCAL_DATA_INVENTORY.md`, `PORTABLE_KEY_BUNDLE.md`,
  `MANUAL_DATA_MANAGEMENT.md`, `EXPORT_DESTINATIONS.md`,
  `KEY_CUSTODY_RECOVERY.md`, `PERSISTENCE_OPERATIONS.md`,
  `REPORT_FORMATS.md`, `DEPENDENCIES.md` (voce della rimozione delle
  dipendenze), `TAURI_PROCESS_OWNERSHIP.md`, `MIGRATION_BRIDGE.md`,
  `MIGRATION_SCOPE_PARITY.md` (nota; la matrice resta quella della scorecard
  P9-01), `apps/lintra-desktop/README.md`, `spikes/tauri-runtime/README.md`.
- **Gate**: [T-MIG-P9-05-doc-gate.py](T-MIG-P9-05-doc-gate.py) e il JSON che
  produce.

## Cosa NON cambia

- Nessun file di codice, test, workflow, lock, schema o asset: il gate
  rifiuta qualsiasi file cambiato che non sia Markdown, a parte il proprio
  script e JSON.
- `UNIFIED_IMPLEMENTATION_STATUS.md` si aggiorna solo alla chiusura.
- `docs/unified-post-m9/MASTER_PLAN_UNIFICATO.md`: le sue regole su Slint
  («conservato fino a cutover qualificato e rollback dimostrato») sono state
  rispettate, non vanno cambiate.
- `AGENTS.md`: la regola corrente («GUI React + TypeScript strict + Tauri 2»)
  è già giusta; il resto è registro di ratifiche.
- Contratti IPC v1 (`docs/migration/ipc-v1/`): citano la vecchia UI solo per
  confronto.
- Commenti nel codice che citano `ui/…` (`About.tsx`, `analysis.ts`,
  `reports.test.mjs`, `mark.svg`) e i metadati `.hallmark`/`.impeccable`:
  cambiarli toccherebbe file di prodotto; restano come note storiche.

## Verifiche

| Verifica | Esito |
|---|---|
| `python3 docs/verification/unified-post-m9/T-MIG-P9-05-doc-gate.py 73905f9` | PASS, exit 0: 52 documenti classificati, 27 file cambiati (dossier compreso), 19 link nuovi risolti, 0 problemi |
| Gate, casi negativi (file ripristinati dopo ciascuno) | nuovo documento non classificato → exit 1; link nuovo rotto e link a `../ui/README.md` → exit 1; modifica a `scripts/release.py` → exit 1 |
| `python3 scripts/check_unified_plan.py` | PASS, exit 0 |
| `git diff --check` | PASS |
| `docs/governance/verify_policy.py` | FAIL, exit 1, **già sulla base `73905f9`** (stesso esito con le modifiche messe da parte): il manifest GOV del 26/10 fissa hash di ARCH/DET e del piano superati dalle ratifiche successive. Non è in CI. Non lo tocco |
| Regola firma Full di P9-08 sul diff di questa task (`73905f9`→lavoro) | stampa `apps/lintra-desktop/README.md` e `spikes/tauri-runtime/README.md`: non sono nel bundle (nessun riferimento in `tauri.conf.json`, `vite.config`, `index.html`). La regola era già non vuota da P9-04 |
| Suite Rust/Node, CI remota | NOT_RUN: solo documentazione, nessun push |

## Rischi residui

- I rischi RSK-MIG-01..10 di `MIGRATION_DECISIONS_CURRENT.md` non sono
  chiusi qui: la loro verifica è nel gate finale P9-07.
- U-OPS-03 resta WAITING_INTEGRATION: archivi e report per account dell'app
  desktop non sono collegati (lo dice `INTERNAL_USE.md`).
- Le colonne «stato reale» di `MIGRATION_SCOPE_PARITY.md` restano quelle
  dell'11 novembre, con una nota: la matrice è l'input della scorecard P9-01.
- `verify_policy.py` resta rosso per un motivo precedente a questa task.

Prossima tecnicamente disponibile dopo l'integrazione: **T-MIG-P9-06**
(release finale e prove cross-OS post cleanup), che richiede P9-04 e P9-05
DONE. Lì serve la decisione dell'autore sulla firma Full per lo SHA finale.
