# Inventario locale di dati, report e temporanei

Verificato sul codice post-M9 con U-FIX-03/04, novembre 2026; righe del
desktop Tauri aggiornate con T-MIG-P7-03 (27 novembre) e T-MIG-P9-05
(4 dicembre 2026) e U-OPS-03 (11 dicembre 2026). Le colonne «corrente»
descrivono sorgenti effettivi. Su Windows l'app usa `%LOCALAPPDATA%\Lintra\config`
e `%LOCALAPPDATA%\Lintra\webview` (T-MIG-P8-04, provate con due account) e, da
U-OPS-03, `spool` e `archives` sotto la stessa radice (da U-OPS-06 anche `backups`); su Linux la radice è
`$XDG_DATA_HOME/Lintra`. Le destinazioni dei report restano quelle scelte
dall'operatore (U-OPS-04). Slint è stato rimosso in
T-MIG-P9-04: le voci «Slint» descrivono il prodotto legacy ritirato, utile solo
al rollback.

| Superficie | Percorso corrente / proprietario | Contenuto e durata effettivi | Destinazione Tauri / qualifica residua |
|---|---|---|---|
| Input selezionati | Path esplicito CLI; desktop: dialogo nativo aperto da Rust, PathBuf solo in Rust; file letto da Rust | Byte originali esterni, nessuna copia raw persistente implicita | Selezione backend, nessun file intero in JS |
| Schema/reference | Bundle esplicito, adiacente all'eseguibile o embedded; Rust registry/preparer | Cataloghi e schema, hash dei byte realmente caricati, snapshot immutabile | Statici sotto app/bundle controllato, controlli tree U-FIX-04 |
| SQLite | `--archive` esplicito; `<root>/lintra.db`, adapter Rust. Desktop: archivio scelto nel dialogo (U-CAD-03) o creato dall'app solo in `<radice>/archives/<nome>` (U-OPS-03) | Snapshot/provenienza/PK protette/metadati/fatti, persistenti | Radice per account collegata (U-OPS-03): cartella `archives` privata, archivio privato del core; un archivio esistente si apre da qualsiasi cartella privata scelta |
| Rollback journal | `<archive>/lintra.db-journal`, SQLite DELETE/EXTRA | Temporaneo transazionale/recovery; non cancellarlo manualmente | Stessa root privata; fault/reopen in G-DUR |
| SQLite temporanei | Gestione SQLite/OS, `temp_store=FILE` | Lavorazione interna, senza promessa di cancellazione fisica | Controlli OS/root e recovery, non finta transazione con i report |
| Chiave comune | CLI `--key-file` + Key ID; convenzione `hmac.key` del bundle Slint, ritirato; desktop (U-CAD-03): file scelto nel dialogo nativo aperto da Rust, con il solo Key ID dal renderer; mai input del piano né destinazione di export | 32 byte originali, provider in Rust con redazione/zeroize; nessuna rotazione | Copia per account/private bundle con continuità e custodia U-OPS-05; mai artefatto CI operativo |
| Spool CLI | ErrorSpool: NamedTempFile OS se JSONL non richiesto; altrimenti AtomicReportFile | JSONL canonico completo, può contenere valori diagnostici sensibili; close/cleanup espliciti | Spool privato della root account, senza nomi paziente; UI/core cleanup verificato |
| Spool dei diagnostici differiti | `src/engine/deferred.rs`: fino a 1 MiB in memoria, poi file temporaneo anonimo del sistema operativo (`tempfile`); solo nelle run con storico cross-run | JSONL canonico dei diagnostici che attendono la PASS2, può contenere identificativi; sparisce con l'ultimo handle, anche dopo un crash | Temp OS dell'account, nessun nome di file visibile su Linux; nessuna promessa di secure erase |
| Spool Slint (ritirato) | TempDir `lintra-analysis-*`, worker Rust; errors.jsonl e `.part` dentro la directory | Report owned dal risultato; resta vivo mentre risultati/export ne hanno ownership | `%LOCALAPPDATA%/Lintra/spool`, ownership Rust Job Manager e no cache persistente JS |
| Spool desktop Tauri | TempDir `lintra-desktop-run-*` in `<radice>/spool` (U-OPS-03; prima nel TMPDIR), Job Manager Rust (`jobs.rs` `run_spool`), anche per audit di anteprime e diff storici; `errors.jsonl` dentro la directory. Senza radice per account nessuna run parte | JSONL canonico con i valori diagnostici; directory 0700 su Unix; rimossa alla chiusura normale e quando una nuova run sostituisce il report; dopo un crash resta (D05, gestione manuale) | Osservato su Linux in [P7-03](verification/unified-post-m9/T-MIG-P7-03.md); Windows: spool nel `%TEMP%` dell'account, con ACL dell'account e permanenza dopo un kill, provati su WebView2 in [P7-08](verification/unified-post-m9/T-MIG-P7-08.md) quando stava in `%TEMP%`; da U-OPS-03 in `%LOCALAPPDATA%\Lintra\spool` con DACL protetta utente/System ([U-OPS-03](verification/unified-post-m9/U-OPS-03.md)) |
| Indici/cache risultati | Rust JsonlModel: offset su file e cache128 righe | Memoria dell'istanza, può contenere dettagli selezionati; nessun archivio globale di tutti gli errori | Paging/query Rust bounded e virtualizzazione DOM, MIG-P2/P4/P6 |
| XLSX temporanei | Il desktop Tauri passa (come faceva Slint) la directory privata del report a with_temp_dir (desktop: `report.private_root()`, cioè lo spool 0700 della run, in `<radice>/spool` da U-OPS-03, tramite `src/report/export.rs`); la CLI usa il temp OS del backend; in entrambi i casi file anonimi `tempfile_in` | Worksheet/spool necessari a constant-memory; RAII/cleanup backend | Directory privata per job, verifiche U-OPS-03/MIG-P7-03; nessuna promessa di secure erase |
| Report esportati | Path scelto dall'operatore; JSONL/CSV/XLSX e summary separati | Possono contenere dati reali autorizzati; nessuna TTL o redazione silenziosa | Default report per account; locale scrivibile libero, shared con warning/consenso U-OPS-04 |
| Report `.part` | Stessa directory della destinazione, create_new; AtomicReportFile Rust | Staging, no follow/truncate di part preesistenti; pulizia/parzialità esplicite | Eredita il confine della destinazione; non confonderlo con spool privato interno |
| Export receipt | UI ExportReceipt/ExportFailure Rust, elenco file pubblicati | Stato di singoli output, nessuna transazione globale inventata | DTO bounded e gestione parziale MIG export |
| Preflight budget | Oggetto Rust con request/hash schema/path/fingerprint; audit separato | Memoria del preflight; nel log solo contatori e scelta | Handle opaco Rust, Annulla/Procedi comunque in React, nessuna serializzazione degli oggetti interni |
| Log tecnici | Eventi fissi CLI/worker, errori tipizzati; niente log automatico di tutti i diagnostici | Non sono il report normativo; chiavi/record non stampati dal preflight | Nessuna PHI in console/devtools/log; prove sentinella/XSS/DOM in MIG-P7 |
| Configurazione | CLI flag/path; desktop: selezioni in memoria e `resource-budget.json` nella directory di configurazione per utente (Windows `%LOCALAPPDATA%\Lintra\config`, T-MIG-P8-04; Linux `app_config_dir`) | Nessun nuovo server o store di credenziali; metadati/nome file devono restare privi di identità paziente | Windows già in uso (P8-04); niente web storage persistente di dati sanitari |
| WebView/cache/browser storage | Desktop Tauri: profilo WebKitGTK `$XDG_DATA_HOME/it.lintra.desktop` (solo salt e `hsts-storage.sqlite` osservati), cache `$XDG_CACHE_HOME` con soli shader GPU; nessun web storage nei sorgenti e nel bundle | Sentinella sintetica assente da profilo, cache e log su Linux ([P7-03](verification/unified-post-m9/T-MIG-P7-03.md)); il dialogo GTK registra il percorso del file scelto in `recently-used.xbel` | Windows: profilo WebView2 in `%LOCALAPPDATA%\Lintra\webview` (T-MIG-P8-04), prova con due account in P8-04; WER e crash dump con memoria del processo, limite dichiarato |
| Backup/copie | Desktop (U-OPS-06): «Crea un backup» copia l'archivio verificato in `<radice>/backups/<nome>-AAAAMMGG-hhmmss` con `VACUUM INTO`, riapre la copia con la chiave e la confronta col contenuto dell'archivio; procedura chiusa manuale per la CLI | Copie persistenti gestite manualmente (nessuna rotazione o pulizia automatica), key bundle separato; un backup non verificato viene rimosso | Cartella `backups` e backup privati del core; upgrade 1→2 solo con prova di backup verificato (U-OPS-06); «Ripristina un backup» (U-OPS-08) copia il backup in `<radice>/archives/<nome>-ripristino-AAAAMMGG-hhmmss`, verifica tutta la storia e non scrive backup né archivi esistenti |

Root target Windows: `%LOCALAPPDATA%/Lintra`; Linux solo personale:
`$XDG_DATA_HOME/Lintra`, fallback `$HOME/.local/share/Lintra`. App e asset statici
Windows in Program Files; nessun database mutabile presso l'eseguibile.
Su Windows l'app usa `config` e `webview` sotto questa root (ACL ereditata
da `%LOCALAPPDATA%`) e, da U-OPS-03, `spool` e `archives` (da U-OPS-06 anche `backups`), create dal core
private (DACL protetta utente/System, 0700 su Linux) e mai riparate. I report
esportati vanno dove li salva l'operatore. La CLI usa i percorsi espliciti
dell'operatore.

I report normativi e il riepilogo umano CLI sono output intenzionali: possono
mostrare diagnostici o basename selezionati dall'operatore. Non sono log tecnici
anonimizzati. Non mettere identificativi paziente nei nomi di file, submission
ID o metadati; HMAC non bonifica testo libero e non cifra il report.

Nessun file operativo, archivio reale o chiave dell'autore è stato aperto per
questo inventario. Verifiche e sentinelle restano sintetiche. Non si afferma
assenza universale di PHI da ogni output o dalla WebView: le prove sono le
campagne con sentinella sintetica di P7-03 (Linux) e P7-08 (WebView2), con i
loro limiti (crash dump non provocato, WER e dump con memoria del processo).
Il mapping guida U-OPS-03/04/05/06/08 e MIG; nessun gate nativo anticipato.
Prima di usare dati reali vale la [checklist](REAL_DATA_CHECKLIST.md) di U-OPS-09.
La [gestione manuale](MANUAL_DATA_MANAGEMENT.md) documenta D05/U-OPS-07:
nessuna scadenza automatica dei dati persistenti, temporanei gestiti dal job,
nessuna riscrittura di snapshot o baseline per liberare spazio.

Fonti di codice: src/cli/{args,bundle,error_spool,command}.rs,
src/persistence/sqlite/mod.rs, src/persistence/file_security*,
src/persistence/key_file.rs, src/report/{atomic,xlsx}.rs,
apps/lintra-desktop/src-tauri/src/{main,jobs,exports,budget,native_picker}.rs
(fino a T-MIG-P9-04 anche ui/src/…, ora nel tag `slint-legacy-final`),
src/application/resource_budget.rs e src/cli/resource_budget.rs.
