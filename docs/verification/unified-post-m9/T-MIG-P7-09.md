# T-MIG-P7-09 — Qualifica Full end-to-end Linux/Windows con fixture sintetiche

> **Nota (T-UR-168 e T-UR-169, 27 dicembre 2026).** Lo strumento descritto qui riceveva per percorso i
> binari Linux e non confrontava il `dist` di Windows con la sorgente. Ora `full_scorecard.py <cartella>`
> costruisce da sé frontend, app e CLI dal checkout pulito, confronta file per file il `dist` compilato
> nella VM, ed esige sessione interattiva, immagini e workbook con i digest della ricevuta. La scorecard
> del 1° dicembre resta com'era: la sua ricevuta Windows supera i controlli nuovi su sessione, immagini e
> workbook, ma il manifest di allora non elenca i file del `dist`.

Data 1 dicembre 2026. Stato: **DONE**. Review Codex round 3 APPROVED su
`36d9ca4` (`lintra-review-handoffs/T-MIG-P7-09.review-3.md`), nessun nuovo
rilievo. Integrazione autorizzata dall'autore per fast-forward di
`integration`, senza push. CI remota non eseguita; G-MIG-7 NOT_VERIFIED
(chiuso da P7-08). Round 1
(`559bbb9`, scorecard `dd74517`) **BLOCKED** da Codex: scorecard
`PENDING_WINDOWS`, qualifica Full Windows non eseguita
(`lintra-review-handoffs/T-MIG-P7-09-CODEX-REVIEW.md`). Round 2 (`bacdc3d`,
scorecard su `1b00499`) **CHANGES_REQUESTED**: R2 e R3 MAJOR nel banco, R4
MINOR nel dossier (`lintra-review-handoffs/T-MIG-P7-09.review-2.md`); la
risposta è in [Rilievi del round 2](#rilievi-del-round-2). Prerequisiti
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
**`783473c8a5e3f5c4f23542cdfd17989f68867e11`**, worktree pulito
([scorecard.json](T-MIG-P7-09-full/scorecard.json),
[log](T-MIG-P7-09-full/scorecard.log.gz)). Il commit che porta dossier ed
evidenze aggiunge solo documentazione.

| Sezione | Righe | Esito |
|---|---|---|
| Contratto Full (G-MIG-2), Linux | 18 | 18 PASS |
| Bridge desktop Full, Linux | 13 | 13 PASS |
| Nativo Linux (WebKitGTK) + XLSX = CLI | 12 + 1 | 13 PASS |
| Windows: sorgente = `git archive` di questo SHA, in un root nuovo | 1 | PASS |
| Windows: exit code 0 di fmt, test, clippy, build desktop e clippy `cli_full` | 5 | 5 PASS |
| Windows: contratto Full (MSVC), exit code 0 e test `ok` | 18 | 18 PASS |
| Windows: bridge desktop Full (MSVC), exit code 0 e test `ok` | 13 | 13 PASS |
| Windows: exit code 0 della cattura | 1 | PASS |
| Windows: sessione console non elevata | 1 | PASS |
| Windows: catture dello stesso exe della build (manifest = ricevuta) | 1 | PASS |
| Windows: nativo WebView2 | 12 | 12 PASS |
| Windows: XLSX salvato dall'app = CLI | 1 | PASS |

Binari: prodotto Linux `2cd6f76e…` (identico al round 2: il prodotto non è
cambiato); `lintra-desktop.exe` MSVC `09219707…` (non bit-riproducibile fra
build, come in P5-01: la prova è legata a questo hash, che la scorecard ora
esige uguale in manifest e ricevuta); CLI di confronto `a280ecec…` (versione
`783473c`).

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
    costruito sia `git archive` di questo SHA e che il builder abbia usato
    un root nuovo (`fresh_root`). Esige `exit-codes.txt` chiuso da
    `BUILD_DONE` con exit code 0 per ogni passo, poi le stesse righe (log
    MSVC dei 18 casi e del bridge, ciascuno anche con il proprio exit code
    0), `capture-exit.txt` = 0, la ricevuta di `windows_capture.ps1`
    (sessione console, non elevata, `exe_sha256` uguale a quello del
    manifest) e l'XLSX salvato su Windows contro la CLI. Senza `--windows`
    la riga Windows è PENDING, mai PASS. L'esito complessivo è PASS solo con
    Linux e Windows PASS.
  - `--self-test` costruisce evidenze VM sintetiche: l'insieme completo
    passa, e ogni difetto riprodotto da Codex nel round 2 fa fallire la sua
    riga (dettaglio nei [rilievi del round 2](#rilievi-del-round-2)).
  - `--windows-cases` stampa l'elenco dei casi per la VM, con le
    controparti Windows: una sola fonte per le due liste.
- `apps/lintra-desktop/tests/windows_full_build.ps1` (nuovo): la build nella
  VM. Esegue i gate MSVC di `desktop.yml` (fmt, test, clippy, build), clippy
  MSVC di `tests/cli_full.rs` e i 18 casi del contratto, scrivendo log,
  exit code e manifest. Rifiuta un root che contiene già `src` o
  `evidence`; esegue comunque tutti i passi (i log servono alla diagnosi),
  ma con un exit code non nullo o assente chiude con `BUILD_FAILED` ed
  exit 1, mai `BUILD_DONE`.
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
- root `LintraQualification\P7-09` nuovo (VM appena ripristinata dallo
  snapshot: `src` ed `evidence` assenti prima del trasferimento);
- `git archive` dello SHA (`1eb11a4b…`), `dist` compilato su Linux dagli
  stessi sorgenti (`9f7492ee…`) e fixture di `windows_fixtures.py`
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
| `cargo clippy … --all-targets -- -D warnings` (desktop) / `cargo build …` | PASS (0) / PASS (0), `lintra-desktop.exe` `09219707…` |
| `cargo clippy --test cli_full -- -D warnings` (MSVC, controparte Windows) | PASS (0) |
| 18 casi del contratto Full (MSVC, uno per processo) | 18 PASS (exit 0), compresa la controparte `native_path` |
| Builder: esito complessivo | exit 0, `BUILD_DONE` |
| Builder rilanciato sullo stesso root (negativo di R2 sulla VM) | rifiutato, exit 1, `exit-codes.txt` non toccato ([output](T-MIG-P7-09-full/windows/builder-rerun-refused.txt)) |
| `windows_capture.ps1 … -Only full-,results-full-` (sessione 1, non elevata) | **PASS 14/14** (12 scenari Full + 2 basi), exit 0 |
| `rf.xlsx` salvato dall'app su Windows contro `lintra validate-flow` | PASS (celle di Errori e Riepilogo) |

[Ricevuta](T-MIG-P7-09-full/windows/capture/receipt.json), 14 catture,
`rf.xlsx`, [manifest](T-MIG-P7-09-full/windows/manifest.json),
[exit code della build](T-MIG-P7-09-full/windows/exit-codes.txt),
[exit code della cattura](T-MIG-P7-09-full/windows/capture-exit.txt) e log compressi in
[windows/](T-MIG-P7-09-full/windows/). Ho controllato il contenuto delle
catture principali:
- **completata:** «Nessuna violazione nei controlli eseguiti»;
- **non valida:** «Violazioni rilevate»;
- **annullata:** nessun report pubblicato;
- **preparazione rifiutata:** 1 di 2 file;
- **parametro bloccato:** «20x6» con il messaggio sul campo;
- **export:** «Report e riepilogo salvati in formato XLSX».

**Problemi d'ambiente del round 3.** Nessuno riguarda il prodotto.

1. **Scansione pianificata di Defender.** Dopo il riavvio per l'autologon,
   «Windows Defender Scheduled Scan» ha tenuto `MsMpEng` attivo per circa
   80 minuti. Le catture sono partite solo dopo due controlli consecutivi a
   carico nullo, senza fermare la scansione.
2. **Display spento: tentativo 1 fallito.** Il timeout del monitor della VM
   (300 s in CA) aveva spento lo schermo durante l'attesa: tutti i 14
   scenari «Rendering did not become stable» (fotogrammi uniformi), exit
   1. Il timeout del monitor è stato portato a 0 con `powercfg` (solo VM,
   annullato dallo snapshot) e il display risvegliato.
3. **Tentativo 2: PASS 14/14 ma exit code non registrato.**
   `windows_capture.ps1` esce con `exit 1` solo sul fallimento; sul
   successo `$LASTEXITCODE` restava `$null` e `capture-exit.txt` era vuoto,
   che la scorecard ora rifiuta. Il launcher della VM (non fa parte dello
   SHA qualificato) azzera `$LASTEXITCODE` prima della chiamata. Il
   tentativo 3, con lo stesso exe, è quello valido: PASS 14/14, exit 0.
   Prima di ogni tentativo i file esportati dal precedente sono stati
   rimossi dalle fixture. Le ricevute dei tentativi 1 e 2 sono in
   [windows/attempts/](T-MIG-P7-09-full/windows/attempts/).

**Problemi d'ambiente dei round precedenti** (su `bb11b9d` e `1b00499`, ora
superati; le loro evidenze restano nella storia Git, commit `bacdc3d`).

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
   sono nel commit `bacdc3d`. Il terzo
   tentativo, a VM ferma, era quello valido; nella cartella delle fixture i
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
| `full_scorecard.py --self-test` | PASS (0), compreso un log UTF-16 CRLF e i 12 negativi VM |
| Mutazioni del lettore (tolto ciascun controllo nuovo: exe, `fresh_root`, `BUILD_DONE`, exit del contratto, exit del bridge) | 5/5 rilevate da `--self-test` (exit ≠ 0) |
| `windows_evidence` sulle evidenze del round 2 (`1b00499`) | FAIL su `windows_built_this_sha` (nessun `fresh_root`) ed `exit:capture` (file assente): non riusabili, da cui la nuova prova |
| `full_scorecard.py <lintra-desktop> <lintra> <out> --windows <evidenze VM>` su `783473c` pulito | **PASS (0)**: Linux PASS, Windows PASS (53/53) |
| Prova negativa: nome di test inesistente | FAIL, come atteso |
| `cargo test`/`clippy --test cli_full` su Linux | PASS (7 test; la controparte Windows è esclusa dal `cfg`) |
| Build desktop (`tauri/custom-protocol`) e CLI (`embedded-bundle`) Linux | PASS |
| VM: gate MSVC, 18 casi, cattura 14/14 | PASS (sopra) |
| CI remota | NOT_RUN (autorizzazione al push) |

## Rilievi del round 2

| Rilievo | Esito | Risposta |
|---|---|---|
| R2 MAJOR: provenienza Windows non legata ad archivio, sorgenti e catture | Fondato, corretto | Il builder rifiuta un root con `src` o `evidence` ed estrae sempre lo zip di cui scrive l'hash; il manifest porta `fresh_root`. La scorecard esige `fresh_root` e `exe_sha256` del manifest (64 hex) uguale a quello della ricevuta di cattura. Negativi in `--self-test`: ricevuta di un altro binario, manifest senza exe, archivio di un altro SHA, root riusato. Il rifiuto del builder è stato provato anche sulla VM. |
| R3 MAJOR: exit code Windows esclusi dal verdetto | Fondato, corretto | Il builder chiude con `BUILD_FAILED` ed exit 1 su qualsiasi exit code non nullo o assente. La scorecard legge `exit-codes.txt` (serve `BUILD_DONE`): righe `exit:` per i 5 passi, e contratto e bridge richiedono anche il proprio exit code 0; la cattura richiede `capture-exit.txt` = 0. Negativi in `--self-test`: `desktop-build=101`, codice vuoto, `BUILD_FAILED`, file assente, `contract\native_path=101`, `bridge=101`, cattura 1 o assente. |
| R4 MINOR: `exit-codes.txt` citato ma non versionato | Fondato, corretto | `exit-codes.txt`, `capture-exit.txt`, l'output del rifiuto del builder e gli exit code dei tentativi sono aggiunti in modo esplicito (`git add -f`). La regola globale `*.txt` non cambia. |

La correzione cambia lo SHA, quindi la prova Windows del round 2 non vale
più per lo SHA nuovo (e non ha `fresh_root`). Non ho riusato evidenze: la
campagna Windows è stata ripetuta per intero su `783473c`, con il builder
corretto, partendo dallo snapshot.

## Rischi residui

- CI remota non eseguita su questo SHA (vedi sopra).
- Le catture native, Linux e Windows, sono verificate a vista sulle
  immagini principali. L'oracolo XLSX controlla il contenuto dell'export.
- Il banco Windows è sensibile all'ambiente della VM (aggiornamenti,
  Defender, spegnimento del display): nel round 3 c'è un tentativo fallito
  documentato e uno senza exit code. Il prodotto non è stato modificato per
  farlo passare.
- Fixture sintetiche; nessun profilo regionale reale (DEC-MIG-09).

Prossima tecnicamente disponibile: T-MIG-P7-08, che richiede P7-01…P7-07 e
P7-09.
