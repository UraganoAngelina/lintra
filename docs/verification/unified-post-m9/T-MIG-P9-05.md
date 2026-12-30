# T-MIG-P9-05 — Aggiornamento ARCH/DET/PLAN/ADR e status

Data 4 dicembre 2026. Stato: **DONE** (4 dicembre): review Codex round 2
APPROVED su `b324025` (`lintra-review-handoffs/T-MIG-P9-05-CODEX-REVIEW.md`),
integrazione autorizzata con fast-forward di `integration`. Prerequisiti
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
descrivevano Slint come GUI corrente sono allineati, e con il round 2 anche le
descrizioni correnti dell'app desktop, dei registri e dei dati locali rimaste
indietro rispetto ai gate G-MIG-2..8 (vedi «Rework del round 1»). Le modifiche sono
collegate ad ADR-MIG-001 (sostituzione N-24) e ADR-MIG-002 (target GUI) e ai
dossier che provano ogni fatto. L'elenco «documenti da aggiornare» è vuoto per
la migrazione. G-MIG-9 resta NOT_VERIFIED (P9-06 e P9-07); G-REL aperto.

| Criterio | Evidenza | Esito |
|---|---|---|
| Documenti-to-update vuoto | gate documentale: 52 documenti che nominano Slint, tutti classificati, `documents_to_update: []` ([inventario](T-MIG-P9-05-doc-inventory.json)); rilettura semantica dei documenti aggiornati contro codice e dossier (round 2: R1); sezione «Documenti da aggiornare» di `IMPLEMENTATION_STATUS.md` | PASS. Il gate prova classificazione, link e perimetro, non il senso dei testi: quello lo prova la rilettura |
| Collegati ad ADR | ARCH §39D, DET Addendum B, N-24 del PLAN, `MIGRATION_DECISIONS_CURRENT` e CNF-03 rinviano ad ADR-MIG-001; ADR-MIG-001 registra l'esito con i link ai dossier; ADR-MIG-002 rinvia a G-MIG-1/8 | PASS |
| Aggiornamenti revisionati | review Codex: round 1 CHANGES_REQUESTED (R1, R2), round 2 APPROVED su `b324025` | PASS |

## Rework del round 1

Review Codex round 1 su `1a0a5f2`: CHANGES_REQUESTED. Entrambi i rilievi
sono fondati.

**R1 (MAJOR): descrizioni correnti non sincronizzate.** Il primo giro cercava
le frasi su Slint e lasciava altre descrizioni dell'app desktop ferme a fasi
precedenti. Ho verificato ogni frase sul codice (`main.rs`, `ipc.rs`,
`exports.rs`, `budget.rs`, `main.tsx`) e sui dossier dei gate, poi l'ho
corretta:
- `apps/lintra-desktop/README.md`: registry IPC completo (configurazione,
  budget, risultati, export), Full multi-tracciato nello stesso worker con il
  signoff P9-08, la shell usa le API (P6, «Salva il report» P6-08). Tolti
  «Full resta rifiutato fino a P4-11» e «la shell P5-01 non le richiama».
- `MIGRATION_DECISIONS_CURRENT.md`: tutte le righe sono ora correnti.
  - DEC-MIG-03: P1-04, P7-01/02/03, P7-08, P9-08, con il limite del crash
    dump.
  - DEC-MIG-04: ratifica G-MIG-2 del 15/11 (pacchetto `45fce38`), P4 e
    P7-01/05.
  - DEC-MIG-05: G-MIG-5, P7-06 e P9-01.
  - DEC-MIG-07: P9-01 e P9-08; CAD e SIOC restano aperti.
  - DEC-MIG-08: `SUPPLY_CHAIN_CHECKED` (P8-02, G-MIG-8), con le eccezioni da
    rivedere entro il 2/3/2027.
  - CNF-MIG-03: G-MIG-5 e G-MIG-7, con gli intervalli di frame Windows
    NOT_MEASURED.
  - RSK-MIG: rinvio al gate finale P9-07.
- `INTERNAL_USE.md`: il percorso shared è implementato (policy Rust U-OPS-04,
  avviso e conferma P6-08). La mancata prova su una cartella condivisa reale
  (P9-01) è scritta come limite. Le prove su due account di P8-04 sono
  distinte da U-OPS-03, che resta aperta.
- `LOCAL_DATA_INVENTORY.md`: `config` e `webview` sotto
  `%LOCALAPPDATA%\Lintra` esistono (P8-04, due account). Archivi, report e
  spool per account restano U-OPS-03. Lo spool nel `%TEMP%` di Windows è
  provato in P7-08 (ACL dell'account, permanenza dopo kill). La riga
  configurazione cita `resource-budget.json`. I limiti privacy/crash sono
  conservati. Le fonti di codice sono quelle dell'app desktop.
- La ricerca di altre frasi superate negli altri documenti aggiornati ha
  corretto:
  - `EXPORT_DESTINATIONS.md` («futura UI» → P4-10/P6-08, con lo stesso limite
    shared);
  - `KEY_CUSTODY_RECOVERY.md` («futuro installer» → P8-04);
  - nota di `TAURI_PROCESS_OWNERSHIP.md` (bridge implementato in P4);
  - nota di `MIGRATION_SCOPE_PARITY.md`;
  - lo stato in testa di ARCH («nessun gate è già PASS»), DET (firme IPC →
    G-MIG-2/4, anche nell'Addendum B), ADR-MIG-001, ADR-MIG-002 e ADR-MIG-003.

  La fotografia del 10/11 in `MIGRATION_BRIDGE.md` resta: è dichiarata
  storica.

**R2 (MINOR): il gate considerava documentazione qualunque Markdown.**
`apps/lintra-desktop/public/fonts/OFL.md` entra nel bundle (`main.tsx` lo
importa con `?raw`). Ora sono documentazione solo `docs/**.md`, i Markdown
della radice e i due README nominati (`apps/lintra-desktop/README.md`,
`spikes/tauri-runtime/README.md`), che nessun file di build referenzia.

## Review e chiusura

Round 1 su `1a0a5f2`: CHANGES_REQUESTED (R1 MAJOR, R2 MINOR), corretti in
`b324025` come descritto sopra. Round 2 **APPROVED** su `b324025`: R1 e R2
risolti, nessun nuovo rilievo. Codex ha rieseguito gate, inventario, casi
negativi (compreso `OFL.md`), `check_unified_plan.py` e `git diff --check`,
e ha riletto i testi contro codice e dossier. Suite Rust/Node e CI remota
NOT_RUN per il diff solo documentale.

## Metodo

Ogni modifica è una nota datata o una correzione puntuale. Il testo
ratificato resta leggibile: niente riscritture della storia, delle ratifiche
o delle sezioni legacy. Le sezioni Slint di ARCH §39D e DET Addendum B
restano come storia, con uno stato in testa. Nessun nuovo fatto senza un
dossier che lo provi.

Classi dell'inventario:
- `UPDATED in T-MIG-P9-05` (25): descrizione corrente corretta qui;
- `UPDATED in T-MIG-P9-04` (2): runbook e provenienza degli asset;
- `STATUS_AT_CLOSURE` (1): `UNIFIED_IMPLEMENTATION_STATUS.md`, che si aggiorna
  nel commit di chiusura dopo la review;
- `HISTORICAL` (14), `RECEIVED_SOURCE` (3), `CONTRACT_CONTEXT` (4),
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
  ADR-MIG-002: riga della vecchia GUI e nota sulle prove G-MIG-1/8. Gli
  stati in testa di ADR-MIG-001/002/003 citano i gate registrati (round 2).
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
  rifiuta qualsiasi file cambiato che non sia Markdown documentale (`docs/`,
  radice, i due README nominati), a parte il proprio script e JSON.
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
| `python3 docs/verification/unified-post-m9/T-MIG-P9-05-doc-gate.py 73905f9` (round 2) | PASS, exit 0: 52 documenti classificati, 28 file cambiati (dossier compreso), 0 problemi |
| Gate, casi negativi (file ripristinati dopo ciascuno) | round 1: nuovo documento non classificato, link nuovo rotto, link a `../ui/README.md`, modifica a `scripts/release.py` → exit 1. Round 2: riga aggiunta a `apps/lintra-desktop/public/fonts/OFL.md` → exit 1 (R2); di nuovo `scripts/release.py`, link rotto e documento non classificato → exit 1; riga aggiunta al README dell'app → exit 0 |
| Rilettura delle frasi corrette contro codice e dossier (R1) | fatta: `main.rs` (`config`/`webview`), `ipc.rs` e handler (operazioni), `exports.rs` (conferma shared), `budget.rs`, `main.tsx` (OFL nel bundle); consuntivi G-MIG-2..8, P7-08 (privacy WebView2), P8-02 (eccezioni), P9-01 (limite shared) |
| `python3 scripts/check_unified_plan.py` | PASS, exit 0 (round 2) |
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

## Correzione dopo l'ultrareview (30 dicembre 2026)

T-UR-228: il gate elencava solo la destinazione di una rinomina, quindi un input
di prodotto spostato fra i documenti passava inosservato. Ora controlla
entrambi i percorsi. Sul commit della task e sulla base `73905f9` l'esito e il
JSON sono identici: quel diff non contiene rinomine.
