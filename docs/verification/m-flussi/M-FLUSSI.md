# M-FLUSSI: dossier della milestone e tracciabilità

Requisiti: [REQUISITI.md](REQUISITI.md), il testo originale con le decisioni
dell'autore da D-01 a D-14. Il piano è quello dell'autore in
`/home/alberto/Desktop/LINTRA/PIANO_FINALE` (fuori dal repository), con tre
blocchi:
- M-FLUSSI-02, che assorbe l'ex 03;
- M-FLUSSI-04;
- M-FLUSSI-05, che assorbe l'ex 06.

L'inventario F0 è [INVENTORY.md](INVENTORY.md), M-FLUSSI-01, review Codex
APPROVED su `d9dc355`.

Stato della milestone: **conclusa** il 17/12/2026: i tre blocchi del piano
(02, 04, 05) sono DONE e integrati, con i limiti dichiarati nella matrice
(R1.11 LACUNA MOCKUP, R2.1 ASSUNTO, R2.2 NON VERIFICATO sul candidato finale
per l'estrazione degli ZIP, R2.7 riverifica manuale consigliata, R4.4 N.A. per
CAD). R2.2 era segnato PASS fino alla T-UR-193 (29/12/2026). Nessuna versione, tag o release: G-REL 0.2.0 resta
rimandato. M-FLUSSI-01 e M-FLUSSI-02 **DONE**:
review Codex round 3 APPROVED su `3eef6cb` per M-FLUSSI-02, integrate il
16/12/2026 con il fast-forward di `integration` a `3eef6cb`, autorizzato
dall'autore, senza push. M-FLUSSI-04 **DONE**: review Codex round 1 APPROVED
su `2de97fd`, nessun rilievo, integrata il 16/12/2026 con il fast-forward di
`integration` a `2de97fd`, autorizzato dall'autore, senza push. M-FLUSSI-05
**DONE**: review Codex round 3 APPROVED sul candidato `a0c7705`, dopo i round
1 (`ab9ab70`) e 2 (`daafd59`) CHANGES_REQUESTED; integrata il 17/12/2026 con
il fast-forward di `integration` a `f85fc32`, autorizzato dall'autore, senza
push (sezione «Review di M-FLUSSI-05»). I rilievi fuori scope registrati nel
blocco 05 passano al seguito chiesto dall'autore il 17/12. M-FLUSSI-07
**DONE**: i sette rilievi aperti, review Codex round 1 APPROVED sul candidato
`d53dcfe` (dossier `ae301bf`), nessun rilievo; integrata il 18/12/2026 con il
fast-forward di `integration` a `ae301bf`, autorizzato dall'autore, senza
push di `integration` (sezione «M-FLUSSI-07»).

M-FLUSSI-05: D-20 (campi di R3.1) e D-21 (Full di CAD dalla CLI) in
[REQUISITI.md](REQUISITI.md). D-21 tocca il core: `validate_text`, usato
solo dalla CLI, passa al percorso snapshot quando il profilo è rifiutato
dal percorso audit-only ma accettato come snapshot (CAD); con `--review` la
CLI rifiuta prima di leggere gli input. Un Full di CAD valido esce con 0,
pubblica i report con `new_commit: false` e lascia l'archivio identico byte
per byte, così come uno con errori, uno parziale e uno con `--review`
(`history_preview_runs_the_full_of_cad_and_never_writes_the_archive`). Il comportamento dei profili già
audit-only non cambia (`tests/sioc_persistence.rs` invariato e verde). Il
rilievo minore del blocco 04 (CLI senza `embedded-bundle` e
`--confirm-existing`) resta aperto: tocca l'importer, fuori dallo scope di 05.

CI remota di M-FLUSSI-05 (17/12/2026). La prima CI su `b4e581b` era rossa su
Windows, in due punti, entrambi corretti sul branch. La CI su `ab9ab70` è
verde: `ci.yml` 50010614342, `desktop.yml` con installer 50010619112
(`evidence/mf05/ci-remote-ab9ab70.out`, `ci-remote-failures-before-fix.out`).

- `96a729b`: M-FLUSSI-02 (`0f43014`) ha spostato gli asset sintetici di test da
  `bundles/embedded/` (`-text`) a `bundles/synthetic/`, che è ricaduta in
  `text=auto`. Al checkout Windows `core.autocrlf` porta i JSON a CRLF, gli
  SHA del `MANIFEST.json` non coincidono più e 108 test falliscono con
  `Integrity` (2 core in `bundle_cli`, 106 dell'adapter). Correzione:
  `bundles/synthetic/** -text` in `.gitattributes`, cioè lo stesso attributo
  che quei file avevano prima dello spostamento. Riproduzione con
  `core.autocrlf=true` in `evidence/mf05/crlf-synthetic-bundle.out`: prima
  `5e44ee4e…` con 8 righe CR, dopo `bffd9fce…` uguale al blob di Git. È un
  difetto di 02 che la CI Windows ha mostrato solo ora, perché 01, 02 e 04 non
  avevano avuto una CI remota.
- `ab9ab70`: il test nuovo `history_preview_runs_the_full_of_cad_and_never_writes_the_archive`
  creava la cartella della chiave con `fs::create_dir` e la restringeva solo
  su Unix. Su Windows la CLI rifiutava la chiave (`persistence key file access
  boundary is unsafe`). Ora la cartella nasce con
  `PrivateDirectory::provision`, il confine riservato al proprietario che il
  core verifica su entrambi gli OS. Il codice di prodotto non cambia.

Windows 11 (VM `Windows11-Lintra-Test`, 17/12/2026), banco in
`evidence/mf05/win11/`. Gli script sono quelli di U-REL-02 (`vmrun.py`,
autologon Sysinternals firmato, task Interactive e Limited, regola offline),
con i probe canonici `windows_installer_probe.ps1` (P804-15) ed
`extracted_smoke.ps1` (P807-04).

- La VM è ripartita dallo snapshot `LINTRA-M-FLUSSI-05-PRETEST-20261216`,
  creato a VM spenta. Lo stato successivo non otteneva rete (nessun lease
  DHCP, nessuna risposta ARP) ed era conservato nello snapshot
  `LINTRA-M-FLUSSI-05-PRETEST-20261217`, non usato per le prove e poi
  cancellato il 17/12 su richiesta dell'autore.
- Alla fine la VM è stata riportata allo snapshot del 16/12 e spenta.
  `restore-check` è pulito: niente Lintra, banco, regola, task, autologon,
  `lintra-test2` né dati.
- Un primo `restore-check`, partito per errore prima del revert, è stato
  sovrascritto dall'esecuzione valida.

Percorso provato da P804-15: si installa la 0.2.0 rilasciata (`1cb9f407…`,
eseguibile `54e922c1…`, quella data agli operatori), si aggiorna al build di
`ab9ab70` (`250c70b2…`, eseguibile `beb54690…` = ricevuta, stessa versione
0.2.0), poi si disinstalla e si reinstalla il build di `ab9ab70`.

- Ogni passo dei due account è PASS al primo tentativo: sessione console
  non elevata, finestra visibile chiusa con exit 0, `LINTRA_DESKTOP_READY`,
  profilo WebView2 in `%LOCALAPPDATA%\Lintra\webview`, Program Files
  invariato e non scrivibile, dati dell'altro account negati 3/3.
- I dati dei due account sono identici da `s2` a `s7`.
- Nota sul banco: in `state-*.json`, `program_files` mostra `intra-desktop.exe`
  e `ninstall.exe`. È un `Substring(25)` ereditato dal template di U-REL-02,
  mentre il prefisso `C:\Program Files\Lintra\` è lungo 24 caratteri. I file
  sono `lintra-desktop.exe` e `uninstall.exe`; l'hash dell'eseguibile è
  stampato a parte.
- Nelle catture `*-desktop.png` la console PowerShell del task copre in
  parte la finestra di Lintra. Windows non concede il primo piano a un
  processo in background. Dietro si leggono «Lintra / Analisi» e
  «v0.2.0 · ambiente locale». La prova è la finestra visibile più lo smoke,
  non la cattura.

M-FLUSSI-04: il 16/12/2026, per una finestra autorizzata dall'autore, Codex
ha scritto la prima implementazione (importer strutturale, CLI, IPC, GUI,
test e prove su SIOC e CAD) senza committarla. Claude l'ha riportata sul
branch `work/M-FLUSSI-04` senza modifiche, l'ha rivista e ha aggiunto le
prove R4.3 (GUI = libreria = CLI) e R4.6 (stesso errore della CLI, nessuno
schema scritto). La review resta di Codex, come da protocollo. LANE-3
(D-01): l'autore ha approvato il 16/12/2026 il diff dell'importer
(`src/schema/importer/{structural,publication}.rs`, `importer.rs`) per la
review di Codex.

Review di M-FLUSSI-04: round 1 APPROVED su `2de97fd`. Codex dichiara un
limite di indipendenza: la prima implementazione è sua. L'autore ha chiesto a
Claude una revisione del solo codice scritto da Codex prima di integrare:
nessun difetto bloccante; un rilievo minore aperto per M-FLUSSI-05 (la CLI di
default, senza `embedded-bundle`, non vede le versioni incorporate e quindi
non chiede `--confirm-existing` per SIOC e CAD; nessuna sostituzione e byte
identici, comportamento descritto nel README).

Round 1 della review di M-FLUSSI-05 (17/12/2026). Codex ha chiesto
modifiche su `ab9ab70` (R1-01 BLOCKER, R1-02 e R1-03 MAJOR). Correzioni nel
commit `daafd59`, prove Windows 11 sugli installer della CI di quello SHA.

- **R1-02.** `write_csv` della CLI rifaceva il replay del JSONL con il token
  di cancellazione ancora attivo. Il replay però parte dopo `RunCompleted`,
  che fissa l'esito (T-P8-05), e un SIGINT arrivato in quel momento faceva
  passare un run con violazioni da exit 2 a exit 1 («report export was
  cancelled»). Ora il replay riceve un token che nessuno cancella, come già
  il writer XLSX e il percorso storico. Gli errori veri di I/O e di
  integrità del replay fanno ancora fallire il comando. Regressione
  `report_exports::sigint_during_the_csv_keeps_the_completed_outcome`
  (Linux): 100.000 record CAD/A con data non valida, SIGINT appena
  `errors.csv.part` supera 8 KiB; attesi `run_completed`, nessun
  `cancelled`, exit 2, CSV di 100.001 righe, `total_errors` 100.000, nessun
  `.part`. Sul codice di `b5c128b` il test fallisce con «command failed:
  report export was cancelled» (exit 101); con la correzione
  `report_exports` passa 5/5 (`evidence/mf05/r1-02-regression.out`). In CI
  il test è `ok` nel job Linux (`t3-linux-sigint-daafd59.out`).
- **R1-03.** `gui_and_cli_exports_are_equivalent` non ha più `#[ignore]`
  (D2). Se `LINTRA_CLI_BIN` manca, il test compila da sé la CLI `lintra`
  con `embedded-bundle` dal workspace del repository, in una cartella target
  propria che resta fra un run e l'altro. Gira quindi in ogni `cargo test`
  del desktop e nella CI: `ok` nel job Windows di `desktop.yml` in entrambi i
  tentativi (`ci-remote-daafd59.out`) e in locale (`gate-desk-test-r1.out`).
- **CI su `daafd59`.** `ci.yml` 50027752731: 5 job verdi. `desktop.yml`
  50027759441 con `installer: true`: al primo tentativo il job Windows ha
  fallito il gate di riproducibilità. L'eseguibile distribuito
  (`3f1b1535…`) differiva dalla ricompilazione pulita a partire da 0x80, cioè
  nel Rich header PE, con la stessa lunghezza. Rilanciato il solo job
  fallito, il secondo tentativo è verde su tutti e tre i job: l'eseguibile
  è `3ff011ab…`, uguale byte per byte a quello di `ab9ab70`, come quello
  Linux (`bc5d116a…`). La causa del primo tentativo non è determinata. Nelle
  ultime 60 run di `desktop.yml` non compare un caso simile. Il delta di
  `daafd59` non tocca il codice del desktop (CLI e due test). Gli artefatti
  scaricati sono quelli del secondo tentativo.
- Il delta di `daafd59` tocca `src/cli`, che appartiene al binario `lintra`
  e non alla libreria usata dal desktop, e due test. Gli eseguibili desktop
  della CI sono identici a quelli di `ab9ab70`. Per questo non ho ripetuto
  P804-01…03 (npm, frontend invariato), P804-07…12, P807-01…03 né la P807-04
  della VM. Ho invece rieseguito i gate del desktop P804-04…06
  (`gate-desk-*-r1.out`) e la P804-15, sugli installer nuovi.

Round 2 della review di M-FLUSSI-05 (17/12/2026). Codex ha chiuso R1-01,
R1-02 e R1-03 e ha chiesto modifiche su `daafd59` per un rilievo nuovo,
**R2-01** (MAJOR), emerso dalla cattura finale del banco Windows. Correzione
nel commit `a0c7705`, prove Windows 11 sugli installer della CI di quello
SHA.

- **R2-01.** In Storico, «Ripristina un backup», «Scegli un altro archivio»,
  «Crea l'archivio» e una nuova chiave fanno lasciare a Rust l'archivio
  attivo del flusso (`active = None`), e le letture usano il riferimento
  nuovo. Il frontend però conservava `flowArchive` e continuava a scrivere
  «Archivio storico attivo: storico-cad (predefinito del flusso)». Ora
  `archiveAnswer` (`History.tsx`) azzera `flowArchive` e
  `archiveInUseText` (`historical.ts`) nomina l'archivio del flusso solo se
  Rust tiene proprio quell'archivio (stesso `archive_ref`). Altrimenti
  scrive «Archivio storico in uso: «<cartella>» (da «Chiave e archivio»)»
  per un archivio ripristinato o creato, con il nome legato al suo
  riferimento; «quello scelto in «Chiave e archivio»» per un archivio scelto
  nel dialogo, di cui il frontend non conosce il nome; «Nessun archivio
  storico in uso» se Rust non ne tiene nessuno. Rust, IPC e formato dei
  backup non cambiano.
- **Regressione** `flussi.test.mjs` «after a restore Storico names and reads
  the same archive…»: esegue il vero `useHistory` (React sostituito da
  `tests/hooks.mjs`, IPC reale con `mockIPC`) con riferimenti distinti per
  archivio del flusso, ripristinato, scelto e creato. Ripristino → lettura:
  la richiesta `history_read_snapshots` porta il riferimento ripristinato e
  la vista nomina la cartella ripristinata; poi scelta, creazione e nuova
  chiave. Sul codice di `daafd59` il test fallisce proprio sull'etichetta
  dopo il ripristino, che dice ancora «storico-cad (predefinito del
  flusso)» (`evidence/mf05/r2-01-regression-before.out`). Durante la
  scrittura ho corretto due errori del test stesso, non delle attese: il Key
  ID vuoto faceva rifiutare la scelta della chiave prima dell'IPC, e
  un'asserzione cercava `nuovo-cad` in tutta la pagina, dove resta come
  valore digitato nel campo «Nuovo archivio».
- **Gate locali sull'albero di `a0c7705`.** npm lint, test 273/273 e build
  exit 0; desktop fmt e clippy exit 0, test 178 passati, 0 falliti, 8
  ignorati, parità `ok`, nessun `panicked at` (`gate-*-r2.out`). Il core
  Rust non cambia rispetto a `daafd59`: i gate core del round 1 restano
  validi.
- **CI su `a0c7705`** (`ci-remote-a0c7705.out`). `ci.yml` 50064053050: 5 job
  verdi. `desktop.yml` 50064060421 con `installer: true`, tre tentativi:
  - tentativo 1: Linux rosso per
    `results::detail::tests::selection_is_pinned_across_eviction_and_dropped_by_a_new_query`
    (`StaleContext` invece di `InvalidState`,
    `ci-desktop-a0c7705-attempt1-failed.log`). Il test legge
    `building["state"]` e poi fa una seconda richiesta: se nel frattempo il
    worker ha finito, l'errore atteso cambia. È una corsa del test, in un
    file che il round non tocca; nei tentativi 2 e 3 è `ok`. Windows rosso
    al gate di riproducibilità, differenza a 0x80 come nel primo tentativo
    di `daafd59`;
  - tentativo 2: Linux verde, Windows di nuovo rosso a 0x80;
  - tentativo 3, dopo aver cancellato con l'approvazione dell'autore la
    cache Rust del job Windows di questo branch (`gh cache delete
    12286513680`): tre job verdi, ricompilazione pulita identica
    (`334baa32…`).
  Sui sei job Windows consultati (`ab9ab70`, `daafd59` ×2, `a0c7705` ×3),
  stesso provisioner 20261207.648: senza cache 2 verdi su 2, con la cache
  ripristinata 1 verde su 4. La cache è l'indizio più forte ma la causa non
  è determinata.
- Il delta di `a0c7705` cambia il frontend, quindi l'eseguibile e gli
  installer. Ho ripetuto per intero la qualifica Windows 11 sugli installer
  nuovi (paragrafo «Windows 11, round 2») e R2.4, R2.5, R2.6 sull'eseguibile
  installato. Non ho ripetuto P804-07…12, P807-01…04: il round non tocca
  packaging, estrazione o build release. T-UR-193: il motivo spiega la
  scelta ma non vale come prova; per R2.2 quei controlli su `a0c7705` sono
  NOT_RUN in locale e in VM (riga R2.2 della matrice).
- **Evidenze del round 1 completate.** `win11-r1/SHA256SUMS` elencava 19
  file che `.gitignore` (`*.log`, `*.txt`) aveva lasciato fuori dal commit:
  i 7 log degli stage e le 12 uscite `*-stdout.txt`/`*-stderr.txt` della sonda.
  Il manifest passava solo nel worktree dello sviluppatore. Ora quei file
  sono aggiunti con `git add -f`, come gli altri log di
  `docs/verification`, e da un checkout dell'indice `win11-r1` e
  `win11-r2` verificano 109/109 e 85/85 voci. `win11-r1/fixtures/SHA256SUMS`
  elenca anche gli 11 input presi da `tests/fixtures/`, non duplicati.

> **Nota (T-UR-207, T-UR-208 e T-UR-209, 29 dicembre 2026).** I runner `run-r1.sh`, `run-r2.sh` e
> `run-07.sh` nelle cartelle delle evidenze sono stati corretti dopo le campagne e non sono stati
> rieseguiti sulla VM. Le versioni che hanno prodotto gli esiti di questo dossier sono quelle del commit
> `450d931`, con SHA-256 `d2086b5f…`, `ce002928…` e `2f022c4d…`. Nei tre `SHA256SUMS` è cambiata solo la
> riga del runner; log, ricevute e uscite sono quelli di allora. Ora i runner si fermano se manca la
> cartella del banco o se ci sono raccolte di un tentativo precedente, ed escono con zero solo se le
> prove sono state raccolte. `run-07.sh` ripristina la VM anche quando la prova fallisce e riporta
> a parte prova, raccolta, ripristino e spegnimento. Nel giro del 18 dicembre il controllo dello
> spegnimento non poteva riuscire, perché cercava «shut off» e `virsh` rispondeva «terminato»: il log
> mostra comunque la VM spenta, e `restore-check.json` non trova residui.
>
> **Banco degli stage (T-UR-210 e T-UR-137, 29 dicembre 2026).** Anche `stage.ps1` (`38297c94…`) e i due
> `flows.js` (round 1 `4283760f…`, round 2 `da93363b…`) sono stati corretti dopo le campagne; tra parentesi i
> digest delle versioni eseguite. `stage.ps1` accettava come isolamento qualsiasi errore diverso da «allowed».
> Nei due round lo stage `first` di `lintra-agent` ha registrato `ItemNotFoundException`, perché l'altro
> profilo non c'era ancora: non prova l'isolamento. Lo provano `reopen-update` e `reopen-reinstall` di
> `lintra-agent` e `other` di `lintra-test2`, tutti con `denied`. `flows.js` non confrontava l'esito delle otto
> LocalOnly con quello atteso; gli esiti registrati nei due `result.json` sono comunque quelli di R1.4, mentre
> Risultati era stato aperto una volta sola, senza controllarne i valori.

Windows 11, round 1 (R1-01), 17/12/2026, banco in
`evidence/mf05/win11-r1/`. Installer di `desktop.yml` 50027759441 (ricevuta
in `win11-r1/installer-receipt.json`, `source_sha` `daafd59`):
`Lintra_0.2.0_x64-setup.exe` `73a28b83…`, che installa `f4769ecd…`, e
`Lintra_0.2.1-rc.1_x64-setup.exe` `48322d25…`, che installa `96ddcec8…`.
Dallo snapshot `LINTRA-M-FLUSSI-05-PRETEST-20261216` lo script
`admin/run-r1.sh` ha guidato tutta la sequenza, un passo dopo l'altro e
senza interventi manuali.

1. Preparazione: rete bloccata in uscita, due account standard, autologon e
   task Interactive e Limited. In ogni fotografia `1.1.1.1:443` e
   `8.8.8.8:443` restano irraggiungibili.
2. Installazione pulita del candidato 0.2.0. HKLM 0.2.0, Program Files con
   `lintra-desktop.exe` (`f4769ecd…` = ricevuta) e `uninstall.exe`, nessun
   servizio (`state-s0.json`).
3. `lintra-agent`, stage funzionale `first` nella sessione console, senza
   `LINTRA_SCHEMA_DIR` né `LINTRA_REFERENCE_DATA_DIR`. `stage.ps1` avvia
   l'app installata, `flows.js` la guida dalla pagina (porta DevTools di
   WebView2 aperta solo per quel processo, su loopback) e i dialoghi nativi
   ricevono risposta con messaggi Win32. Esiti, dalla pagina
   (`out/lintra-agent-func-first/result.json`):
   - «Informazioni» 0.2.0; catalogo senza bundle esterno: CAD, SIOC;
   - LocalOnly dei tracciati CAD A, B1, B2, C, D e SIOC 1, 2, 3: SIOC 1
     «Nessuna violazione nei controlli eseguiti», gli altri «Controlli
     incompleti», come R1.4;
   - chiave caricata dal dialogo; archivi `storico-sioc` e `storico-cad`
     creati;
   - Full di SIOC (gennaio 2026, organizzazione 1) e di CAD (ULSS 501, primo
     trimestre 2026, cinque tracciati): «Nessuna violazione nei controlli
     eseguiti / Storico aggiornato: revisione 1» per entrambi;
   - «Importa XLSX» di `regionale.xlsx` come ESEMPIO
     `2026-03.struttura.1`, subito nell'elenco. LocalOnly di `valid.txt`:
     «Nessuna violazione»; `invalid.txt` (29/02/2023): «Violazioni
     rilevate»;
   - report salvati in XLSX e in CSV dal dialogo di sistema;
   - Storico: revisione 1 di SIOC e di CAD con l'ID di invio della run
     Full, record CAD 501/000000000001 nella revisione 1, backup verificato
     e ripristino verificato dal prodotto («1 namespace, 1 revisioni, 10
     record, 1 fatti. È l'archivio in uso»).
   Dopo il ripristino il banco rilegge lo storico e trova la revisione 1. I
   due archivi hanno lo stesso contenuto, quindi quella lettura non dice
   quale dei due sia stato letto: la prova del ripristino è il messaggio di
   verifica del prodotto.
4. `lintra-test2`: stage `other`, cioè catalogo CAD e SIOC senza ESEMPIO
   (lo schema importato resta nell'account che lo ha importato), listing dei
   dati di `lintra-agent` negato. Poi P804-15 `install`.
5. Aggiornamento al candidato 0.2.1-rc.1: HKLM 0.2.1-rc.1, eseguibile
   `96ddcec8…` = ricevuta. `lintra-agent`, stage `reopen-update`:
   - catalogo CAD, ESEMPIO, SIOC;
   - LocalOnly ESEMPIO `valid.txt` «Nessuna violazione»;
   - chiave ricordata;
   - revisione 1 di SIOC e di CAD con gli stessi ID di invio;
   - record trovato.
   «Informazioni» mostra 0.2.0 perché legge `CARGO_PKG_VERSION`: l'installer
   di prova cambia solo la versione NSIS e PE. `lintra-test2`: P804-15
   `update`.
6. Disinstallazione (eseguibile, cartella e HKLM rimossi), poi
   reinstallazione del candidato 0.2.0 (`f4769ecd…`). `lintra-agent`, stage
   `reopen-reinstall`, con gli stessi esiti del punto 5. `lintra-test2`:
   P804-15 `reinstall`.
7. Conservazione: snapshot `data-s0`…`s6`, fatti come SYSTEM. Comprendono
   gli SHA-256 di ogni file in `%LOCALAPPDATA%\Lintra` dei due account
   (esclusi profilo WebView2 e spool) e la cartella della chiave del banco.
   `lintra-agent` ha 15 file: archivi `storico-cad` e `storico-sioc`,
   approvazioni, `impostazioni.json`, schema ESEMPIO, backup, archivio
   ripristinato e chiave. `lintra-test2` ha i 2 file della sonda. Sono
   identici byte per byte da `s1` (dopo il primo uso) a `s6` (dopo la
   reinstallazione), attraverso aggiornamento, disinstallazione e
   reinstallazione.
8. Tutti gli stage funzionali: sessione console 1, non elevata, 0 dialoghi
   senza risposta, chiusura normale con exit 0. Tutti i P804-15 PASS:
   finestra visibile, `LINTRA_DESKTOP_READY`, Program Files invariato e non
   scrivibile.
9. R2.4, R2.5 e R2.6 rifatti sull'eseguibile installato `f4769ecd…`,
   copiato dalla VM (`r24-dlls-installed.out`, `r25-strings-installed.out`,
   `r26-embedded-installed.out`).
10. Fine: revert allo snapshot del 16/12, `restore-check` pulito, VM spenta.

Note sul banco del round 1:

- La sonda P804-15 scrive un `resource-budget.json` sintetico con
  `Set-Content -Encoding utf8` di PowerShell 5.1, cioè con BOM UTF-8.
  `BudgetConfig::load` (`apps/lintra-desktop/src-tauri/src/budget.rs`) passa
  i byte a `ResourceBudget::parse` e quel file risulta non valido: l'app
  rifiuta ogni validazione dell'account («Il file di configurazione dei
  budget di risorse non è valido»). È stato osservato nella prova a secco.
  Per questo gli stage funzionali girano in `lintra-agent`, dove la sonda
  non scrive nulla, e P804-15 gira solo in `lintra-test2`, senza `-Other`.
  Con `-Other` la sonda deve trovare sentinel e budget nell'altro account,
  altrimenti ottiene «file non trovato» invece di «accesso negato»: è il
  primo tentativo, fallito per questo e conservato in
  `win11-r1/attempt1/`. L'isolamento fra account è provato dagli stage
  funzionali (listing negato in entrambe le direzioni, ESEMPIO assente
  nell'altro account) e, con la sonda completa in entrambe le direzioni,
  dal round 0 su `ab9ab70`. **Rilievo fuori scope, non corretto qui**: il
  BOM che PowerShell 5.1 scrive rende invalido il budget per il prodotto,
  mentre la sonda di T-MIG-P8-04 lo considera un file valido.
- Lo snapshot del 16/12 si riavvia da solo per un servicing di Windows circa
  4 minuti dopo il boot. Nella prova a secco questo ha interrotto
  un'installazione e lasciato `lintra-desktop.exe` di 0 byte. Lo script
  aspetta quel riavvio, ne fa uno proprio e controlla i flag di riavvio in
  sospeso e l'ora di boot prima e dopo l'installazione
  (`00-boot-check-*.json`).
- La prova a secco, su un'installazione `ab9ab70` della stessa VM, è servita
  a mettere a punto `flows.js`. Lo stato attivo di una run non ha un titolo
  `h3`, e dopo l'import XLSX la scelta dello schema in Storico deve
  aspettare la rilettura dell'elenco. Le sue evidenze non sono conservate.
- Corretto il `Substring(25)` del round 0: `program_files` ora stampa
  `lintra-desktop.exe` e `uninstall.exe`.
- **Rilievo fuori scope, non corretto qui**: l'eseguibile installato
  dall'NSIS contiene 684 percorsi della macchina di build. Sono posizioni dei
  panic: il registry cargo del runner `C:\Users\runneradmin\…` e il
  workspace `D:\a\lintra\lintra\src`. `desktop-installer.yml` compila con
  `npm run tauri -- build` senza il `--remap-path-prefix` di `desktop.yml`,
  il cui artefatto ne ha 0. Il filtro di R2.5 (`/home/`, `/usr/`, `CachyOS`)
  dà 0 su entrambi gli eseguibili.

Windows 11, round 2 (R2-01), 17/12/2026, banco in
`evidence/mf05/win11-r2/`. Installer di `desktop.yml` 50064060421 (ricevuta
in `win11-r2/installer-receipt.json`, `source_sha` `a0c7705`):
`Lintra_0.2.0_x64-setup.exe` `32872b86…`, che installa `a794f658…`, e
`Lintra_0.2.1-rc.1_x64-setup.exe` `4c6b6b92…`, che installa `f4d755e4…`.
Stesso snapshot, stessa sequenza e stesse fixture del round 1
(`win11-r1/`): `admin/run-r2.sh` è `run-r1.sh` con SHA e hash nuovi,
`vmrun.py` cambia solo il nome della cartella delle evidenze. In
`bench/flows.js` il passo del ripristino controlla anche l'etichetta
dell'archivio in «Schema e namespace», subito dopo il ripristino e dopo la
lettura. Esiti, tutti con exit 0 e senza interventi manuali
(`win11-r2/admin/run-r2.log`):

1. Installazione pulita: HKLM 0.2.0, `lintra-desktop.exe` `a794f658…` =
   ricevuta, `uninstall.exe`, nessun servizio; `1.1.1.1:443` e
   `8.8.8.8:443` irraggiungibili in ogni fotografia (`state-s0…s6`).
2. `lintra-agent`, stage `first`: stessi esiti del round 1 (catalogo CAD e
   SIOC, otto LocalOnly, Full di SIOC e CAD alla revisione 1, import
   ESEMPIO e sue validazioni, report XLSX e CSV, revisioni, record, backup e
   ripristino verificati). Nuovi passi, dalla pagina
   (`out/lintra-agent-func-first/result.json`):
   - «label after restore: Archivio storico in uso:
     «storico-cad-20261217-141742-ripristino-20261217-141750» (da «Chiave
     e archivio»), chiave «mf05-a»…»;
   - lettura dell'archivio ripristinato: revisione 1;
   - «label after the read»: la stessa etichetta. In nessuno dei due punti
     la pagina contiene «Archivio storico attivo: storico-cad».
   La cattura `window.png` finale mostra la nuova etichetta.
3. `lintra-test2`: stage `other` (CAD e SIOC senza ESEMPIO, listing dei dati
   di `lintra-agent` negato), P804-15 `install` PASS.
4. Aggiornamento a 0.2.1-rc.1 (HKLM 0.2.1-rc.1, `f4d755e4…` = ricevuta):
   `reopen-update` PASS, P804-15 `update` PASS.
5. Disinstallazione (HKLM, Program Files e menu Start vuoti), reinstallazione
   0.2.0 (`a794f658…`): `reopen-reinstall` PASS, P804-15 `reinstall` PASS.
6. Dati: `lintra-agent` 15 file, `lintra-test2` 2 file, con i proprietari
   attesi, identici byte per byte da `s1` a `s6`.
7. Tutti gli stage: sessione console 1, non elevata, 0 dialoghi senza
   risposta, chiusura con exit 0.
8. R2.4, R2.5, R2.6 sull'eseguibile installato `a794f658…`, copiato dalla
   VM: stesse DLL del round 1, filtro di R2.5 a 0 righe (le 684 posizioni di
   panic del runner restano, come nel round 1), CAD e SIOC presenti,
   SYNTHETIC assente (`r24-dlls-installed-r2.out`,
   `r25-strings-installed-r2.out`, `r26-embedded-installed-r2.out`).
9. Fine: revert allo snapshot del 16/12, `restore-check` pulito
   (`admin/evidence/restore-check.json`). La VM non ha risposto allo
   spegnimento ACPI entro 6 minuti; spenta con `shutdown /s` via ssh.

## Scelte tecniche dello sviluppatore (reversibili, dentro le decisioni)

| # | Scelta | Motivo |
| --- | --- | --- |
| S-01 | **Cartella esterna predefinita.** Se nessuno dei livelli 1–3 di DET A.1 (opzioni, variabili, accanto all'eseguibile) è configurato, la cartella esterna è quella dei dati dell'account: `%LOCALAPPDATA%\Lintra\schemas` e `reference-data`; su Linux la cartella dati XDG. Se è configurata, vince quella configurata, come oggi. | D-14 vuole gli import nella cartella esterna configurata e scrivibile. Un'installazione per macchina non ne ha una scrivibile (Program Files). È la cartella dei dati per account già usata dal prodotto. |
| S-02 | **Chiave dello storico.** Rust ricorda per account il Key ID e il percorso del file della chiave scelto una volta, nella configurazione dell'account. Lo ricarica all'avvio con le stesse verifiche di oggi (`FilePersistenceKeyProvider::load`, ACL). Se qualcosa fallisce, l'errore è esplicito e l'app chiede di scegliere di nuovo. Il renderer non riceve mai il percorso. | D-09: niente chiave prima di ogni validazione, sicurezza della chiave invariata. Si salva il percorso, non la chiave. |
| S-03 | **Import di un archivio** (D-10). Usa il formato del backup verificato già esistente (BACKUP-B, U-OPS-06) e la verifica integrale del ripristino isolato (U-OPS-08). Destinazione: `storico/storico-<flusso>`. | Riuso: nessun formato o verifica nuovi. |
| S-05 | **File dell'approvazione automatica** (D-15). Il commit automatico pubblica report, riepilogo e audit in una cartella nuova di `storico/approvazioni/<ID di invio>` dell'account, con le verifiche di `prepare`; una destinazione non locale rifiuta il commit. | Il core apre la transazione solo dopo la pubblicazione dei quattro file; D-15 esclude dialoghi. La cartella dati dell'account è locale e privata. |
| S-06 | **ID di invio generato** per il Full dall'Analisi: `analisi-<flusso>-<AAAAMMGG-hhmmss>-<8 hex>`. | Un ID nuovo per run non collide con una presentazione approvata; l'operatore non deve inventarlo. |
| S-07 | **Rilettura senza cambiamenti** (D-11): se le fonti non cambiano, l'elenco tiene i riferimenti e la selezione in corso resta. | Trovato dalla prova GUI: entrare in Analisi rendeva scaduta una scelta appena fatta. |
| S-08 | **Import strutturale sempre come nuova versione** (D-19). Nessun file viene sostituito: «il file sostituito resta conservato» vale perché non se ne sostituisce nessuno. | La versione `<data>.struttura.<n>` è sempre libera; la conferma resta obbligatoria se il flusso esiste. |
| S-09 | **Catalogo con manifest**: l'import è rifiutato con un messaggio esplicito, senza modificare il manifest né scegliere un'altra cartella. | Un manifest vincola i file acquisibili; D-14 esclude ripieghi. |
| S-10 | **Limiti dichiarati nello schema**: `source.structural_xlsx` registra SHA-256 del workbook, foglio, tipi scelti dall'operatore, coordinate lette dal valore salvato di una formula e righe NBB non verificate; alla selezione la GUI mostra «Solo struttura XLSX» (`structural_only`). | D-18 «tutto il resto è dichiarato non verificato», anche dopo il riavvio. |
| S-04 | **Dati di riferimento CAD incorporati** (`icd9-membership.json`, 1,2 KB; `prestations-membership.json`, 0,5 KB), con gli SHA dichiarati dal profilo. | Sono ricavati dal tracciato regionale e già distribuiti con il bundle della 0.2.0. |

## Review di M-FLUSSI-02

| Round | SHA | Esito | Rilievi e risposta |
| --- | --- | --- | --- |
| 1 | `7d95a14` | CHANGES_REQUESTED | **R1-01** scelta dell'archivio non salvata persa al resolve successivo → scelta di sessione (`Preflight::chosen`) che prevale sulle impostazioni, anche per il Full. **R1-02** commit automatico fallito incompatibile con il client → `commit_automatically` chiude con `terminal()` come l'approvazione manuale, nessun nuovo tentativo; decoder: `not_approved` ammette i due rifiuti di destinazione e `commit_outcome_unknown` con `not_published`. **R1-03** rescan confrontato con la rilettura del disco → confronto con l'identità acquisita (`listing_identity`); il reducer conserva solo una scelta ancora in volo, una configurazione acquisita solo se Rust l'ha tenuta; «Aggiorna elenco» attende l'acquisizione in corso. **R1-04** Storico con riferimenti scaduti → elenco riletto a ogni ingresso, schema ritrovato per flusso, versione e fonte (`reconcileSchemas`), run attiva intatta. `git diff --check`: `tests/fixtures/.gitattributes` dichiara il padding dei record a larghezza fissa |
| 2 | `4240634` | CHANGES_REQUESTED | R1-01, R1-02, R1-03 chiusi. **R2-01** (residuo di R1-04): durante una run attiva `reconcileSchemas` sostituiva già l'elenco e perdeva la chiave dello schema scelto; a run conclusa il riferimento scaduto restava. Ora durante la run lo stato non cambia, elenco compreso, e la lettura dell'elenco riparte alla fine della run o al rientro in Storico (`active` fra le dipendenze); regressione sull'intera sequenza attiva → elenco cambiato → conclusa → riconciliazione |
| 3 | `3eef6cb` | **APPROVED** | R2-01 chiuso, nessun rilievo nuovo; Codex ha provato anche `useHistory` con hook e IPC simulati |

## Review di M-FLUSSI-05

| Round | SHA | Esito | Rilievi e risposta |
| --- | --- | --- | --- |
| 1 | `ab9ab70` | CHANGES_REQUESTED | **R1-01** (BLOCKER), manca la qualifica funzionale Windows 11 del candidato installato. Risposta: sequenza completa sugli installer di `daafd59` (paragrafo «Windows 11, round 1»), con R2.6 chiuso sull'eseguibile installato. **R1-02**: un SIGINT durante il CSV, dopo `RunCompleted`, dava exit 1. Corretto in `daafd59` con il test di regressione. **R1-03**: `#[ignore]` sul test di parità, contro D2. Tolto in `daafd59`: il test compila da sé la CLI |
| 2 | `daafd59` | CHANGES_REQUESTED | R1-01, R1-02, R1-03 chiusi. **R2-01** (MAJOR): dopo un ripristino Storico leggeva l'archivio ripristinato ma indicava ancora come attivo l'archivio predefinito del flusso (D-09). Corretto in `a0c7705`: l'etichetta nomina l'archivio del flusso solo se Rust tiene quell'archivio, altrimenti quello ripristinato, creato o scelto in «Chiave e archivio»; regressione sul vero `useHistory` (ripristino → lettura → scelta → creazione → nuova chiave). Qualifica Windows 11 ripetuta sugli installer di `a0c7705` con il controllo dell'etichetta dopo ripristino e lettura (paragrafo «Windows 11, round 2») |
| 3 | `a0c7705` | **APPROVED** | R2-01 chiuso, nessun rilievo nuovo. Codex ha rieseguito npm lint, test e build, un proprio probe ripristino → lettura sul vero `useHistory`, il controllo del banco Windows, degli hash dell'artefatto e dei manifest delle evidenze; ha riusato per Rust le sue esecuzioni del round 2. Limiti dichiarati: CI stabile solo senza cache al tentativo finale, budget con BOM della sonda, percorsi del runner nel binario NSIS, nome assente per l'archivio scelto dal dialogo |

## M-FLUSSI-07: rilievi aperti dopo la chiusura

Seguito chiesto dall'autore il 17/12/2026, su `work/M-FLUSSI-07` da
`integration` `5bca6ac`: i sette rilievi lasciati aperti dai blocchi 04 e 05.
Nessuna regola normativa, nessuna versione o release. Evidenze in
[evidence/mf07/](evidence/mf07/).

| # | Rilievo | Correzione | Prova |
| --- | --- | --- | --- |
| 1 | La sonda dell'installer scrive `resource-budget.json` con il BOM (PowerShell 5.1, `Set-Content -Encoding utf8`); l'app lo rifiutava come non valido | `ResourceBudget::parse` accetta un solo BOM UTF-8 iniziale; la CLI usa lo stesso parser invece di `serde_json` diretto, come promette `docs/RESOURCE_BUDGETS.md`. La sonda resta com'è: scrive ciò che scriverebbe un operatore | `tests/resource_budget.rs`: con un BOM e CRLF il file vale; due BOM o un BOM solo restano rifiutati |
| 2 | La build NSIS lasciava 684 percorsi del runner nell'eseguibile installato | `desktop-installer.yml` imposta gli stessi `RUSTFLAGS` di `desktop.yml` (`--remap-path-prefix` per checkout, cargo, rustup e target, `+crt-static`, `/Brepro`) | Eseguibile installato dall'NSIS di `741248d` (`83c4a80b…`, uguale alla ricevuta): 0 percorsi del runner, contro 684 di `a0c7705`; i prefissi rimappati `/cargo\registry` (627) e `/lintra\src` (58) ci sono, come nell'artefatto di `desktop.yml` (`f2-runner-paths-installed.out`) |
| 3 | Il controllo di riproducibilità Windows falliva (0x80, Rich header) quando la cache Rust veniva ripristinata | La chiave della cache, e il suo fallback, includono `ImageOS-ImageVersion`: i log per tentativo mostrano che fallisce solo una cache creata su `20261213.340` ripristinata su `20261207.335`; con cache dello stesso image o senza cache passa | `desktop.yml` 50092293365: chiave con `win25-vs2026-20261213.340.1`; tentativo 1 senza cache e tentativo 2 con la cache salvata dal job NSIS, stesso image, entrambi `reproducible=true` con lo stesso binario `4ecb4869…` (`ci-remote-741248d.out`) |
| 4 | Gara nel test Linux `selection_is_pinned_across_eviction_and_dropped_by_a_new_query`: se il worker finiva prima della `results_select` arrivava `StaleContext` | Il candidato in costruzione è quello trattenuto da `held` (già usato in `results.rs`), quindi la select lo trova sempre in costruzione: `InvalidState` senza alternativa, e in più la selezione fissata resta leggibile; poi la nuova query cancella e attende il candidato | Il test non accetta più due esiti |
| 5 | L'etichetta di Storico non aveva un nome per l'archivio scelto nel dialogo | Lo stato dell'archivio (IPC `history_archive_state` e risposte di scelta, creazione, ripristino) porta `name`, il nome della cartella solo se è semplice (ASCII, cifre, `-`, `_`, al massimo 128 byte), altrimenti `null`; mai un percorso. Il frontend usa quel nome e perde lo stato `archiveLabel` introdotto per R2-01. Contratto in `docs/migration/ipc-v1/HISTORY.md` | `only_a_plain_folder_name_is_shown`, nomi in creazione, riapertura, backup scelto e ripristino; decoder che rifiuta percorsi, spazi, 129 byte e campo assente; regressione `flussi.test.mjs` estesa alla scelta dal dialogo con nome e senza; trascrizioni e2e CAD e SIOC rigenerate, solo `"name": "archive"` in più |
| 6 | «Informazioni» mostrava `CARGO_PKG_VERSION` (0.2.0) anche nell'installer di prova 0.2.1-rc.1 | La versione viene da `package_info()` di Tauri, letta una volta al setup: `tauri.conf.json` con l'override `--config` della build (tauri-codegen 2.7.4, `context.rs:255`). Vale per `app_info` e per la provenienza del report | Windows 11 in VM, installer 0.2.1-rc.1 di `741248d`: barra laterale `v0.2.1-rc.1 · ambiente locale`, «Informazioni» `0.2.1-rc.1` (`win11/out/result.json`, `page.png`) |
| 7 | Minore del blocco 04: la CLI di default, senza `embedded-bundle`, non vedeva le versioni incorporate e non chiedeva `--confirm-existing` per CAD e SIOC | In quella build l'importer legge le versioni incorporate dal solo `MANIFEST.json` del catalogo (600 byte), quindi chiede la conferma come la GUI e la CLI rilasciata (che ha `embedded-bundle`). I flussi nuovi non cambiano | `a_builtin_flow_exists_for_the_import_in_every_build`, che fallisce senza la correzione (`structural_import.rs:321`) |

Verifiche locali (Linux, 17/12/2026), output in `evidence/mf07/`:

| Gate | Comando | Esito |
| --- | --- | --- |
| fmt core e desktop | `cargo fmt --all -- --check`; `cargo fmt --manifest-path apps/lintra-desktop/src-tauri/Cargo.toml -- --check` | PASS, exit 0 |
| clippy core | `cargo clippy --workspace --all-targets [--all-features] --target x86_64-unknown-linux-gnu --locked -- -D warnings` | PASS, exit 0 in entrambe |
| test core | `cargo test --workspace [--all-features]`, `cargo test -p lintra --no-default-features` | PASS: 1116, 1137 e 1116 passati, 0 falliti, 8 ignorati preesistenti (CI li esegue a parte con `--ignored`) |
| clippy e test desktop | `cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings`; `cargo test --manifest-path src-tauri/Cargo.toml --locked` | PASS: 179 passati (178 nel round 2 di 05, +1), 0 falliti |
| test della gara | il test del rilievo 4 ripetuto 30 volte | PASS, 30/30 |
| frontend | `npm run lint`, `npm test`, `npm run build` | PASS: 273/273 |
| script | `python3 -m unittest discover -s scripts/tests` | PASS: 51 |

Verifiche remote e Windows 11 (push, CI e VM autorizzati dall'autore il
17/12/2026), su `741248d` (`d53dcfe` più la sola documentazione):

| Gate | Prova | Esito |
| --- | --- | --- |
| CI remota | `ci.yml` 50092284603, 5 job verdi; `desktop.yml` 50092293365 con `installer: true`, 3 job verdi al tentativo 1 e al tentativo 2 (rerun del job Windows per provare la cache ripristinata). I test nuovi `ok` su Windows e Linux, 0 `test result: FAILED`, 0 `panicked at` (`ci-remote-741248d.out`) | PASS |
| Rilievo 2 | `strings -a` sull'eseguibile installato copiato dalla VM (`f2-runner-paths-installed.out`) | PASS |
| Rilievo 3 | Log per tentativo del job Windows (`ci-remote-741248d.out`). Non è stato riprodotto il caso di due image diversi: dal 17/12 la chiave li separa | PASS |
| Rilievi 1 e 6 su Windows 11 | VM dallo snapshot `LINTRA-M-FLUSSI-05-PRETEST-20261216`, installazione pulita di `Lintra_0.2.1-rc.1_x64-setup.exe` (`80833c34…` = ricevuta), account standard `lintra-agent` nella sua sessione console. `resource-budget.json` scritto con `Set-Content -Encoding utf8` di PowerShell 5.1.26100 (primi byte `ef bb bf`); l'app risponde a `resource_budget_state` con `configured`, `reference_bytes` 1048576. Versione come sopra. VM ripristinata e spenta (`win11/admin/run-07.log`, `restore-check`). Il primo giro del 17/12 si era interrotto all'installazione insieme alla sessione (`run-07.interrupted-20261217.log`) e non ha prodotto esiti | PASS |

## Tracciabilità (una riga per criterio originale)

Esiti: PASS, FAIL, NON VERIFICATO, ASSUNTO, N.A., oppure «da fare» finché il
blocco non lo prova. Ogni PASS cita il comando, l'exit code e l'evidenza con
il suo SHA-256 sul commit indicato.

| ID | Blocco | Prova prevista | Esito | Commit |
| --- | --- | --- | --- | --- |
| F0.1–F0.6 | 01 | Inventario | APPROVED (review) | `d9dc355` |
| R1.1 | 02 | `tests/flows_embedded.rs::production_catalog_lists_cad_and_sioc_with_declared_trace_order` e `production_catalog_has_no_synthetic_flow` (build senza `synthetic-bundle`); cattura del binario release: `evidence/mf02/r11-flussi-aperto-1366x768.png` (elenco: CAD, SIOC) | PASS (locale) | vedi handoff |
| R1.2 | 02 | `state/cad_e2e/flussi.rs::a_flow_added_to_the_external_folder_appears_validates_and_disappears` (IPC reale) e `flussi_gui` (React reale, `evidence/mf02/zztest.png`); grep di `"SIOC"`/`"CAD"` in `apps/lintra-desktop/src` fuori dai test: nessuna lista di flussi | PASS (locale) | |
| R1.3 | 02 | Stesso test E2E: CAD esterno della stessa versione con 1.10 = «2» cambia l'esito da valido a `completed_invalid`, SIOC resta incorporato; rimozione → torna l'incorporato; `tests/flows_embedded.rs::external_same_version_wins_and_removal_restores_the_embedded_profile` | PASS (locale) | |
| R1.4 | 02 | `flussi_gui`: 8 run LocalOnly dalla GUI, esito in Esecuzione e Risultati (`risultati-cad.png`, `risultati-sioc.png`). Esiti: SIOC 1 «Nessuna violazione»; gli altri «Controlli incompleti» perché in LocalOnly i controlli fra record e tracciati sono saltati (D-07), mai «completi» | PASS (locale, Chromium) | |
| R1.5 | 02 | Full dalla GUI per SIOC e CAD (`full-sioc.png`, `full-cad.png`, «Storico aggiornato: revisione 1»); ordine dei tracciati nel report = ordine dello schema (`results_overview.by_trace`, test `analysis_full_commits_by_itself…`). T-UR-166: quell'elenco è scritto prima di leggere i tracciati e non prova l'ordine di esecuzione; lo prova ora la sequenza degli eventi `TraceStarted` della run, con i file scelti in ordine inverso. SIOC: 1, 2, 3 (test citato). CAD: A, B1, B2, C, D (`analysis_full_of_cad_commits_the_first_quarter…`). L'elenco del report resta un controllo a parte, ora per entrambi i flussi | PASS (locale) | |
| R1.6 | 02 | GUI: «Mancano i file dei tracciati X» e avvio bloccato (`flussi_gui`); Rust: SIOC parziale non si prepara, CAD senza B2 → `traces_required` | PASS (locale) | |
| R1.7 | 05 | `state/cad_e2e/flussi.rs::gui_and_cli_exports_are_equivalent`: 10 scenari sullo stesso input, cioè gli 8 LocalOnly di R1.4 (CAD A, B1, B2, C, D; SIOC 1, 2, 3) e il Full di CAD e di SIOC (R1.5). La GUI esporta via IPC reale (`report_about`, `export_prepare`, `export_execute`), la CLI con `validate` o con `history preview` (D-21) sullo stesso archivio. JSONL e CSV uguali byte per byte, riepiloghi uguali, XLSX uguale voce per voce dello ZIP. **Campi esclusi**: `started_at` ed `elapsed` del riepilogo, gli stessi valori nel foglio «Riepilogo», `docProps/core.xml` (data di creazione). `evidence/mf05/gate-parity.out`. Da `daafd59` (review R1-03) il test non è più `#[ignore]`: senza `LINTRA_CLI_BIN` compila da sé la CLI con `embedded-bundle`. `ok` nei test desktop locali (`gate-desk-test-r1.out`) e nel job Windows di `desktop.yml` 50027759441 (`ci-remote-daafd59.out`) | PASS (locale e CI) | `daafd59` |
| R1.8 | 02 | `tests/fixtures/{CAD,SIOC}` (37 file, `generate.py`), expected a mano in `expected.json`; `fixtures_per_flow_and_trace_give_exactly_the_hand_written_diagnostics`. Data SIOC: N.A. (nessun campo data nel sottoinsieme operativo). T-UR-082: le classi che il profilo SIOC può esprimere in LocalOnly sono quattro (lunghezza, obbligatorietà, dominio, tipo); mancava il tipo, aggiunto per i tre tracciati con un byte non UTF-8 (`type.dat`, `E_INVALID_TYPE`), quindi i file erano 40. T-UR-146: mancava la classe reference (`E_REFERENCE_DATA`) nei due tracciati CAD che hanno un lookup, D (5.5, byte 24–25) e B1 (2.29, byte 160–164); con `reference.dat` i file sono 42. Su questi due casi la prova è solo locale. La chiave record duplicata si controlla solo in Full. Revisione 1 dell'expected motivata nel file stesso (1.3 e 2.3 referenziati da condizioni) | PASS (locale) | |
| R1.9 | 02 | Full SIOC con 3.2 vuoto nel solo tracciato 3: `by_trace` = 1:0, 2:0, 3:1, `E_REQUIRED_FIELD`, nessun commit | PASS (locale) | |
| R1.10 | 02 | `robustness_of_localonly_on_both_flows` (vuoto, CRLF/LF, SIOC come CAD → `E_RECORD_LENGTH`, UTF-8 accentato). T-UR-145: la direzione chiesta dal requisito, CAD come SIOC, mancava; aggiunta, con lo stesso codice atteso | PASS (locale), CAD come SIOC solo Linux locale | |
| R1.11 | 02, 04 | `lintra_ui_references` sono immagini dei framework e della palette, senza questi controlli. **LACUNE MOCKUP**: «Aggiorna elenco»; riga «Archivio storico attivo» ed esito «Storico aggiornato» in Esecuzione; messaggio dei tracciati mancanti; azioni «Crea l'archivio del flusso», «Seleziona archivio storico», «Importa archivio storico» in Storico. Realizzati con i componenti e gli stili esistenti. 05, round 2 (R2-01): varianti di testo della stessa riga di stato in Storico, «Archivio storico in uso: «…» (da «Chiave e archivio»)» e «Nessun archivio storico in uso», con lo stesso componente | LACUNA MOCKUP segnalata | `a0c7705` |
| R2.1 | 05 | ASSUNTO, `843e7f7` (D-02) | ASSUNTO | `843e7f7` |
| R2.2 | 05 | Locale: P804-01…03 (`gate-npm-*.out`), 04…06 (`gate-desk-*.out`, rieseguiti su `daafd59`: `gate-desk-*-r1.out`), 07 (build release con il remapping dei percorsi di `desktop.yml`), 08 `artifact_verified=true`, 09 `NATIVE_DESKTOP_SMOKE_PASS`, 10, 11 (`OK`), 12 e P807-01, P807-03: tutti exit 0 (`evidence/mf05/p80*.out`). CI `ab9ab70`: P804-13 `windows_account_data_stays_under_local_app_data_lintra ... ok` nel job MSVC (`p804-13.out`); P804-14 ricevuta di `desktop-installer.yml` (`win11/installer-receipt.json`; per `daafd59` `win11-r1/installer-receipt.json`). P807-02 in locale sullo zip Linux della CI, digest di Actions `b2ce3580…`: `EXTRACTED_SMOKE_PASS`, exit 0 (`p807-02.out`, `p807-02.json`). VM, round 0: P804-15 con installazione della 0.2.0 rilasciata, aggiornamento a `ab9ab70`, disinstallazione e reinstallazione, due account con `-Other`, tutti PASS (`win11/out/*/result.json`, `data-s*.json`). P807-04 sullo zip Windows della CI (digest `f3e3c25a…`): positivo exit 0, digest tutto zero rifiutato prima di estrarre (exit 1), `-InjectDialogFailure` exit 1 senza esito, 0 processi e 0 cartelle rimaste (`win11/out/lintra-agent-p807/`, `win11/admin/evidence/p807-*.json`). VM, round 1 sugli installer di `daafd59`: P804-15 `install`, `update` (0.2.1-rc.1) e `reinstall` in `lintra-test2`, senza `-Other` per il limite annotato sopra, tutti PASS (`win11-r1/out/lintra-test2-*/result.json`). Gli eseguibili desktop della CI di `daafd59` sono identici byte per byte a quelli di `ab9ab70`, ma gli ZIP sono altri archivi: P807-02 e P807-04 su `daafd59` sono NOT_RUN. VM, round 2 sugli installer di `a0c7705`: P804-15 `install`, `update` e `reinstall` in `lintra-test2`, tutti PASS (`win11-r2/out/lintra-test2-*/result.json`); P804-01…03 rieseguiti (`gate-npm-*-r2.out`). **T-UR-193, prove sul candidato finale `a0c7705`**: P807-02 e P807-04 NOT_RUN. Le due ricevute riguardano gli ZIP di `ab9ab70` (run 50010619112, digest `b2ce3580…` e `f3e3c25a…`) e restano PASS solo per quelli; nel candidato finale l'eseguibile Windows passa da `3ff011ab…` a `334baa32…` e quello Linux da `bc5d116a…` a `1887ba7a…`. Anche P804-07…12, P807-01 e P807-03 non sono stati ripetuti in locale; i job verdi di `desktop.yml` 50064060421 e `ci.yml` 50064053050 ne eseguono i comandi su `a0c7705`, tranne `git diff --check` (P804-12), NOT_RUN | NON VERIFICATO su `a0c7705` (P804-12, P807-02, P807-04 NOT_RUN); PASS le prove citate, ognuna sul suo commit | `ab9ab70`, `daafd59`, `a0c7705` |
| R2.3 | 05 | `calamine = "=0.39.0"` in `Cargo.toml`, 0.39.0 in entrambi i `Cargo.lock` (`r23-calamine.out`); `cargo build --release --locked` Linux exit 0 (`r23-build-release.out`). Windows MSVC: build `--locked` dei job Windows di `ci.yml` 50010614342 e `desktop.yml` 50010619112, verdi (`ci-remote-ab9ab70.out`) | PASS | `ab9ab70` |
| R2.4 | 05 | `objdump -p` sull'`lintra-desktop.exe` della CI (`3ff011ab…`, `BUILD.json` `source_sha` = `ab9ab70`; lo stesso file esce da `daafd59`): solo DLL di Windows (kernel32, user32, advapi32, ole32, combase, UCRT `api-ms-win-crt-*`…), nessuna `libgcc_s`, `libwinpthread`, `vcruntime` o `WebView2Loader` (`r24-dlls.out`). Round 1: stesso esito e stesso elenco di DLL sull'eseguibile installato dall'NSIS di `daafd59` (`f4769ecd…`, copiato dalla VM; `r24-dlls-installed.out`). Round 2: stesse DLL sull'eseguibile installato di `a0c7705` (`a794f658…`, `r24-dlls-installed-r2.out`) | PASS | `ab9ab70`, `daafd59`, `a0c7705` |
| R2.5 | 05 | `strings -a` sullo stesso `.exe`, filtro `/home/`, `/usr/`, `CachyOS`, `runneradmin`, `<lettera>:\a\`, `alberto`: nessuna riga, grep exit 1 (`r25-strings.out`). Linux: P804-08. Round 1, eseguibile installato `f4769ecd…`: il filtro di R2.5 (`/home/`, `/usr/`, `CachyOS`) dà 0 righe. Il filtro più stretto trova 684 posizioni di panic con percorsi del runner CI (registry cargo, `D:\a\lintra\lintra\src`): non sono risorse lette a runtime, ma `desktop-installer.yml` non applica il remapping di `desktop.yml` (rilievo fuori scope, `r25-strings-installed.out`). Round 2, eseguibile installato `a794f658…`: filtro di R2.5 0 righe, le stesse 684 posizioni di panic; artefatto `334baa32…` di `desktop.yml` 0 e 0 (`r25-strings-installed-r2.out`). Nota chiusa da M-FLUSSI-07 (rilievo 2): eseguibile installato dall'NSIS di `741248d` `83c4a80b…`, 0 percorsi del runner (`evidence/mf07/f2-runner-paths-installed.out`) | PASS (con nota chiusa da 07) | `ab9ab70`, `daafd59`, `a0c7705` |
| R2.6 | 05 | Manifesto atteso: l'installer contiene esattamente un `lintra-desktop.exe` e un redistributable WebView2 firmato `Valid` da Microsoft (ricevuta di `windows_installer_receipt.ps1`, estrazione 7-Zip sul runner). Round 1, `source_sha` `daafd59`, `win11-r1/installer-receipt.json`: installato, Program Files contiene `lintra-desktop.exe` (`f4769ecd…` = ricevuta) e `uninstall.exe`, HKLM 0.2.0, nessun servizio (`win11-r1/admin/evidence/state-s0.json`). Schemi incorporati controllati con `strings` **sullo stesso eseguibile installato**, copiato dalla VM: profili CAD `2024-06.runtime-candidate.1` e SIOC `2026-04-20.cross-run-monthly.1` presenti, SYNTHETIC assente, bundle `operational-embedded-2026-12-15.1` (`r26-embedded-installed.out`). Funzionalmente, nella stessa installazione il catalogo senza bundle esterno elenca CAD e SIOC e i due flussi fanno LocalOnly e Full. Il limite del round 0 (controllo sull'eseguibile dell'artefatto `3ff011ab…`) è chiuso. Round 2, `source_sha` `a0c7705`, `win11-r2/installer-receipt.json`: eseguibile installato `a794f658…` = ricevuta, CAD e SIOC presenti, SYNTHETIC assente, stesso bundle (`r26-embedded-installed-r2.out`, `win11-r2/admin/evidence/state-s0.json`) | PASS | `daafd59`, `a0c7705` |
| R2.7 | 05 | `git diff 843e7f7..HEAD` tocca packaging e bundle incorporato (`bundles/embedded/*`, `Cargo.toml`, `package.json`, `tests/packaging_probe.py`, `xtask/src/bundle_data.rs`), percorsi dell'account (`account.rs`, `main.rs`) e dialoghi (`native_picker.rs`, `history/*`): elenco in `evidence/mf05/r27-files.out`. **RIVERIFICA MANUALE WIN 11 CONSIGLIATA**. La qualifica funzionale nella VM Windows 11 del round 1 è una prova automatica in VM. Non sostituisce la riverifica manuale del committente sui PC dei colleghi | Dichiarato | |
| R3.1 | 05 | D-20. `tests/report_exports.rs::the_three_exports_agree_on_every_fixture_of_both_flows`: 37 fixture CAD e SIOC dalla CLI; CSV = proiezione del JSONL = foglio «Errori» letto con calamine, sulle 14 colonne di DET A.2 | PASS | `a0c7705` |
| R3.2 | 05 | Stesso test: righe di ogni export = `total_errors` = somma di `errors_by_code`, anche nel riepilogo su stdout; GUI: riepilogo uguale a quello della CLI (R1.7). T-UR-153: di stdout si cercava solo `CODICE: n` come sottostringa e mai il totale; ora `Errors: N` e i conteggi per codice si leggono a righe intere e si confrontano con le righe esportate, anche a zero errori. `history preview` non stampa conteggi | PASS | `a0c7705` |
| R3.3 | 05 | JSON Schema `docs/reports/errors-jsonl.v1.schema.json` (Draft 2020-12). `check_exports.py`: 73 righe JSONL valide da 41 run (fixture, Full di CAD e SIOC, SYNTHETIC con identità), 7/7 rami facoltativi riempiti, 7 righe malformate rifiutate. `raw_hex` (sempre null) ed `expected` null (solo riuso cross-run) dichiarati, coperti dalla riga valida scritta a mano. Lo stesso test Rust confronta le chiavi di ogni riga con lo schema. `evidence/mf05/check-exports.out`, prodotto su `b4e581b`. **T-UR-213**: rieseguito il 29/12/2026 da un checkout pulito di `a0c7705`, exit 0 e uscita identica byte per byte; commit, comando, digest del binario (CLI di debug compilata lì) e dell'uscita in `evidence/mf05/check-exports-a0c7705.out` | PASS | `a0c7705` |
| R3.4 | 05 | `tests/csv_sink.rs::exact_rfc4180_bytes_quote_commas_quotes_and_both_newline_bytes` (virgola, virgolette, CR, LF, accenti); rilettura RFC 4180 in `quotes_accents_formulas_and_leading_zeros_stay_text_in_every_format` | PASS | `a0c7705` |
| R3.5 | 05 | (a) calamine in ogni test di `report_exports.rs`; (b) `soffice --headless --convert-to csv`: 82 fogli convertiti, «Errori» = CSV di Lintra in 41 run; (c) `00123456`, `001.1000` testo con gli zeri; (d) nessuna formula (`=1+1` resta testo). La prova di (b) sul candidato finale è `evidence/mf05/check-exports-a0c7705.out` (T-UR-213, riga R3.3); (a), (c) e (d) sono dei test Rust | PASS | `a0c7705` |
| R3.6 | 05 | Valore grezzo = byte del record alle posizioni dichiarate, padding compreso, in ogni diagnostica con campo (`check_agreement`). T-UR-154: una diagnostica con campo ma senza valore saltava il confronto; ora fallisce, e campo e posizioni si confrontano con `expected.json` | PASS | `a0c7705` |
| R3.7 | 05 | Full di CAD e SIOC: la colonna tracciato copre tutti i tracciati, nei tre formati (`gui_and_cli_exports_are_equivalent`, `history_preview_runs_the_full_of_cad_and_never_writes_the_archive`). T-UR-155: l'insieme atteso era confrontato solo nel JSONL; ora anche in CSV e XLSX, per CAD e SIOC | PASS | `a0c7705` |
| R3.8 | 05 | 0 diagnostiche: JSONL vuoto (D-04), CSV e «Errori» con la sola intestazione (fixture `valid`) | PASS | `a0c7705` |
| R3.9 | 05 | CLI: `an_unwritable_destination_leaves_no_report` (cartella che è un file; cartella 0o500), exit 1, nessun panic, nulla scritto. GUI: `exports::tests::a_read_only_destination_publishes_nothing_in_any_format`, `state` = `failed`, nessun ruolo pubblicato, cartella vuota. T-UR-156: la prova CLI accettava qualunque errore tecnico; ora lo stesso comando deve prima riuscire in una cartella scrivibile, il sistema deve negare la creazione di file nell'altra e il messaggio deve essere quello atteso. Su Windows era provata solo la cartella che è un file: il diniego in una cartella esistente (`icacls`) è nel test ma NOT_RUN | PASS (Linux) | `a0c7705` |
| R3.10 | 05 | Come R1.7, sui tre formati | PASS (locale) | `a0c7705` |
| R3.11 | 05 | `docs/REPORT_FORMATS.md`: al massimo 1.048.576 righe per foglio, intestazione compresa; si continua in «Errori (2)», «Errori (3)»… con la stessa intestazione (`tests/xlsx.rs`, `tests/xlsx_writer.rs`) | PASS (nota) | `a0c7705` |
| R4.1 | 04 | «Importa XLSX» in Analisi: anteprima di foglio, tracciati, campi, byte e chiavi, tipi mancanti scelti dall'operatore, «Verifica schema», «Salva schema». `flussi_gui` (React reale, `evidence/mf04/xlsx-preview.png`, `xlsx-invalid.png`); E2E IPC `structural_xlsx_publishes_only_after_confirmation_and_validates`. Salvato in `schemas/<flusso>/<data>.struttura.<n>/flow.json` della cartella esterna (D-14) | PASS (locale, Chromium) | `2de97fd` |
| R4.2 | 04 | Una sola libreria: `StructuralWorkbook::read`, `prepare`, `StructuralPlan::publish`, `structural_import_error` (`src/schema/importer/{structural,publication}.rs`). GUI: `apps/lintra-desktop/src-tauri/src/configuration/structural.rs:79`, `:136`, `:157`; CLI: `src/cli/tooling.rs:170`, `:204`, `:228`. Nessun parsing nel renderer | PASS | `2de97fd` |
| R4.3 | 04 | Nessuna normalizzazione. CLI = libreria (`tests/structural_import.rs::cli_preview_and_confirmed_versions_match_the_library_and_leave_previous_bytes`); GUI = stessa libreria (asserzione R4.3 nell'E2E IPC); confronto diretto del `flow.json` salvato dalla GUI con quello della CLI (`evidence/mf04/r43-parity.out`) | PASS (locale) | `2de97fd` |
| R4.4 | 04 | SIOC: l'import del workbook v05 riproduce id, lunghezza del record, chiave, tipo, inizio e lunghezza di tutti i 135 campi del profilo versionato `schemas/sioc/2026-04-20.structural-minimal.2` (`sioc_matches_every_reviewed_structural_coordinate_type_and_key`). Il profilo operativo incorporato è un sottoinsieme con intervalli EXCLUDED, quindi non è il riferimento delle coordinate. CAD: **N.A.** (decisione dell'autore del 16/12): nel repository c'è solo il PDF `schemas/xlsx/2025-05-14_FLUSSO_ADI.pdf`; prova separata delle 83 coordinate PDF contro il profilo CAD in `evidence/mf04/cad-check.out` (`cad_check.py`), tutte uguali | PASS (SIOC), N.A. (CAD) | `2de97fd` |
| R4.5 | 04 | Dopo il salvataggio il renderer chiede `catalog_refresh` (D-11); il flusso compare senza riavvio, si valida un TXT conforme (`completed_valid`) e uno con il 29/02/2023 (`completed_invalid`); in Full una chiave ripetuta è `completed_invalid`; riavvio: 2 versioni; altro account: nessuna (E2E IPC e `flussi_gui`) | PASS (locale) | `2de97fd` |
| R4.6 | 04 | `rejects_bad_layout_at_the_source_cell`: intestazione mancante, foglio senza tracciati, posizioni sovrapposte, buco, lunghezza non numerica, nome duplicato, chiave assente, file corrotto, `.xls`. Per ognuno: foglio, riga e colonna attese scritte a mano, CLI con exit 1 e lo stesso messaggio della GUI (`structural_import_error`), nessun file nella cartella degli schemi, nessun panic. Oltre 64 MiB: `rejects_workbooks_over_64_mib_before_parsing`. T-UR-157: il caso `.xls` usava gli stessi byte corrotti dell'altro e foglio e causa non avevano un atteso proprio; ora è un vero foglio Excel 2 e ogni messaggio è scritto a mano per intero | PASS | `2de97fd` |
| R4.7 | 04 | D-19: l'import non sostituisce mai, aggiunge `<data>.struttura.<n>` col primo `n` libero. Flusso già presente: `xlsx_save` senza conferma → `IPC_INVALID_STATE`, file precedente identico byte per byte; con conferma → nuova versione, precedente invariato (E2E IPC); CLI senza `--confirm-existing` → exit 1 (test CLI); annullamento → riferimento scaduto, nulla scritto | PASS | `2de97fd` |
| R4.8 | 04 | Lettura, compilazione e scrittura sul thread `xlsx-import` (`configuration/structural.rs`, `Import::start`); il renderer interroga con `xlsx_state`. Solo il dialogo nativo resta sul thread GUI | PASS (riferimento al codice) | `2de97fd` |
| R5.1 | 02, 04, 05 | Nessuno schema SIAR, SDO/HOSPICE o COT creato o dichiarato disponibile (02: `bundles/embedded` contiene solo CAD e SIOC) | 02 PASS; 04 PASS (nessuno schema aggiunto: il workbook SDO è letto solo dal test `repeated_shifted_headers_and_integer_ids`, nulla pubblicato); 05 PASS (nessun file in `schemas/` o `bundles/`; lo schema SYNTHETIC con identità di `check_exports.py` vive solo nella cartella di output) | `a0c7705` |
| R5.2 | 02, 04 | Coperto da R1.2 e R4.5 | PASS (locale) | |
| T1 | 05 | `cargo fmt --all -- --check`, clippy `--workspace --all-targets` default e `--all-features` con `-D warnings`, test default / all-features / no-default: 1115 / 1135 / 1115 passati, 0 falliti, 8 ignorati; desktop fmt, clippy release, test 177 passati (9 ignorati); npm 272/272 (`evidence/mf05/gate-*.out`). Su `ab9ab70`: fmt exit 0, clippy all-features exit 0, test all-features 1135 passati (`gate-*-ab9ab70.out`). Round 1, albero di `daafd59`: clippy default e all-features exit 0; test default / all-features / no-default 1115 / 1136 / 1115 passati, 0 falliti, 8 ignorati; desktop fmt e clippy release exit 0, test 178 passati, 0 falliti, 8 ignorati (`gate-*-r1.out`). Quei gate sono partiti prima di `cargo fmt`, che ha cambiato solo la spaziatura del test nuovo in `tests/report_exports.rs` (`gate-fmt-r1-before-rustfmt.out`). Sul commit: fmt core e desktop exit 0 (`gate-fmt-daafd59.out`) e `report_exports` 5/5 (`r1-02-regression.out`). npm non rieseguito: frontend invariato. Round 2, albero di `a0c7705` (solo frontend e test JS cambiati): npm lint, test 273/273, build exit 0; desktop fmt e clippy (`--all-targets`, profilo debug) exit 0, test 178 passati, 0 falliti, 8 ignorati (`gate-*-r2.out`); core Rust invariato, gate core del round 1 validi | PASS (locale) | `daafd59`, `a0c7705` |
| T2 | 05 | Nessun `panicked at` nei log dei gate e del test di parità (`grep -l` exit 1) | PASS (locale) | `a0c7705` |
| T3 | 05 | CI remota su `ab9ab70`: `ci.yml` 50010614342 (Linux, Windows MSVC, confronto JSONL, riapertura snapshot) e `desktop.yml` 50010619112 con `installer: true` (Linux, Windows, NSIS), tutti verdi (`ci-remote-ab9ab70.out`, `t3-windows-tests.out`). Su `daafd59`: `ci.yml` 50027752731, 5 job verdi; nel job Windows MSVC `robustness_of_localonly_on_both_flows` (R1.10, che allora provava solo SIOC come CAD: CAD come SIOC su Windows è NOT_RUN, T-UR-145), `an_unwritable_destination_leaves_no_report` (R3.9, che allora su Windows provava solo la cartella che è un file: il diniego di scrittura in una cartella esistente è NOT_RUN, T-UR-156) e il test D-21 `ok`, 348 suite ok, 0 fallite, 0 `panicked at` (`t3-windows-tests-daafd59.out`); nel job Linux il test di R1-02 `ok` (`t3-linux-sigint-daafd59.out`). `desktop.yml` 50027759441 con `installer: true`: primo tentativo rosso al gate di riproducibilità del job Windows (Rich header, causa non determinata, vedi sopra), secondo tentativo verde sui tre job (`ci-remote-daafd59.out`). Percorsi con spazi e accenti su Windows: `cli_history` (`private bundle é`) e l'estrazione di P807-04 in Windows 11 (`Lintra prova àè`, ZIP di `ab9ab70`). In precedenza erano rossi su Windows 49832606476/49832611823 (`b4e581b`) e 50007790199 (`96a729b`): cause e correzioni sopra (`ci-remote-*.out`). Su `a0c7705`: `ci.yml` 50064053050, 5 job verdi; `desktop.yml` 50064060421 con `installer: true` verde al terzo tentativo, dopo la cancellazione della cache Rust del job Windows (primo tentativo: test Linux con una corsa e gate di riproducibilità Windows rossi; secondo: gate Windows ancora rosso; dettagli sopra e in `ci-remote-a0c7705.out`). Nel terzo tentativo npm 273/273 e parità `ok` su Windows, `reproducible=true`, eseguibile `334baa32…` | PASS (CI remota, al terzo tentativo) | `daafd59`, `a0c7705` |
| T4 | 05 | D6, da `integration` `f732739`: core all-features 1131 → 1136 passati (+5 in `report_exports.rs`, di cui 1 del round 1 per R1-02); desktop 176 → 178 passati, ignorati 8 → 8 (+1 sola lettura, +1 parità, che nel round 1 non è più ignorata). Round 2: npm 272 → 273 (+1 regressione di R2-01); core e desktop invariati | PASS | `daafd59`, `a0c7705` |
| T5 | 05 (anche 02 e 04) | README: `--csv`, CAD con `history preview` solo anteprima; `docs/REPORT_FORMATS.md` e `docs/HISTORICAL_CLI.md` aggiornati. 04: «Importare una specifica XLSX» | PASS | `a0c7705` |
| D-07/D-08/D-15 | 02 | E2E: SIOC gennaio vuoto (baseline iniziale), gennaio e febbraio committati da soli, marzo parziale non scritto, aprile con violazioni non scritto; CAD primo trimestre 501 committato, 502 solo rivalutazione (Unknown) non scritto; LocalOnly mai scritto; `validation_start` rifiuta Full storico. Il bootstrap SIOC resta solo il gennaio vuoto del core (nessun bootstrap a metà anno: l'import continua dall'ultimo periodo, marzo dopo l'import = revisione 4 senza `initial_baseline`). T-UR-167: la prova dei file cercava due nomi in una cartella qualsiasi delle approvazioni; ora per ogni revisione apre la cartella del suo ID di invio e vi trova i quattro file di S-05 e nient'altro | PASS (locale) | |
| D-09 | 02 | E2E: senza chiave `key_missing`; archivio mancante `archive_missing` (nessuna creazione implicita); «Crea l'archivio del flusso» una volta sola (`archive_exists`); stessa risoluzione in Analisi e Storico; chiave ricordata e ricaricata dopo il riavvio senza byte della chiave nel file. Round 2 di 05 (R2-01): dopo un ripristino, una scelta o una creazione in «Chiave e archivio» Storico nomina l'archivio che legge, non più quello del flusso (`flussi.test.mjs`, `r2-01-regression-before.out`; in Windows 11 `win11-r2/out/lintra-agent-func-first/result.json`) | PASS (locale; Windows 11 in VM per R2-01) | `a0c7705` |
| D-10/D-16 | 02 | E2E: archivio SIOC importato come CAD → `archive_other_flow`, nessuno staging rimasto; annullato → nulla scritto; confermato → riepilogo (organizzazione, revisioni, record) e attivo senza riavvio; reimport → precedente conservato `storico-sioc-sostituito-<data>` byte per byte | PASS (locale) | |
