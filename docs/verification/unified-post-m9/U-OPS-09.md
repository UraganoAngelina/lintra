# U-OPS-09 — Contesto d'uso e autorizzazioni effettive

Data 14 dicembre 2026. Stato: **DONE**. Review Codex round 1 CHANGES_REQUESTED
su `2944867` (rilievi applicati, sezione «Round 2»), round 2 APPROVED su
`949e35e`; integrazione autorizzata dall'autore il 14 dicembre, fast-forward
di `integration`. G-REAL come da «Decisione verificabile». Branch `work/U-OPS-09` da `integration` `9d714b1` (chiusura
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
| `never_blocks_the_app` | Nessun sorgente di core, CLI, desktop Rust o React (232 file tracciati) nomina la checklist, G-REAL o i dati reali, in qualunque stile di nome (`REAL_DATA_CHECKLIST`, `real_data`, `realData`, «dati reali»). È una ricerca di nomi, non un'analisi semantica | Un sorgente React `if (!realDataChecklistSigned) return;`, senza commenti |

Esito: tutti e cinque PASS, tutte e cinque le mutazioni intercettate, exit 0.
L'oracolo ricalcola i fatti sul repository: va rieseguito se cambiano
l'inventario o la checklist.

## Decisione verificabile (G-REAL)

- **Con dati sintetici** (sviluppo, test, CI, demo, GUI, pacchetto): G-REAL
  non si applica e non blocca nulla. L'oracolo verifica che nessun sorgente
  dipenda dalla checklist.
- **Con dati reali**: G-REAL è soddisfatto per uno specifico insieme di dati,
  finalità e postazioni solo quando tutte le voci R-01…R-11 sono chiuse.
  Chiusa vuol dire autorizzata per quell'uso **e** con le condizioni poste
  dall'azienda verificate come attuate (per esempio cifratura del disco
  attiva, crash dump disattivati), con l'evidenza conservata fuori dal
  repository. Un diniego o una condizione non attuata lasciano la voce aperta
  e l'uso reale non consentito; una voce non applicabile va motivata
  dall'azienda. Nessuna checklist compilata esiste oggi; il progetto non ne
  attesta una.

Lo stato del gate nello stato unificato si decide alla chiusura, dopo la
review. La proposta distingue le due cose: «modello disponibile (PASS
documentale: checklist e oracolo); G-REAL non applicabile con dati sintetici;
per un uso reale specifico, soddisfatto solo con la checklist chiusa, mai
attestato dal progetto».

## Round 2

Rapporto `lintra-review-handoffs/U-OPS-09.review-1.md`, CHANGES_REQUESTED
su `2944867`. Tutti e tre i rilievi accolti.

| Rilievo | Correzione |
|---|---|
| R1 MAJOR: una condizione registrata ma non attuata poteva chiudere la voce | La checklist definisce la chiusura: risposta dell'azienda **e** verifica che le condizioni siano attuate dove si trattano i dati. Diniego o condizione non attuata lasciano la voce aperta; «non applicabile» va motivato dall'azienda. Evidenze di R-03, R-04 e R-09 con la verifica di attuazione; esito e decisione di questo dossier allineati |
| R2 MAJOR: «tutto resta sul PC» non è garantito | I fatti distinguono l'elaborazione locale senza rete propria dalle copie che l'operatore porta altrove: export su cartelle condivise dopo conferma, backup e archivi spostati, cartelle locali sincronizzate da altro software, che Lintra non rileva (`EXPORT_DESTINATIONS.md`, «Servizio comune»). Corretti R-03, R-06 (anche cartelle sincronizzate) e R-07 |
| R3 MINOR: la mutazione dell'oracolo era intercettata dal commento | Il pattern riconosce anche i nomi camelCase (`real[_-]?data`); la mutazione è `if (!realDataChecklistSigned) return;`, senza commento. Il controllo è descritto come ricerca di nomi. Verificati a parte anche `real_data_checklist_signed`, un rimando a `REAL_DATA_CHECKLIST.md` e un commento `G-REAL`, tutti rifiutati; nessun falso positivo sui 232 sorgenti |

Nessuna modifica al prodotto, come chiesto dalla review.

## Test e verifiche

| Verifica | Esito |
|---|---|
| `checklist_oracle.py` (round 2) | PASS, exit 0; 5/5 controlli, 5/5 mutazioni intercettate; 4/4 negativi aggiuntivi di `never_blocks` rifiutati |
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
