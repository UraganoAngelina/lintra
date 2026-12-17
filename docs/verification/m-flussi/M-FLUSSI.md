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

Stato della milestone: **in corso**. M-FLUSSI-01 e M-FLUSSI-02 **DONE**:
review Codex round 3 APPROVED su `3eef6cb` per M-FLUSSI-02, integrate il
16/12/2026 con il fast-forward di `integration` a `3eef6cb`, autorizzato
dall'autore, senza push. M-FLUSSI-04 **DONE**: review Codex round 1 APPROVED
su `2de97fd`, nessun rilievo, integrata il 16/12/2026 con il fast-forward di
`integration` a `2de97fd`, autorizzato dall'autore, senza push. Blocco
attivo: M-FLUSSI-05.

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
  DHCP, nessuna risposta ARP) ed è conservato nello snapshot
  `LINTRA-M-FLUSSI-05-PRETEST-20261217`, non usato per le prove.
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
| R1.5 | 02 | Full dalla GUI per SIOC e CAD (`full-sioc.png`, `full-cad.png`, «Storico aggiornato: revisione 1»); ordine dei tracciati nel report = ordine dello schema (`results_overview.by_trace`, test `analysis_full_commits_by_itself…`) | PASS (locale) | |
| R1.6 | 02 | GUI: «Mancano i file dei tracciati X» e avvio bloccato (`flussi_gui`); Rust: SIOC parziale non si prepara, CAD senza B2 → `traces_required` | PASS (locale) | |
| R1.7 | 05 | `state/cad_e2e/flussi.rs::gui_and_cli_exports_are_equivalent` (`#[ignore]`, `LINTRA_CLI_BIN`): 10 scenari sullo stesso input, ossia gli 8 LocalOnly di R1.4 (CAD A, B1, B2, C, D; SIOC 1, 2, 3) e il Full di CAD e di SIOC (R1.5). La GUI esporta via IPC reale (`report_about`, `export_prepare`, `export_execute`), la CLI con `validate` o con `history preview` (D-21) sullo stesso archivio. JSONL e CSV uguali byte per byte; riepiloghi uguali; XLSX uguale voce per voce dello ZIP. **Campi esclusi**: `started_at` ed `elapsed` del riepilogo, gli stessi valori nel foglio «Riepilogo», `docProps/core.xml` (data di creazione). `evidence/mf05/gate-parity.out` | PASS (locale) | |
| R1.8 | 02 | `tests/fixtures/{CAD,SIOC}` (37 file, `generate.py`), expected a mano in `expected.json`; `fixtures_per_flow_and_trace_give_exactly_the_hand_written_diagnostics`. Data SIOC: N.A. (nessun campo data nel sottoinsieme operativo). Revisione 1 dell'expected motivata nel file stesso (1.3 e 2.3 referenziati da condizioni) | PASS (locale) | |
| R1.9 | 02 | Full SIOC con 3.2 vuoto nel solo tracciato 3: `by_trace` = 1:0, 2:0, 3:1, `E_REQUIRED_FIELD`, nessun commit | PASS (locale) | |
| R1.10 | 02 | `robustness_of_localonly_on_both_flows` (vuoto, CRLF/LF, SIOC come CAD → `E_RECORD_LENGTH`, UTF-8 accentato) | PASS (locale) | |
| R1.11 | 02, 04 | `lintra_ui_references` sono immagini dei framework e della palette, senza questi controlli. **LACUNE MOCKUP**: «Aggiorna elenco»; riga «Archivio storico attivo» ed esito «Storico aggiornato» in Esecuzione; messaggio dei tracciati mancanti; azioni «Crea l'archivio del flusso», «Seleziona archivio storico», «Importa archivio storico» in Storico. Realizzati con i componenti e gli stili esistenti | LACUNA MOCKUP segnalata | |
| R2.1 | 05 | ASSUNTO, `843e7f7` (D-02) | ASSUNTO | `843e7f7` |
| R2.2 | 05 | Locale: P804-01…03 (`gate-npm-*.out`), 04…06 (`gate-desk-*.out`), 07 (build release con il remapping dei percorsi di `desktop.yml`), 08 `artifact_verified=true`, 09 `NATIVE_DESKTOP_SMOKE_PASS`, 10, 11 (`OK`), 12 e P807-01, P807-03: tutti exit 0 (`evidence/mf05/p80*.out`). CI `ab9ab70`: P804-13 `windows_account_data_stays_under_local_app_data_lintra ... ok` nel job MSVC (`p804-13.out`); P804-14 ricevuta di `desktop-installer.yml` (`win11/installer-receipt.json`). P807-02 in locale sullo zip Linux della CI, digest di Actions `b2ce3580…`: `EXTRACTED_SMOKE_PASS`, exit 0 (`p807-02.out`, `p807-02.json`). VM: P804-15 install 0.2.0 rilasciata → aggiornamento `ab9ab70` → disinstallazione → reinstallazione, due account, tutti PASS (`win11/out/*/result.json`, `data-s*.json`); P807-04 zip Windows della CI (digest `f3e3c25a…`): positivo exit 0, digest tutto zero rifiutato prima di estrarre (exit 1), `-InjectDialogFailure` exit 1 senza esito, 0 processi e 0 cartelle rimaste (`win11/out/lintra-agent-p807/`, `win11/admin/evidence/p807-*.json`) | PASS | `ab9ab70` |
| R2.3 | 05 | `calamine = "=0.39.0"` in `Cargo.toml`, 0.39.0 in entrambi i `Cargo.lock` (`r23-calamine.out`); `cargo build --release --locked` Linux exit 0 (`r23-build-release.out`). Windows MSVC: build `--locked` dei job Windows di `ci.yml` 50010614342 e `desktop.yml` 50010619112, verdi (`ci-remote-ab9ab70.out`) | PASS | `ab9ab70` |
| R2.4 | 05 | `objdump -p` sull'`lintra-desktop.exe` della CI (`3ff011ab…`, `BUILD.json` `source_sha` = `ab9ab70`): solo DLL di Windows (kernel32, user32, advapi32, ole32, combase, UCRT `api-ms-win-crt-*`…), nessuna `libgcc_s`, `libwinpthread`, `vcruntime` o `WebView2Loader` (`r24-dlls.out`) | PASS | `ab9ab70` |
| R2.5 | 05 | `strings -a` sullo stesso `.exe`, filtro `/home/`, `/usr/`, `CachyOS`, `runneradmin`, `<lettera>:\a\`, `alberto`: nessuna riga, grep exit 1 (`r25-strings.out`). Linux: P804-08 | PASS | `ab9ab70` |
| R2.6 | 05 | Manifesto atteso: l'installer contiene esattamente un `lintra-desktop.exe` e un redistributable WebView2 firmato `Valid` da Microsoft (ricevuta di `windows_installer_receipt.ps1`, estrazione 7-Zip sul runner, `source_sha` `ab9ab70`); installato, Program Files contiene `lintra-desktop.exe` (`beb54690…` = ricevuta) e `uninstall.exe`, HKLM 0.2.0, nessun servizio (`win11/admin/evidence/state-s6-after-reinstall.json`). Schemi incorporati: `strings` sull'eseguibile di `desktop.yml` dello stesso commit trova i profili CAD `2024-06.runtime-candidate.1` e SIOC `2026-04-20.cross-run-monthly.1`, nessun SYNTHETIC (`r26-embedded.out`). **Limite**: l'eseguibile dentro l'installer (`beb54690…`) non è stato estratto sull'host (niente 7-Zip); è lo stesso sorgente con le stesse feature, ma il controllo degli schemi è fatto sull'eseguibile dell'artefatto (`3ff011ab…`) | PASS (con il limite) | `ab9ab70` |
| R2.7 | 05 | `git diff 843e7f7..HEAD` tocca packaging e bundle incorporato (`bundles/embedded/*`, `Cargo.toml`, `package.json`, `tests/packaging_probe.py`, `xtask/src/bundle_data.rs`), percorsi dell'account (`account.rs`, `main.rs`) e dialoghi (`native_picker.rs`, `history/*`): elenco in `evidence/mf05/r27-files.out`. **RIVERIFICA MANUALE WIN 11 CONSIGLIATA** | Dichiarato | |
| R3.1 | 05 | D-20. `tests/report_exports.rs::the_three_exports_agree_on_every_fixture_of_both_flows`: 37 fixture CAD e SIOC dalla CLI; CSV = proiezione del JSONL = foglio «Errori» letto con calamine, sulle 14 colonne di DET A.2 | PASS | |
| R3.2 | 05 | Stesso test: righe di ogni export = `total_errors` = somma di `errors_by_code`, anche nel riepilogo su stdout; GUI: riepilogo uguale a quello della CLI (R1.7) | PASS | |
| R3.3 | 05 | JSON Schema `docs/reports/errors-jsonl.v1.schema.json` (Draft 2020-12). `check_exports.py`: 73 righe JSONL valide da 41 run (fixture, Full di CAD e SIOC, SYNTHETIC con identità), 7/7 rami facoltativi riempiti, 7 righe malformate rifiutate. `raw_hex` (sempre null) ed `expected` null (solo riuso cross-run) dichiarati, coperti dalla riga valida scritta a mano. Lo stesso test Rust confronta le chiavi di ogni riga con lo schema. `evidence/mf05/check-exports.out` | PASS | |
| R3.4 | 05 | `tests/csv_sink.rs::exact_rfc4180_bytes_quote_commas_quotes_and_both_newline_bytes` (virgola, virgolette, CR, LF, accenti); rilettura RFC 4180 in `quotes_accents_formulas_and_leading_zeros_stay_text_in_every_format` | PASS | |
| R3.5 | 05 | (a) calamine in ogni test di `report_exports.rs`; (b) `soffice --headless --convert-to csv`: 82 fogli convertiti, «Errori» = CSV di Lintra in 41 run; (c) `00123456`, `001.1000` testo con gli zeri; (d) nessuna formula (`=1+1` resta testo) | PASS | |
| R3.6 | 05 | Valore grezzo = byte del record alle posizioni dichiarate, padding compreso, in ogni diagnostica con campo (`check_agreement`) | PASS | |
| R3.7 | 05 | Full di CAD e SIOC: la colonna tracciato copre tutti i tracciati, nei tre formati (`gui_and_cli_exports_are_equivalent`, `history_preview_runs_the_full_of_cad_and_never_writes_the_archive`) | PASS | |
| R3.8 | 05 | 0 diagnostiche: JSONL vuoto (D-04), CSV e «Errori» con la sola intestazione (fixture `valid`) | PASS | |
| R3.9 | 05 | CLI: `an_unwritable_destination_leaves_no_report` (cartella che è un file; cartella 0o500), exit 1, nessun panic, nulla scritto. GUI: `exports::tests::a_read_only_destination_publishes_nothing_in_any_format`, `state` = `failed`, nessun ruolo pubblicato, cartella vuota | PASS (Linux) | |
| R3.10 | 05 | Come R1.7, sui tre formati | PASS (locale) | |
| R3.11 | 05 | `docs/REPORT_FORMATS.md`: al massimo 1.048.576 righe per foglio, intestazione compresa; si continua in «Errori (2)», «Errori (3)»… con la stessa intestazione (`tests/xlsx.rs`, `tests/xlsx_writer.rs`) | PASS (nota) | |
| R4.1 | 04 | «Importa XLSX» in Analisi: anteprima di foglio, tracciati, campi, byte e chiavi, tipi mancanti scelti dall'operatore, «Verifica schema», «Salva schema». `flussi_gui` (React reale, `evidence/mf04/xlsx-preview.png`, `xlsx-invalid.png`); E2E IPC `structural_xlsx_publishes_only_after_confirmation_and_validates`. Salvato in `schemas/<flusso>/<data>.struttura.<n>/flow.json` della cartella esterna (D-14) | PASS (locale, Chromium) | `2de97fd` |
| R4.2 | 04 | Una sola libreria: `StructuralWorkbook::read`, `prepare`, `StructuralPlan::publish`, `structural_import_error` (`src/schema/importer/{structural,publication}.rs`). GUI: `apps/lintra-desktop/src-tauri/src/configuration/structural.rs:79`, `:136`, `:157`; CLI: `src/cli/tooling.rs:170`, `:204`, `:228`. Nessun parsing nel renderer | PASS | `2de97fd` |
| R4.3 | 04 | Nessuna normalizzazione. CLI = libreria (`tests/structural_import.rs::cli_preview_and_confirmed_versions_match_the_library_and_leave_previous_bytes`); GUI = stessa libreria (asserzione R4.3 nell'E2E IPC); confronto diretto del `flow.json` salvato dalla GUI con quello della CLI (`evidence/mf04/r43-parity.out`) | PASS (locale) | `2de97fd` |
| R4.4 | 04 | SIOC: l'import del workbook v05 riproduce id, lunghezza del record, chiave, tipo, inizio e lunghezza di tutti i 135 campi del profilo versionato `schemas/sioc/2026-04-20.structural-minimal.2` (`sioc_matches_every_reviewed_structural_coordinate_type_and_key`). Il profilo operativo incorporato è un sottoinsieme con intervalli EXCLUDED, quindi non è il riferimento delle coordinate. CAD: **N.A.** (decisione dell'autore del 16/12): nel repository c'è solo il PDF `schemas/xlsx/2025-05-14_FLUSSO_ADI.pdf`; prova separata delle 83 coordinate PDF contro il profilo CAD in `evidence/mf04/cad-check.out` (`cad_check.py`), tutte uguali | PASS (SIOC), N.A. (CAD) | `2de97fd` |
| R4.5 | 04 | Dopo il salvataggio il renderer chiede `catalog_refresh` (D-11); il flusso compare senza riavvio, si valida un TXT conforme (`completed_valid`) e uno con il 29/02/2023 (`completed_invalid`); in Full una chiave ripetuta è `completed_invalid`; riavvio: 2 versioni; altro account: nessuna (E2E IPC e `flussi_gui`) | PASS (locale) | `2de97fd` |
| R4.6 | 04 | `rejects_bad_layout_at_the_source_cell`: intestazione mancante, foglio senza tracciati, posizioni sovrapposte, buco, lunghezza non numerica, nome duplicato, chiave assente, file corrotto, `.xls`. Per ognuno: foglio, riga e colonna attese scritte a mano, CLI con exit 1 e lo stesso messaggio della GUI (`structural_import_error`), nessun file nella cartella degli schemi, nessun panic. Oltre 64 MiB: `rejects_workbooks_over_64_mib_before_parsing` | PASS | `2de97fd` |
| R4.7 | 04 | D-19: l'import non sostituisce mai, aggiunge `<data>.struttura.<n>` col primo `n` libero. Flusso già presente: `xlsx_save` senza conferma → `IPC_INVALID_STATE`, file precedente identico byte per byte; con conferma → nuova versione, precedente invariato (E2E IPC); CLI senza `--confirm-existing` → exit 1 (test CLI); annullamento → riferimento scaduto, nulla scritto | PASS | `2de97fd` |
| R4.8 | 04 | Lettura, compilazione e scrittura sul thread `xlsx-import` (`configuration/structural.rs`, `Import::start`); il renderer interroga con `xlsx_state`. Solo il dialogo nativo resta sul thread GUI | PASS (riferimento al codice) | `2de97fd` |
| R5.1 | 02, 04, 05 | Nessuno schema SIAR, SDO/HOSPICE o COT creato o dichiarato disponibile (02: `bundles/embedded` contiene solo CAD e SIOC) | 02 PASS; 04 PASS (nessuno schema aggiunto: il workbook SDO è letto solo dal test `repeated_shifted_headers_and_integer_ids`, nulla pubblicato); 05 PASS (nessun file in `schemas/` o `bundles/`; lo schema SYNTHETIC con identità di `check_exports.py` vive solo nella cartella di output) | |
| R5.2 | 02, 04 | Coperto da R1.2 e R4.5 | PASS (locale) | |
| T1 | 05 | `cargo fmt --all -- --check`, clippy `--workspace --all-targets` default e `--all-features` con `-D warnings`, test default / all-features / no-default: 1115 / 1135 / 1115 passati, 0 falliti, 8 ignorati; desktop fmt, clippy release, test 177 passati (9 ignorati); npm 272/272 (`evidence/mf05/gate-*.out`). Su `ab9ab70` (delta: `.gitattributes` e un test): fmt exit 0, clippy `--workspace --all-targets --all-features --locked -D warnings` exit 0, test `--workspace --all-features --locked` 1135 passati, 0 falliti, 8 ignorati (`gate-*-ab9ab70.out`); CI remota completa sullo stesso SHA (T3) | PASS (locale) | `ab9ab70` |
| T2 | 05 | Nessun `panicked at` nei log dei gate e del test di parità (`grep -l` exit 1) | PASS (locale) | |
| T3 | 05 | CI remota su `ab9ab70`: `ci.yml` 50010614342 (Linux, Windows MSVC, confronto JSONL, riapertura snapshot) e `desktop.yml` 50010619112 con `installer: true` (Linux, Windows, NSIS), tutti verdi. Nel job Windows MSVC: `robustness_of_localonly_on_both_flows` (R1.10), `an_unwritable_destination_leaves_no_report` (R3.9) e il test D-21 `ok`, 348 suite ok, 0 fallite, 0 `panicked at` (`t3-windows-tests.out`). Percorsi con spazi e accenti su Windows: `cli_history` (`private bundle é`) e l'estrazione di P807-04 in Windows 11 (`Lintra prova àè`). Prima: 49832606476/49832611823 su `b4e581b` e 50007790199 su `96a729b` rossi su Windows, cause e correzioni sopra (`ci-remote-*.out`) | PASS (CI remota) | `ab9ab70` |
| T4 | 05 | D6, da `integration` `f732739`: core all-features 1131 → 1135 passati (+4 di `report_exports.rs`); desktop 176 → 177 passati e 8 → 9 ignorati (+1 sola lettura, +1 parità `#[ignore]`) | PASS | |
| T5 | 05 (anche 02 e 04) | README: `--csv`, CAD con `history preview` solo anteprima; `docs/REPORT_FORMATS.md` e `docs/HISTORICAL_CLI.md` aggiornati. 04: «Importare una specifica XLSX» | PASS | |
| D-07/D-08/D-15 | 02 | E2E: SIOC gennaio vuoto (baseline iniziale), gennaio e febbraio committati da soli, marzo parziale non scritto, aprile con violazioni non scritto; CAD primo trimestre 501 committato, 502 solo rivalutazione (Unknown) non scritto; LocalOnly mai scritto; `validation_start` rifiuta Full storico. Il bootstrap SIOC resta solo il gennaio vuoto del core (nessun bootstrap a metà anno: l'import continua dall'ultimo periodo, marzo dopo l'import = revisione 4 senza `initial_baseline`) | PASS (locale) | |
| D-09 | 02 | E2E: senza chiave `key_missing`; archivio mancante `archive_missing` (nessuna creazione implicita); «Crea l'archivio del flusso» una volta sola (`archive_exists`); stessa risoluzione in Analisi e Storico; chiave ricordata e ricaricata dopo il riavvio senza byte della chiave nel file | PASS (locale) | |
| D-10/D-16 | 02 | E2E: archivio SIOC importato come CAD → `archive_other_flow`, nessuno staging rimasto; annullato → nulla scritto; confermato → riepilogo (organizzazione, revisioni, record) e attivo senza riavvio; reimport → precedente conservato `storico-sioc-sostituito-<data>` byte per byte | PASS (locale) | |
