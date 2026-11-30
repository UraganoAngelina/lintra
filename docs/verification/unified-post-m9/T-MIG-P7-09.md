# T-MIG-P7-09 — Qualifica Full end-to-end Linux/Windows con fixture sintetiche

Data 30 novembre 2026. Stato: **IN_REVIEW** (non DONE). Prerequisiti
T-MIG-P7-03, T-MIG-P7-04, T-MIG-P7-05 e T-MIG-P6-10 DONE. Branch
`work/T-MIG-P7-09` da `integration` `e8b9943`, worktree
`/home/alberto/Desktop/LINTRA/lintra-p7-09`.

Fonti:
- prompt atomico `MIGRAZIONE_89/T-MIG-P7-09.md`;
- MIGRATION_PLAN v1.1, riga P7-09: «Scorecard Full PASS con evidenze e SHA,
  oppure G-MIG-7 BLOCKED; nessun waiver implicito»;
- G-MIG-7: «qualifica Full end-to-end»;
- MIGRATION_DECISIONS v1.1, DEC-MIG-07 (Full multi-tracciato obbligatorio
  prima del cutover) e RSK-MIG-10 (test Full nativi sintetici, contratto g2);
- `docs/migration/ipc-v1/FULL.md` e `full-cases.json`;
- dossier P5-09, P5-10, P6-10 e G-MIG-6.

Il `TASK_PROMPTS/T-MIG-P7-09.md` originale non è nel kit.

## Preflight

- **Contenuto della scorecard.** Nessun documento canonico elenca le righe
  della «scorecard Full», quindi non ne invento. La scorecard raccoglie solo
  ciò che le fonti ratificate già chiedono per Full:
  - i 18 casi del contratto Full approvato in G-MIG-2 (`full-cases.json`);
  - il bridge desktop Full (FULL.md, «Ownership e ciclo di vita»);
  - il percorso end-to-end nel binario di prodotto (G-MIG-7), cioè selezione,
    parametri, preparazione, run, monitor, annullamento, risultati, dettaglio
    ed export;
  - l'uguaglianza dell'export Full con la CLI.
- **Esclusioni.** Gli stress 300k/1M sono il gate di P7-08. Storico,
  approvazione e PERSIST non sono endpoint MIG (FULL.md).
- **Stato registrato superato.** `full-cases.json` riporta ancora
  `status: PUBLISHED_AWAITING_G_MIG_2_APPROVAL` e
  `native_Full_adapter: NOT_IMPLEMENTED`. In realtà G-MIG-2 è approvato e
  l'adapter Full nativo esiste (P4/P5). Non modifico un file di contratto
  ratificato: segnalo la discrepanza all'autore.
- **Windows.** Per il blocco P7 la procedura del progetto prevede CI remota e
  VM Windows 11 una sola volta, al checkpoint (come G-MIG-5 e G-MIG-6).
  G-MIG-6 ha già catture Full su Windows (`3b21cce`: risultati, dettaglio
  con contesto, export XLSX = CLI). Da allora però il desktop è cambiato (11
  file fra sorgenti e manifest del desktop), quindi non le riuso per questo
  SHA.

## Cosa cambia

- `apps/lintra-desktop/tests/full_scorecard.py` (nuovo) esegue le righe e
  scrive `scorecard.json` legato allo SHA. Lo SHA deve avere il worktree
  pulito, altrimenti l'esito è FAIL.
  - **Contratto:** ogni caso di `full-cases.json` viene lanciato per nome
    esatto del test Rust. Passa solo se quel test compare come `ok`: cargo
    esce con 0 anche senza eseguire nulla, e una prova con un nome
    inesistente dà FAIL.
  - **Bridge:** 13 test desktop Full, ciascuno con il proprio nome.
  - **Nativo:** gli scenari `full-` e `results-full-` di `native_capture.py`
    sul binario di prodotto, poi `full_xlsx_oracle.py` (XLSX Full salvato
    dall'app uguale alla CLI, cella per cella).
  - **Windows:** sempre `PENDING`, mai PASS.
- Nessuna modifica a prodotto, contratti, golden, workflow o dipendenze.

## Scorecard su `dd74517`

[scorecard.json](T-MIG-P7-09-full/scorecard.json),
[log](T-MIG-P7-09-full/scorecard.log.gz). Esito: **Linux PASS, Windows
PENDING**, cioè `overall: PENDING_WINDOWS`. Binario di prodotto
`2cd6f76e…`, CLI `d2218f03…` (`--features embedded-bundle`, versione
`dd74517`).

| Sezione | Righe | Esito | Contenuto |
|---|---|---|---|
| Contratto Full (G-MIG-2) | 18 | 18 PASS | esiti validi e non validi cross-record; preflight del bundle; tipi dei parametri senza default; protezione di ogni input dalle collisioni; path nativi; ordine e audit a due passate; nessun doppio conteggio; Unknown → Partial; N/A distinto da Unknown e da violazione; reference una volta per run; cancel in ogni fase senza audit inventato; errori tecnici mai come esito completato; positivo noto conservato con indice parziale; copertura coerente; conteggi solo dopo l'ack del sink; budget soft; export Partial |
| Bridge desktop Full | 13 | 13 PASS | preparazione con tutti gli input e mai degradata a LocalOnly; run una sola volta, uguale al servizio diretto; worker uguale al servizio (summary e JSONL canonico); cancel in ogni passata via IPC senza pubblicazione; bundle troncato → Partial senza report; progresso limitato per tracciato e passata; spool rilasciati per run superate, chiuse e fallite; cancel di una run più recente che conserva il report precedente; export canonico e protezione degli input; golden SIOC Full e dettaglio cross-trace uguali allo spool |
| Nativo Linux (WebKitGTK, Hyprland) | 12 + 1 | 13 PASS | selezione Full a 1366×768 e 640×480; parametro bloccato; preparazione rifiutata (1 file su 2); run completata senza violazioni; run non valida; monitor in PASS1 e più avanti; run annullata senza report; risultati Full; dettaglio con contesto S/T; export Full; XLSX salvato dall'app uguale alla CLI |
| Windows 11 / MSVC / WebView2 | 1 | PENDING | checkpoint P7 |

Nel banco nativo una cattura passa se cambia i pixel rispetto alla base
della stessa dimensione. Ho controllato il contenuto delle catture
principali, con dieci immagini in
[native/](T-MIG-P7-09-full/native/) e la
[ricevuta](T-MIG-P7-09-full/native/receipt.json):

- **completata:** «Nessuna violazione nei controlli eseguiti», tracciati S
  e T;
- **non valida:** «Violazioni rilevate»;
- **annullata:** «Analisi annullata», nessun report pubblicato, Risultati
  «Nessun report», ultima fase dichiarata dal servizio;
- **preparazione rifiutata:** messaggio del servizio, 1 di 2 file;
- **dettaglio:** `E_CROSS_FIELD` con il contesto `S · DATA` e `T · DATA`.

Il contenuto delle righe resta quello dei componenti e di Rust: questa task
non lo cambia.

## Esito rispetto all'acceptance

Scorecard Full **PASS su Linux** con evidenze e SHA (`dd74517`). La parte
Windows è **PENDING**, senza waiver. Finché non viene eseguita al checkpoint
P7 (CI remota e VM Windows 11, su autorizzazione dell'autore), G-MIG-7 non
può essere approvato per Full. Se al checkpoint Windows non è disponibile,
G-MIG-7 va dichiarato BLOCKED, come prescrive la riga P7-09.

## Test

| Comando | Esito |
|---|---|
| `python3 tests/full_scorecard.py --self-test` | PASS (0) |
| `python3 tests/full_scorecard.py <lintra-desktop> <lintra> <out>` su `dd74517` pulito | PASS Linux (0): 18 + 13 + 13 righe; Windows PENDING |
| Prova negativa: caso con nome di test inesistente | FAIL, come atteso (cargo esce con 0) |
| `cargo build` desktop (`--features tauri/custom-protocol`) e CLI (`--features embedded-bundle`) | PASS |
| Windows 11 / WebView2, CI remota | NOT_RUN (checkpoint P7) |

La suite completa del workspace non è stata rieseguita qui. P7-07 l'ha
eseguita su `c223a98` (core identico) e questa task non tocca il codice.

## Rischi residui

- Windows mancante per questo SHA: è la condizione che tiene aperto G-MIG-7
  per Full.
- La verifica semantica delle catture native è visiva sulle immagini
  principali. Il banco controlla l'avanzamento e i pixel; l'oracolo XLSX
  controlla il contenuto dell'export.
- I casi del contratto usano fixture sintetiche; nessun profilo regionale
  reale (DEC-MIG-09).
- Una sola macchina Linux.

Prossima tecnicamente disponibile: T-MIG-P7-08, che richiede P7-01…P7-07 e
P7-09.
