# U-OPS-09 — Contesto d'uso e autorizzazioni effettive

Data 14 dicembre 2026. Stato: **IMPLEMENTATA, in attesa della review Codex**
(non DONE). Branch `work/U-OPS-09` da `integration` `9d714b1` (chiusura
U-PERF-02), worktree `/home/alberto/Desktop/LINTRA/lintra-u-ops-09`. Gate
G-REAL.

Prerequisiti DONE: U-OPS-03, U-OPS-04, U-OPS-05, U-OPS-07, U-OPS-08
(`UNIFIED_IMPLEMENTATION_STATUS.md`). Nessuna implementazione precedente,
nemmeno parziale: nessun branch o commit U-OPS-09; G-REAL era citato soltanto
come gate da fare in INTERNAL_USE, ADR-MIG-004, PERSISTENCE_OPERATIONS,
U-OPS-01, T-MIG-P0-06, G-MIG-9 e G-CADUI3.

Fonti lette: prompt atomico `INTEGRAZIONE_39/U-OPS-09.md`; master plan §1
(D02, D03, D04, D05, D06, D08, D14), §2 (uso finale, file e dati), §7 (riga
G-REAL), §8 (GAP-01), §9 (riga U-OPS-09) e note sulle dipendenze; ratifica
del 10 novembre (D02, G-REAL); ADR-MIG-004; `docs/INTERNAL_USE.md`,
`LOCAL_DATA_INVENTORY.md`, `MANUAL_DATA_MANAGEMENT.md`,
`KEY_CUSTODY_RECOVERY.md`, `EXPORT_DESTINATIONS.md`,
`PERSISTENCE_OPERATIONS.md`; dossier U-OPS-01, U-OPS-03, U-OPS-06,
T-MIG-P0-06 e T-MIG-P7-08 (residui WebView2, WER e crash dump); codice del
preflight storico del desktop (`history/preflight.rs`).

## Cosa chiede la task

Acceptance del master plan: «Checklist aziendale applicabile se si
introducono dati personali; non blocca demo, GUI o gate tecnici senza
motivo». Vincoli dalle fonti:

- il progetto non attesta né presume autorizzazioni aziendali (D02,
  ADR-MIG-004, master §2 e note sulle dipendenze);
- niente programma o gate enterprise, niente server, login o cifratura nuova
  (D02, D03);
- dati sintetici sempre per test, CI e screenshot.

È una task di analisi: il prompt chiede in quel caso un oracolo e una
decisione verificabile, senza attribuirle un'implementazione che non c'è.

## Cosa è stato fatto

| File | Modifica |
|---|---|
| `docs/REAL_DATA_CHECKLIST.md` (nuovo) | Quando la checklist si applica (dati reali sì; sviluppo, test, demo, GUI e pacchetto con dati sintetici no); i fatti del software su cui poggia, con le fonti; 11 domande R-01…R-11 con l'evidenza da conservare; esito; tabella delle 18 superfici dell'inventario con le voci che le riguardano |
| `docs/INTERNAL_USE.md` | Collegamento alla checklist accanto alla frase su G-REAL |
| `docs/LOCAL_DATA_INVENTORY.md` | Collegamento alla checklist. Corretta la riga «Chiave comune», che diceva ancora che il desktop non usa la chiave: da U-CAD-03 il desktop la carica da un file scelto nel dialogo nativo aperto da Rust, con il solo Key ID dal renderer (`history/preflight.rs`, intestazione del modulo) |
| `U-OPS-09-evidence/checklist_oracle.py` (nuovo) e `checklist-oracle.json` | Oracolo e sua ricevuta |

Scelte:

- **Nessun controllo nell'app.** Una schermata o un blocco che chiedesse la
  checklist fermerebbe demo e prove con dati sintetici, contro l'acceptance,
  e simulerebbe un'attestazione che il software non può fare. La checklist
  resta un documento dell'operatore.
- **Le risposte stanno fuori dal repository.** Contengono riferimenti
  dell'organizzazione; nel repository c'è solo il modello.
- **Solo fatti del software come motivazione.** Ogni domanda dice perché conta
  in Lintra (per esempio: niente cifratura, niente cancellazione automatica,
  export senza redazione, residui dopo un crash). Nessuna norma o requisito
  legale viene affermato: decide l'azienda.

## Oracolo

`python3 docs/verification/unified-post-m9/U-OPS-09-evidence/checklist_oracle.py <out.json>`
dalla radice del repository. Ricevuta:
[checklist-oracle.json](U-OPS-09-evidence/checklist-oracle.json).

| Controllo | Cosa verifica | Mutazione che deve farlo fallire |
|---|---|---|
| `surfaces_covered` | Ogni superficie dell'inventario (18, escluso lo spool di Slint ritirato) è nella tabella della checklist, e ogni voce citata esiste | Una superficie nuova nell'inventario |
| `questions_complete` | Ogni domanda ha ID univoco `R-nn` e tutte e quattro le colonne, compresa l'evidenza da conservare | Evidenza vuota in R-01 |
| `links_resolve` | I collegamenti della checklist portano a file esistenti | Un collegamento a un file assente |
| `operator_docs_point_to_it` | INTERNAL_USE e l'inventario rimandano alla checklist | Rimando tolto da INTERNAL_USE |
| `never_blocks_the_app` | Nessun sorgente di core, CLI, desktop Rust o React (232 file tracciati) fa riferimento a checklist, G-REAL o dati reali | Un sorgente React che si ferma senza checklist |

Esito: tutti e cinque PASS, tutte e cinque le mutazioni intercettate, exit 0.
L'oracolo ricalcola i fatti sul repository: va rieseguito se cambiano
l'inventario o la checklist.

## Decisione verificabile (G-REAL)

- **Con dati sintetici** (sviluppo, test, CI, demo, GUI, pacchetto): G-REAL
  non si applica e non blocca nulla. L'oracolo verifica che nessun sorgente
  dipenda dalla checklist.
- **Con dati reali**: G-REAL è soddisfatto per uno specifico insieme di dati e
  finalità solo quando tutte le voci R-01…R-11 sono chiuse con l'evidenza
  aziendale, conservata fuori dal repository. Nessuna checklist compilata
  esiste oggi; il progetto non ne attesta una.

Lo stato del gate nello stato unificato si decide alla chiusura, dopo la
review: la proposta è «PASS documentale: modello e oracolo disponibili;
non applicabile con dati sintetici; con dati reali richiede la checklist
compilata».

## Test e verifiche

| Verifica | Esito |
|---|---|
| `checklist_oracle.py` | PASS, exit 0; 5/5 controlli, 5/5 mutazioni intercettate |
| `python3 scripts/check_unified_plan.py` | PASS, exit 0 |
| `python3 -m unittest discover -s scripts/tests` (passo `c-py-scripts` di `ci.yml`) | PASS |
| `git diff --check` | PASS |
| Suite Rust e Node, clippy, build, CI remota | NOT_RUN: nessun file di prodotto, test o workflow cambia; lo dimostra anche il controllo `never_blocks_the_app`. La CI di U-PERF-02 (`889b98c`) qualifica il codice, invariato |

## Limiti

- Le domande sono quelle che il software rende necessarie; l'azienda può
  averne altre. La checklist non sostituisce le sue regole.
- Le risposte, i riferimenti aziendali e l'uso effettivo di dati reali non
  sono verificabili dal repository, né da questa task.
- I residui elencati in R-09 (spool dopo un crash, WER e crash dump, file
  recenti del dialogo, swap) restano limiti del software, documentati e non
  risolti qui.
- L'export desktop su una cartella condivisa reale non è provato (limite di
  T-MIG-P9-01, invariato).
