# Lintra desktop

App desktop React/Tauri, GUI di riferimento dal cutover `0.1.1-rc.3`
(T-MIG-P9-03); Slint rimosso in T-MIG-P9-04. Non è una release per utenti:
la distribuzione richiede G-REL.
Manifest e lock separati; preparazione, worker LocalOnly e Full, risultati ed
export collegati alla library. Le note P5-xx sotto registrano come è stata
costruita la shell.
Shell P5-01: sezioni Analisi/Risultati/Informazioni e tema Sistema/Chiaro/Scuro
(solo di sessione). P5-02: selezione flusso, versione esplicita e tracciato
sul catalogo Rust, con piano LocalOnly creato dal servizio. P5-03: file
scelto nel dialogo nativo aperto da Rust, con anteprima del solo campione
(mai byte o path nel renderer). P5-04: formati del report XLSX/JSONL/CSV
come in Slint (XLSX e JSONL di default), solo intento: nessun writer JS.
P5-05: «Avvia analisi», progresso letto da Rust ogni 250 ms (una richiesta
alla volta, avanzamento indeterminato) ed esito; form bloccato durante il run.
Budget di risorse soft D09: file `resource-budget.json` nella directory di
configurazione per-utente (vedi `docs/RESOURCE_BUDGETS.md`), avviso con
Annulla / Procedi comunque deciso in Rust. Dati per account (U-OPS-03):
all'avvio Rust prepara `Lintra/spool`, `Lintra/archives` e `Lintra/backups` nella cartella dati
locale dell'account (`%LOCALAPPDATA%` su Windows, `$XDG_DATA_HOME` o
`~/.local/share` su Linux) con `lintra::PrivateDirectory`: create private se
mancano, rifiutate e mai riparate se esistono con permessi, proprietario o
collegamenti non sicuri. Prima di crearle Rust controlla anche `Lintra`, che
le contiene (`PrivateDirectory::verify_container`): proprietario l'account o il
sistema, nessun altro account con diritti di modifica, altrimenti la rifiuta
com'è. Gli spool delle run, dei diff e delle anteprime
storiche stanno in `spool`, non nella cartella temporanea di sistema; dopo un
crash restano lì (gestione manuale D05). P5-06: «Interrompi analisi»
finché Rust può fermare il lavoro; l'esito annullato dichiara che non c'è un
report nuovo e che un eventuale report precedente riguarda l'analisi
precedente. P5-07: Informazioni con versione, provenienza
della selezione e dell'ultimo report (da `report_about`, separate) e testo
integrale delle licenze distribuite (`public/THIRD_PARTY_NOTICES`, hash in
`assets-provenance.json`). Nessuna notice Slint: questo eseguibile non contiene
Slint (l'attribuzione `AboutSlint` stava nella UI legacy, ritirata). P5-09: «Tipo di analisi»
esplicito (Singolo tracciato / Flusso completo); in Full un file nativo per
ogni tracciato dello schema e i parametri dichiarati con il tipo dichiarato,
inviati a Rust uno alla volta. Tracciati richiesti e valori ammessi li decide
Rust (`plan_parameter_set`, `plan_prepare`); il run parte nella modalità del
piano.

M-FLUSSI-02. L'elenco dei flussi viene da Rust: CAD e SIOC incorporati, più
gli schemi della cartella esterna (quella configurata o, in mancanza, la
cartella `schemas` dei dati dell'account); a parità di flusso e versione vince
l'esterno. L'elenco si rilegge all'avvio, entrando in Analisi e con
«Aggiorna elenco», senza riavvio. Per CAD e SIOC l'analisi Full è un solo
percorso: controlli del record, fra record e tracciati e storici, sull'archivio
del flusso (`storico/storico-<flusso>` nei dati dell'account, mostrato in
Esecuzione); serve un file per ogni tracciato. Se il core lo ammette, la
revisione si scrive da sola nello storico e i file dell'approvazione vanno in
`storico/approvazioni`; una run con violazioni, parziale, Unknown o interrotta
non scrive nulla, LocalOnly non scrive mai. La chiave dello storico si sceglie
una volta in Storico e Lintra la ricorda per l'account (solo Key ID e posizione
del file). In Storico, per il flusso scelto: «Crea l'archivio del flusso»,
«Seleziona archivio storico» e «Importa archivio storico» (verifica completa,
riepilogo con organizzazioni e revisioni, conferma; l'archivio sostituito resta
conservato).

```sh
npm ci --ignore-scripts --no-audit --no-fund
npm run lint
npm test
npm run build
npm run tauri -- build --no-bundle -- --locked -j 2
```

Node e npm ammessi sono in `engines`/`.nvmrc`, con engine-strict e lifecycle
scripts disabilitati in `.npmrc`. Il lint usa le regole statiche TypeScript
unused/fallthrough; `build` include anche il typecheck strict. Nessun ESLint
aggiuntivo. `npm test` esegue i decoder IPC, verifica asset/licenze locali e la shell
(markup semantico, tema, contrasti). `tests/native_capture.py` (Hyprland
personale) e `tests/windows_capture.ps1` (sessione console Windows) producono
capture e prove di tastiera native; non sono gate CI.

L'unico comando `lintra_ipc` riceve e restituisce byte raw UTF-8: envelope e DTO
v1, massimo 1 MiB completo e profondità 32. La capability vale soltanto per la
finestra locale `main`, con ricontrollo Rust dell'origine. `app_info` porta
anche `capabilities`, la disclosure fissa di `src-tauri/src/disclosure.rs`
(U-CAD-09; dal U-REL-01 tutte le funzioni della release interna): per ogni
funzione dice se questa versione la offre e quali limiti restano aperti. Informazioni la mostra in «Funzioni e limiti»; il
renderer non decide nulla. `app_info.account_data` dice se la radice dati per
account è pronta (`ready`) o perché no (`unsafe`, `filesystem`,
`unavailable`; U-OPS-03): Analisi e Storico mostrano un avviso e Rust non avvia
run, diff né creazioni di archivi. Il registry comprende
`app_info`, `client_ready`, catalogo, configurazione e selezione esplicita,
pagine dei descrittori, `plan_create`, `plan_input_choose`,
`plan_parameter_set` e `plan_prepare`. Il worker comprende `validation_start`,
`validation_state`, `validation_progress`, `validation_cancel`,
`validation_acknowledge` e la decisione del budget soft
(`validation_budget`, `validation_budget_decide`): un thread posseduto, un solo
campione progresso, terminale conservato fino all’ack e report temporanei
legati al RunRef. La chiusura richiede cancel e attende il thread prima del
cleanup. Risultati (`results_overview`, `results_page`, `results_query`,
`results_query_state`, `report_about`) ed export (`export_prepare`,
`export_execute`, `export_state`, `export_cancel`) completano il registry,
insieme al candidato storico CAD (`history_candidate_state`,
`history_candidate_decide`, U-CAD-02, contratto
[HISTORY.md](../../docs/migration/ipc-v1/HISTORY.md)), il cui producer è la
run di U-CAD-05, e al preflight storico (`history_archive_state`,
`history_key_choose`, `history_archive_choose`,
`history_namespace_parameters`, `history_namespace_check`, U-CAD-03: chiave e
archivio scelti in dialoghi nativi, nessun percorso al client; più
`history_archive_create`, U-OPS-03: un archivio nuovo per nome, solo nella
cartella per account; `history_archive_backup`, U-OPS-06: backup verificato
dell'archivio corrente in `backups`, BACKUP-B; `history_archive_restore`,
U-OPS-08: ripristino isolato di un backup in un archivio nuovo di `archives`,
con tutta la storia verificata), e alle origini C1 e al consenso PROCEED della run
successiva (`history_origins_page`, `history_origin_attest`,
`history_origin_withdraw`, `history_omissions_state`,
`history_omissions_consent`, U-CAD-04: eventi citati per riferimento opaco e
righe, valori di correlazione solo nella conferma nativa), e alla run storica
(`history_run_traces`, `history_input_choose`, `history_run_start`,
`history_run_state`, U-CAD-05: input scelti in dialoghi nativi, worker nello
slot di validazione unico, gating del core; sezione «Storico» della GUI in
`src/History.tsx`), e all'approvazione (`history_candidate_approve`,
U-CAD-06: conferma e destinazione native, report e audit pubblicati prima
del commit CAS del core, esiti senza rollback dichiarati, in
`src-tauri/src/history/approval.rs`), e alla consultazione dello storico
(`history_read_snapshots`, `history_read_diff`, `history_read_diff_state`,
`history_read_diff_cancel`, `history_read_diff_export`,
`history_read_record`, U-CAD-07: revisioni con provenienza, diff di una
revisione calcolato da un worker con soli conteggi al client e righe
esportate nel dialogo nativo, ricerca di un record con la chiave scritta in
un dialogo nativo, sempre sull'archivio verificato e sul namespace esatto,
in `src-tauri/src/history/read.rs`);
il dispatcher è `src-tauri/src/ipc.rs`. LocalOnly e Full multi-tracciato
(P4-11, P5-09) passano dallo stesso worker; il signoff Full dell'autore è in
[T-MIG-P9-08](../../docs/verification/unified-post-m9/T-MIG-P9-08-FULL-SIGNOFF.md). Il selettore nativo conserva PathBuf in Rust; il client riceve
solo riferimenti opachi e contatori. Parametri tipizzati restano testo esatto,
anche per interi oltre il limite JavaScript. La preparazione congela schema,
mode e binding mediante i validator della library: non avvia record validation.
Nessuna operazione SQL o storia. Le API sono provate attraverso il dispatcher
reale (fuzz IPC in P7-01) e la shell React le usa per analisi, Risultati (P6)
e «Salva il report» (P6-08: dialogo, avviso e conferma per le destinazioni
condivise e writer in Rust). CSP e guard WebView2 qualificati in P1-04, XSS e
CSP offline di P7-02 restano applicati.
Su Windows, all'avvio, la finestra viene ridotta e spostata dentro la work
area del monitor (anche a 200%); su Wayland decide il compositor.

Il profilo CAD storico è incorporato nell'app con i suoi due dataset; un bundle
esterno con lo stesso flusso e la stessa versione ha la precedenza (D-12)
(`LINTRA_SCHEMA_DIR` con `CAD/2024-06.runtime-candidate.1/flow.json` e
`LINTRA_REFERENCE_DATA_DIR` con i due dataset in `data/`): se vi mancano i dataset,
con la politica `strict` la run è un errore tecnico e con l'altra politica
resta parziale e non approvabile. U-CAD-08 percorre T1/T2/T3 di due ULSS su
questo bundle attraverso il dispatcher reale (`src-tauri/src/state/cad_e2e.rs`);
i frame scambiati sono in `tests/cad-e2e-transcript.json` e
`tests/cad-e2e.test.mjs` li ripete con il client della GUI.
Lo stesso scenario guidato dalla GUI vera (`src-tauri/src/state/cad_e2e/gui.rs`):
un browser headless della famiglia Chromium apre l'intera app, e uno script
nella pagina (`tests/cad-gui/probe.ts`) clicca e scrive come l'operatore; le
richieste IPC arrivano a `AppState::handle` attraverso un ponte HTTP locale,
i dialoghi nativi li risponde il test. Test ignorato di default:

```sh
npm run build:cad-gui
LINTRA_CAD_GUI_BROWSER=/usr/bin/chromium cargo test --manifest-path src-tauri/Cargo.toml cad_gui -- --include-ignored
```

Su Windows `LINTRA_CAD_GUI_BROWSER` è il percorso di `msedge.exe`.

`--shell-smoke-test` verifica caricamento del documento e chiusura; `--smoke-test`
aspetta anche l'ack React/IPC dopo il rendering. Entrambi terminano con exit 0
e un marker fisso soltanto sul percorso riuscito. Un harness deve imporre un
timeout e isolare le directory dati della WebView. Non sono prove di release.

Font e licenza OFL sono copie byte-identiche dei file forniti per Slint, ora
nel tag `slint-legacy-final`.
Provenienza e fonti dei token in `assets-provenance.json`; palette blu/cyan
ratificata, contrasti di testo mantenuti. La baseline WebView è distinta da
Slint. Il nome nell'header è una semplice etichetta: gli artwork separati del
logo book saranno integrati nella UI di prodotto, senza ricostruire il marchio
con un font o distribuire l'intera tavola come logo. Nessuna risorsa remota.
