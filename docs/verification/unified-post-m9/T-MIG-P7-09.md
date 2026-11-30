# T-MIG-P7-09 — Qualifica Full end-to-end Linux/Windows con fixture sintetiche

Data 30 novembre 2026. Stato: **IN_REVIEW** (non DONE), round 2. Round 1
(`559bbb9`, scorecard `dd74517`) **BLOCKED** da Codex: scorecard
`PENDING_WINDOWS`, qualifica Full Windows non eseguita
(`lintra-review-handoffs/T-MIG-P7-09-CODEX-REVIEW.md`). Prerequisiti
T-MIG-P7-03, T-MIG-P7-04, T-MIG-P7-05 e T-MIG-P6-10 DONE. Branch
`work/T-MIG-P7-09` da `integration` `e8b9943`, worktree
`/home/alberto/Desktop/LINTRA/lintra-p7-09`.

Fonti: prompt atomico `MIGRAZIONE_89/T-MIG-P7-09.md`; MIGRATION_PLAN v1.1,
riga P7-09 («Scorecard Full PASS con evidenze e SHA, oppure G-MIG-7
BLOCKED; nessun waiver implicito»); G-MIG-7 («qualifica Full end-to-end»);
MIGRATION_DECISIONS v1.1, DEC-MIG-07 (Full multi-tracciato obbligatorio
prima del cutover) e RSK-MIG-10 (test Full nativi sintetici, contratto g2);
`docs/migration/ipc-v1/FULL.md` e `full-cases.json`; dossier P5-01, P5-08,
P5-09, P5-10, P6-10 e G-MIG-6 (procedura VM). Il
`TASK_PROMPTS/T-MIG-P7-09.md` originale non è nel kit.

## Esito

**Scorecard Full PASS su Linux e Windows**, source SHA
**`1b004995591ecd982bb8ff09e90f1bf66d87f9fd`**, worktree pulito
([scorecard.json](T-MIG-P7-09-full/scorecard.json),
[log](T-MIG-P7-09-full/scorecard.log.gz)). Il commit che porta dossier ed
evidenze aggiunge solo documentazione.

| Sezione | Righe | Esito |
|---|---|---|
| Contratto Full (G-MIG-2), Linux | 18 | 18 PASS |
| Bridge desktop Full, Linux | 13 | 13 PASS |
| Nativo Linux (WebKitGTK) + XLSX = CLI | 12 + 1 | 13 PASS |
| Windows: sorgente = `git archive` di questo SHA | 1 | PASS |
| Windows: contratto Full (MSVC) | 18 | 18 PASS |
| Windows: bridge desktop Full (MSVC) | 13 | 13 PASS |
| Windows: sessione console non elevata | 1 | PASS |
| Windows: nativo WebView2 | 12 | 12 PASS |
| Windows: XLSX salvato dall'app = CLI | 1 | PASS |

Binari: prodotto Linux `2cd6f76e…`; `lintra-desktop.exe` MSVC `92828146…`
(non bit-riproducibile fra build, come in P5-01: la prova è legata a questo
hash); CLI di confronto `3e219786…` (versione `1b00499`).

## Preflight

- **Contenuto della scorecard.** Nessun documento canonico elenca le righe
  della «scorecard Full»: non ne invento. Contiene solo quello che le fonti
  ratificate già chiedono per Full: i 18 casi del contratto approvato in
  G-MIG-2, il bridge desktop Full (FULL.md), il percorso end-to-end nel
  binario di prodotto (G-MIG-7) e l'export uguale alla CLI. Gli stress
  300k/1M sono il gate di P7-08. Storico, approvazione e PERSIST non sono
  endpoint MIG (FULL.md).
- **Stato registrato superato.** `full-cases.json` riporta ancora
  `status: PUBLISHED_AWAITING_G_MIG_2_APPROVAL` e
  `native_Full_adapter: NOT_IMPLEMENTED`: G-MIG-2 è approvato e l'adapter
  Full nativo esiste (P4/P5). Il file di contratto ratificato non è stato
  modificato; la discrepanza è segnalata all'autore.
- **Evidenze Windows precedenti.** G-MIG-6 (`3b21cce`) ha catture Full
  Windows, ma il desktop è cambiato dopo (11 file fra sorgenti e manifest
  del desktop): non sono riusate.

## Cosa cambia

Nessun file di prodotto. Solo test, strumenti di prova ed evidenze.

- `apps/lintra-desktop/tests/full_scorecard.py` (nuovo): esegue le righe e
  scrive `scorecard.json` legato allo SHA (worktree pulito, altrimenti FAIL).
  - **Contratto:** ogni caso di `full-cases.json` per nome esatto del test
    Rust. Passa solo se quel test compare `ok`: cargo esce con 0 anche senza
    eseguire nulla (provato con un nome inesistente, che dà FAIL).
  - **Bridge:** 13 test desktop Full per nome.
  - **Nativo Linux:** scenari `full-`/`results-full-` di `native_capture.py`
    e `full_xlsx_oracle.py`.
  - **`--windows DIR`:** legge le evidenze della VM. Controlla che lo zip
    costruito sia `git archive` di questo SHA, poi le stesse righe (log
    MSVC dei 18 casi e del bridge), la ricevuta di `windows_capture.ps1`
    (sessione console, non elevata) e l'XLSX salvato su Windows contro la
    CLI. Senza `--windows` la riga Windows è PENDING, mai PASS. L'esito
    complessivo è PASS solo con Linux e Windows PASS.
  - `--windows-cases` stampa l'elenco dei casi per la VM, con le
    controparti Windows: una sola fonte per le due liste.
- `apps/lintra-desktop/tests/windows_full_build.ps1` (nuovo): la build nella
  VM. Esegue i gate MSVC di `desktop.yml` (fmt, test, clippy, build), clippy
  MSVC di `tests/cli_full.rs` e i 18 casi del contratto, scrivendo log,
  exit code e manifest.
- `apps/lintra-desktop/tests/windows_capture.ps1`: aggiunge su WebView2 gli
  stati Full già presenti su Linux, con gli stessi tasti: parametro bloccato,
  preparazione rifiutata, run non valida, monitor più avanti.
- `tests/cli_full.rs`: **controparte Windows del caso `native_path`.** Il
  test ratificato `native_non_utf8_parent_path_and_equals_are_preserved` è
  `#[cfg(unix)]`. Su Windows il caso non eseguiva nulla, e la scorecard lo ha
  segnalato al primo giro: `contract:native_path` FAIL, 0 test. Il nuovo
  `native_non_unicode_parent_path_and_equals_are_preserved`
  (`#[cfg(windows)]`) crea un genitore con un surrogato UTF-16 spaiato e `=`
  nel nome. Percorre lo split `cfg(windows)` di `--trace-input` e verifica
  che il path resti nativo. Su Linux non viene compilato.

## Prova Windows 11 (`Windows11-Lintra-Test`)

Procedura di P5-01, P5-08 e G-MIG-6:
- snapshot `LINTRA-P7-09-PRETEST-20261130` creato a VM spenta;
- account standard `lintra-agent`, toolchain 1.99.1 MSVC (pin di
  `rust-toolchain.toml`);
- `git archive` dello SHA (`85b15376…`), `dist` compilato su Linux dagli
  stessi sorgenti (`9d6cab10…`) e fixture di `windows_fixtures.py`
  (`632b8d48…`), con hash verificati dopo il trasferimento;
- autologon temporaneo con Sysinternals Autologon (firma Microsoft valida,
  SHA-256 `5d96bbc4…` come in P5-01, password casuale generata nella VM e
  mai stampata, nessuna password in chiaro in Winlogon);
- task pianificato Interactive/Limited
  ([launch-capture.ps1](T-MIG-P7-09-full/windows/launch-capture.ps1)).

Alla fine il task è stato rimosso, la VM spenta e riportata allo snapshot.

| Verifica | Esito |
|---|---|
| `cargo fmt -- --check` (desktop) | PASS (0) |
| `cargo test --locked --release … --features tauri/custom-protocol -j 2` (desktop) | PASS (0): 96 passed, 3 ignored, compresi i 13 test Full |
| `cargo clippy … --all-targets -- -D warnings` (desktop) / `cargo build …` | PASS (0) / PASS (0), `lintra-desktop.exe` `92828146…` |
| `cargo clippy --test cli_full -- -D warnings` (MSVC, controparte Windows) | PASS (0) |
| 18 casi del contratto Full (MSVC, uno per processo) | 18 PASS, compresa la controparte `native_path` |
| `windows_capture.ps1 … -Only full-,results-full-` (sessione 1, non elevata) | **PASS 14/14** (12 scenari Full + 2 basi) |
| `rf.xlsx` salvato dall'app su Windows contro `lintra validate-flow` | PASS (celle di Errori e Riepilogo) |

[Ricevuta](T-MIG-P7-09-full/windows/capture/receipt.json), 14 catture,
`rf.xlsx`, [manifest](T-MIG-P7-09-full/windows/manifest.json),
[exit code](T-MIG-P7-09-full/windows/exit-codes.txt) e log compressi in
[windows/](T-MIG-P7-09-full/windows/). Ho controllato il contenuto delle
catture principali:
- **completata:** «Nessuna violazione nei controlli eseguiti»;
- **non valida:** «Violazioni rilevate»;
- **annullata:** nessun report pubblicato;
- **preparazione rifiutata:** 1 di 2 file;
- **parametro bloccato:** «20x6» con il messaggio sul campo;
- **export:** «Report e riepilogo salvati in formato XLSX».

**Problemi d'ambiente incontrati.** Nessuno riguarda il prodotto. Tutte le
prove valide sono state ripetute da capo dopo la correzione.

1. **Primo giro (`bb11b9d`): tutti gli scenari «Owned window lost the
   foreground».** Una sonda nella sessione console ha mostrato il
   foreground occupato da una notifica di Windows («Nuova notifica»,
   ShellExperienceHost) dopo gli aggiornamenti in corso: `SetForegroundWindow`
   falliva. Ho disattivato i toast per `lintra-agent` e impostato la console
   classica (conhost) come terminale predefinito. Sono impostazioni solo
   della VM, annullate dallo snapshot. Dopo il riavvio la sonda ha dato il
   foreground alla finestra Lintra.
2. **«Lintra window not visible after 30 s».** Windows Update (TiWorker) e
   Defender occupavano circa il 75% delle 2 CPU. Le prove sono state avviate
   solo dopo due controlli consecutivi a carico nullo.
3. **Due tentativi sul SHA finale prima del PASS.** Il primo:
   `analisi-640x480` «Rendering did not become stable», e quindi nessuna base
   per `full-run-completed-640x480`. Il secondo: export «Native file dialog
   did not accept the file», con TiWorker di nuovo attivo. Le loro ricevute
   restano in
   [windows/attempts/](T-MIG-P7-09-full/windows/attempts/). Il terzo
   tentativo, a VM ferma, è quello valido; nella cartella delle fixture i
   file esportati dei tentativi precedenti erano stati rimossi.
4. Il primo giro su `bb11b9d` ha mostrato anche `contract:native_path` senza
   test su Windows: è il difetto di copertura corretto sopra, non un
   problema d'ambiente.

## Cosa NON è stato eseguito

- **CI remota** (`ci.yml`, `desktop.yml`) su questo SHA: NOT_RUN, perché il
  push richiede l'autorizzazione dell'autore.
  - Per il core vale la CI45981634381 su `3b21cce`, con input identici
    (dossier P7-07). L'unico cambio del core è il test `#[cfg(windows)]`, che
    è stato eseguito e lintato con MSVC nella VM.
  - I comandi Windows di `desktop.yml` (fmt, test, clippy, build) sono stati
    eseguiti nella VM. La CI ufficiale resta una prova distinta.
- Windows 200%, installer e WebView2 offline (G-MIG-8): fuori da P7-09.

## Test

| Comando | Esito |
|---|---|
| `full_scorecard.py --self-test` | PASS (0), compreso un log UTF-16 CRLF |
| `full_scorecard.py <lintra-desktop> <lintra> <out> --windows <evidenze VM>` su `1b00499` pulito | **PASS (0)**: Linux PASS, Windows PASS |
| Prova negativa: nome di test inesistente | FAIL, come atteso |
| `cargo test`/`clippy --test cli_full` su Linux | PASS (7 test; la controparte Windows è esclusa dal `cfg`) |
| Build desktop (`tauri/custom-protocol`) e CLI (`embedded-bundle`) Linux | PASS |
| VM: gate MSVC, 18 casi, cattura 14/14 | PASS (sopra) |
| CI remota | NOT_RUN (autorizzazione al push) |

## Rischi residui

- CI remota non eseguita su questo SHA (vedi sopra).
- Le catture native, Linux e Windows, sono verificate a vista sulle
  immagini principali. L'oracolo XLSX controlla il contenuto dell'export.
- Il banco Windows è sensibile al carico della VM (aggiornamenti, Defender),
  e servono due tentativi falliti documentati. Il prodotto non è stato
  modificato per farlo passare.
- Fixture sintetiche; nessun profilo regionale reale (DEC-MIG-09).

Prossima tecnicamente disponibile: T-MIG-P7-08, che richiede P7-01…P7-07 e
P7-09.
