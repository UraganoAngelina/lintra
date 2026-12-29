# Stato unificato post-M9

Aggiornato: 2026-12-15, Europe/Rome. Un agente; task tracciate singolarmente,
sviluppo sequenziale per blocchi coerenti secondo AGENTS.md.
Autorità: [ratifica D01–D15](docs/unified-post-m9/RATIFICATION_2026-11-10.md),
[master v1.0](docs/unified-post-m9/MASTER_PLAN_UNIFICATO.md) e
[grafo completo](docs/unified-post-m9/DEPENDENCY_GRAPH.json).
Consuntivo storico separato: **140/140 DONE**, QG-8/M9 invariati.

Conteggio unificato: **128/128 DONE;0 rimanenti** (0U-*; 89/89 T-MIG DONE).
Le rimanenti comprendono le task avviate, sospese e bloccate; nessun gate
pendente viene contato come task conclusa.

Gate correnti: G-U0 PASS documentale; G-HARD PASS nativo su cb70bee/
CI42990775714; G-SIOC0 PASS documentale; G-MIG-0 PASS governance.
G-DUR PASS software su3aa0d14/CI43078048297; hardware NOT_TESTED_HARDWARE.
G-MIG-1 PASS/GO tecnico piattaforme: dossier P1-02/03/04/05/07 e decisioneP1-06.
G-MIG-2 APPROVED design, ratifica autore15/11 sul pacchetto45fce38.
G-MIG-3 PASS: CI desktop43758529844 e step QG-1/2/3 nativi della CI43758531087 su ce344d4.
G-MIG-4 PASS: [checkpoint P4](docs/verification/unified-post-m9/G-MIG-4.md), CI44706977518 e desktop44706949307 su 1ab34d8.
G-MIG-5 PASS: [gate P5-08](docs/verification/unified-post-m9/T-MIG-P5-08.md), galleria UX approvata dall'autore, CI45394234948 e desktop45394240320 su 3057a02.
G-MIG-6 PASS: [checkpoint P6](docs/verification/unified-post-m9/G-MIG-6.md), CI45981634381 e desktop45981639165 su 3b21cce; Windows 11 VM MSVC e catture P6 10/10; evidenze 002cba6.
G-MIG-7 PASS per decisione dell'autore del 1/12: [gate P7-08](docs/verification/unified-post-m9/T-MIG-P7-08.md), CI46632946691 e desktop46632953655 su 51d56d9; Windows 11 VM MSVC/WebView2 e Linux; intervalli di frame Windows esclusi dall'autore (NOT_MEASURED, VM senza GPU).
G-MIG-8 PASS: [gate P8-08](docs/verification/unified-post-m9/G-MIG-8.md), CI47133309429 e desktop47133317441 (installer) su 2edfe80; Windows 11 VM (installer, due account) su eseguibile precedente per decisione dell'autore; backup pre-upgrade non applicabile per decisione dell'autore.
G-MIG-9 PASS: [gate P9-07](docs/verification/unified-post-m9/G-MIG-9.md), CI47354773784 e desktop47354781681 (installer) su 39c1ffa, app 0.1.1-rc.5; firme LocalOnly (P9-01) e Full (P9-08, riusata per decisione dell'autore); limiti nel gate. Migrazione tecnica conclusa, non distribuzione.
G-CADUI0 PASS documentale di scope: [U-CAD-01](docs/verification/unified-post-m9/U-CAD-01.md), review Codex round 2 APPROVED su b02ea6c; non prova lo storico nella GUI.
G-CADUI1..3 PASS con limiti: [gate U-CAD-09](docs/verification/unified-post-m9/G-CADUI3.md), CI48775290187 e desktop48775295451 (installer) su 1817f8b; Windows 11 dalla VM di U-CAD-08 su 4184d15; review Codex round 1 APPROVED. Non qualifica distribuzione né dati reali.
G-OPS1 PASS con limiti: [U-OPS-03](docs/verification/unified-post-m9/U-OPS-03.md) con [U-OPS-04](docs/verification/unified-post-m9/U-OPS-04.md) e [U-OPS-05](docs/verification/unified-post-m9/U-OPS-05.md); CI48815502611 e desktop48815508721 (installer) su b24a90f, VM Windows 11 con due account; review Codex round 2 APPROVED. Non qualifica backup/restore (G-OPS2), dati reali né distribuzione.
G-OPS2 PASS con limiti per decisione dell'autore del 14/12: [U-OPS-06](docs/verification/unified-post-m9/U-OPS-06.md) (backup) e [U-OPS-08](docs/verification/unified-post-m9/U-OPS-08.md) (restore isolato), U-OPS-01…08 DONE; nessuna prova backup/restore sulla VM Windows 11 né su dati reali.
G-PERF PASS per decisione dell'autore del 14/12: [U-PERF-01](docs/verification/unified-post-m9/U-PERF-01.md) e [U-PERF-02](docs/verification/unified-post-m9/U-PERF-02.md), CI49315314237 e desktop49315323509 su 889b98c; review Codex round 3 APPROVED. Limiti: Windows solo nella VM (n=1), nessun Windows 11 fisico, SIOC non misurato; non fissa soglie né autorizza ottimizzazioni.
G-REAL per decisione dell'autore del 14/12: modello disponibile, PASS documentale ([checklist](docs/REAL_DATA_CHECKLIST.md) e oracolo di [U-OPS-09](docs/verification/unified-post-m9/U-OPS-09.md), review Codex round 2 APPROVED su 949e35e); non applicabile con dati sintetici; per un uso reale specifico è soddisfatto solo con la checklist chiusa e le condizioni verificate come attuate, mai attestato dal progetto. Nessuna checklist compilata nel repository.
G-SIOC1 PASS con limiti per decisione dell'autore del 15/12: [U-NORM-04](docs/verification/unified-post-m9/U-NORM-04.md), CI49358760123 su 7624533 (core) e desktop49513645618 su c8392c5; review Codex round 4 APPROVED su d0b162f. Limiti: dati sintetici; nessun volume SIOC rappresentativo né misura di prestazioni; confronto solo con l'archivio scelto; 4.1/4.2 fuori dal flusso operativo (li invia solo Azienda Zero), logica nel profilo padre cross-run.1; join storico 4.2→4.1 non risolto; nessuna qualifica Windows 11 né dell'installer; distribuzione subordinata a G-REL.
G-REL in attesa della firma dell'autore: U-REL-01 e [U-REL-02](docs/verification/unified-post-m9/U-REL-02.md) DONE, componenti G-MIG-9, G-CADUI3, G-SIOC1, G-OPS2 e G-DUR positivi con limiti, installer 0.2.0 1cb9f407 provato in VM Windows 11 con due account (review Codex round 1 APPROVED su 642d91d).
Milestone M-FLUSSI («flussi cablati + import GUI», fuori dal piano unificato 128/128; piano dell'autore in PIANO_FINALE, dossier [M-FLUSSI](docs/verification/m-flussi/M-FLUSSI.md)): M-FLUSSI-01 (inventario F0, review round 3 APPROVED su d9dc355) e M-FLUSSI-02 (CAD e SIOC incorporati, catalogo per flusso e versione aggiornabile senza riavvio, Full di CAD/SIOC in Analisi con commit automatico D-15, archivio per flusso e import; review round 3 APPROVED su 3eef6cb) DONE e integrate il 16/12 (fast-forward a 3eef6cb). M-FLUSSI-04 (import XLSX strutturale dalla GUI e dalla CLI, layout regionale SIOC/SDO, sempre una nuova versione con conferma; review round 1 APPROVED su 2de97fd) DONE e integrata il 16/12 (fast-forward a 2de97fd). M-FLUSSI-05 (export coerenti GUI/CLI con `--csv`, Full di CAD dalla CLI solo anteprima, qualifica dell'installer Windows nella VM Windows 11 e CI remota sulla stessa revisione; review round 3 APPROVED sul candidato a0c7705) DONE e integrata il 17/12 (fast-forward a f85fc32). M-FLUSSI-07 (i sette rilievi aperti dopo 04 e 05: budget con BOM, percorsi e cache della build Windows, gara in un test, nome dell'archivio scelto, versione in Informazioni, conferma dell'import senza bundle; review round 1 APPROVED su d53dcfe) DONE e integrata il 18/12 (fast-forward a ae301bf). Milestone conclusa con i limiti dichiarati nel dossier (R1.11 LACUNA MOCKUP, R2.1 ASSUNTO, R2.2 NON VERIFICATO sul candidato finale per l'estrazione degli ZIP, R2.7 riverifica manuale Win 11 consigliata, R4.4 N.A. per CAD); G-REL 0.2.0 resta rimandato, nessuna versione o tag.
G-OPS0 e G-REL:
NOT_VERIFIED. Prove Win11/offline/due desktop e scale osservate distinte dalla
CI Windows Server; VM ripristinata/spenta. Non è un gate di distribuzione.
G-REAL riguarda autorizzazioni effettive per specifici dati, non presunte.
CI antecedenti non qualificano nuovi delta runtime.

| ID | Prerequisiti | Stato | File / evidenze | SHA / verifiche e CI | Gate / blocchi |
|---|---|---|---|---|---|
| U-GOV-01 | — | DONE | [Dossier](docs/verification/unified-post-m9/U-GOV-01.md) | 8e6bc55; Baseline 7e2ff155; CI42789338814 af3bccc Linux/Windows success | Acceptance documentale PASS; G-U0 aggregato PASS alla chiusura 04 |
| U-GOV-02 | U-GOV-01 | DONE | [Dossier](docs/verification/unified-post-m9/U-GOV-02.md) | bf86511; Matrice fonti storiche/correnti, nessun delta runtime | Acceptance documentale PASS; G-U0 aggregato PASS alla chiusura 04 |
| U-GOV-03 | U-GOV-02 | DONE | [Dossier](docs/verification/unified-post-m9/U-GOV-03.md) | 2cd4bdf; Ratifica, 140 fonti fedeli, 39+89 prompt sincronizzati | Acceptance documentale PASS; G-U0 aggregato PASS alla chiusura 04 |
| U-GOV-04 | U-GOV-03 | DONE | [Dossier](docs/verification/unified-post-m9/U-GOV-04.md) | Cronologia dossier; Validatore: 128 nodi, dipendenze e fonti; nessun delta runtime | Acceptance documentale PASS; G-U0 aggregato PASS alla chiusura 04 |
| U-FIX-01 | U-GOV-01 | DONE | [Dossier, log nativi e digest](docs/verification/unified-post-m9/U-FIX-01.md) | 4c169cd; Linux38 pass/4 ignored; CI42823787199 success, regressioni 3 volte per OS verificate | Acceptance PASS; G-HARD PASS su CI42990775714 |
| U-FIX-02 | U-GOV-03 | DONE | [Dossier, contratto e log](docs/verification/unified-post-m9/U-FIX-02.md) | 52ec340; Linux 18 pass/1 ignored; delta solo documentale, CI nuova non richiesta | Acceptance PASS; G-HARD PASS su CI42990775714 |
| U-FIX-03 | U-GOV-03 | DONE | [Budget backend/CLI e CI nativa](docs/verification/unified-post-m9/U-FIX-03.md) | 4864c34/539b9bc sorgenti identici; locale1073pass/7ignored; CI42829144043 success, nuovi oracle 3 volte/OS | Acceptance backend/CLI PASS; G-HARD PASS; React budget in MIG-P5-05 |
| U-FIX-04 | U-GOV-03 | DONE | [Tree controllata e qualifica nativa](docs/verification/unified-post-m9/U-FIX-04.md) | cb70bee;CI42990775714 success, test ACL Windows3 volte;1096 pass locali | Acceptance PASS; G-HARD PASS |
| U-FIX-05 | U-GOV-02 | DONE | [Ignored e confronto fonte](docs/verification/unified-post-m9/U-FIX-05.md) | 539b9bc; due ignored espliciti pass, workbook SHA oracle confermato; nessun delta runtime | Acceptance PASS; G-HARD PASS su CI42990775714 |
| U-OPS-01 | U-GOV-03 | DONE | [Modello uso interno](docs/verification/unified-post-m9/U-OPS-01.md) | Scope ratificato; documenti soltanto, provisioning Tauri ancora da qualificare | Acceptance di scope PASS; G-OPS0 aggregato NOT_VERIFIED |
| U-OPS-02 | U-OPS-01 | DONE | [Inventario dati/report/spool](docs/verification/unified-post-m9/U-OPS-02.md) | Riscontri statici dei percorsi attuali, target Tauri separati; nessun delta runtime | Acceptance inventario PASS; G-OPS0 tecnico ancora NOT_VERIFIED |
| U-OPS-03 | U-OPS-02 | DONE | [Permessi OS e continuità file locali](docs/verification/unified-post-m9/U-OPS-03.md) | Decisioni dell'autore 11/12: radice per account `Lintra` (`%LOCALAPPDATA%`, `$XDG_DATA_HOME`) con `spool` e `archives` privati tramite le API core additive `PrivateDirectory::provision` e `verify_container` (contenitore `Lintra` controllato, rifiuto senza riparazione); spool di run, anteprime e diff spostati lì, nessun ripiego sulla temp di sistema; `history_archive_create` solo in `archives`; `app_info.account_data` e avviso in Analisi/Storico; f0944f7, fcd08b4, 58e2a00, b24a90f, 3af91a4; CI48815502611 e Desktop48815508721 (installer) success su b24a90f; VM Win11 due account PASS (round 1); review Codex round 1 CHANGES (R1-01, R1-02), round 2 APPROVED | Acceptance PASS; **G-OPS1 PASS con limiti** |
| U-OPS-04 | U-OPS-02 | DONE | [Policy Rust e integrazione export](docs/verification/unified-post-m9/U-OPS-04.md) | 3aa0d14;CI43078048297 SUCCESS,7job;SMB/drive mappato Windows e suite Linux PASS | Acceptance backend/CLI/Slint PASS;G-OPS1 aggregato attende03;React in MIG |
| U-OPS-05 | U-OPS-01 | DONE | [Custodia e drill sintetici](docs/verification/unified-post-m9/U-OPS-05.md) | 556c5c6;18pass, file32B/copia corretta/KeyMismatch/restore/sentinelle; crypto invariata | Acceptance provider/runbook PASS; G-OPS1 aggregato NOT_VERIFIED |
| U-OPS-06 | U-OPS-03, U-OPS-05 | DONE | [BACKUP-B manuale consistente](docs/verification/unified-post-m9/U-OPS-06.md) | Decisioni dell'autore 11/12: BACKUP-B implementato e fatto dall'app. Core `SQLitePersistenceAdapter::backup` (`VACUUM INTO` transazionale in una cartella prenotata in modo atomico, mai dentro l'archivio; riapertura con la chiave; digest logico uguale; rimozione se non verificato) e prova `VerifiedBackup` obbligatoria per `upgrade_storage_v1_to_v2` (`BackupRequired` senza scrivere). Desktop: `Lintra/backups`, IPC `history_archive_backup`, «Crea un backup». 746d82a, 871bdd0, 52901b9, 3fd40b7; CI48848932032 e Desktop48848937871 success su 52901b9; review Codex round 1 CHANGES (R1-01, R1-02 MAJOR), round 2 APPROVED; R2-01 MINOR rinviato a U-OPS-08 | Acceptance PASS; G-OPS2 NOT_VERIFIED (U-OPS-08 mancante) |
| U-OPS-07 | U-OPS-01, U-OPS-02 | DONE | [Gestione manuale e conservazione](docs/verification/unified-post-m9/U-OPS-07.md) | D05 documentata con riscontri su archive/report/spool; delta solo documentale | Acceptance gestione manuale PASS; G-OPS2 tecnico NOT_VERIFIED |
| U-OPS-08 | U-OPS-06 | DONE | [Restore isolato](docs/verification/unified-post-m9/U-OPS-08.md) | Decisioni dell'autore 11/12: ripristino dall'app con verifica di tutta la storia. Core `SQLitePersistenceAdapter::restore` (backup aperto in sola lettura con la chiave, journal attivo rifiutato senza toccarlo, copia BACKUP-B in una cartella nuova prenotata in modo atomico, `verify_history` su namespace, revisioni consecutive, sorgenti, record, manifest, fatti, colonna delle identità e indice `latest`, rimozione se non verificata) e correzione R2-01 di U-OPS-06. Desktop: IPC `history_archive_restore`, «Ripristina un backup» in `Lintra/archives/<nome>-ripristino-<data>`. 588bdf1, 1af6305, 738e357, a43d9d6; CI48903440411 e Desktop48903444415 success su 738e357; review Codex round 1 CHANGES (R1-01, R1-02, R1-03 MAJOR), round 2 APPROVED | Acceptance PASS; G-OPS2 NOT_VERIFIED: tutte le task DONE, qualifica del gate in attesa della decisione dell'autore |
| U-OPS-09 | U-OPS-03, U-OPS-04, U-OPS-05, U-OPS-07, U-OPS-08 | DONE | [Checklist dati reali e oracolo](docs/verification/unified-post-m9/U-OPS-09.md) | 2944867, 949e35e; solo documentazione e oracolo (5/5 controlli, 5/5 mutazioni); prodotto invariato da 889b98c, CI non rieseguita; review Codex round 1 CHANGES (R1, R2 MAJOR; R3 MINOR), round 2 APPROVED | Acceptance PASS; G-REAL PASS documentale, non applicabile ai sintetici, con dati reali solo a checklist chiusa |
| U-NORM-01 | U-GOV-03 | DONE | [PK e deferred inventariati](docs/verification/unified-post-m9/U-NORM-01.md) | 10dc66b;1 oracle pass;5 tuple identiche .1/.2/FROZEN/component;83+70+3 deferred | G-SIOC0/1 NOT_VERIFIED; D11 enforcement resta richiesto |
| U-NORM-02 | U-NORM-01 | DONE | [Freeze dataset D12](docs/verification/unified-post-m9/U-NORM-02.md) | Otto fonti con hash/versioni;12 assenze SIOC dichiarate definitive; nessun sourcing o delta runtime | Acceptance inventario PASS; G-SIOC0/1 NOT_VERIFIED |
| U-NORM-03 | U-NORM-01, U-NORM-02, U-NORM-05 | DONE | [Servizio normativo e profilo](docs/verification/unified-post-m9/U-NORM-03.md) | cb70bee;1096 pass/7 ignored;CI42990775714 success,21 oracle3 volte per OS | Acceptance backend PASS; G-SIOC1 PASS con limiti alla chiusura di U-NORM-04 |
| U-NORM-04 | U-NORM-03 | DONE | [Golden cross-run e flusso SIOC operativo](docs/verification/unified-post-m9/U-NORM-04.md) | profilo operativo SIOC tracciati 1–3 (DEC-SIOC-SCOPE-01), preflight e budget cross-run, run e consultazione SIOC nel desktop, PK ripetuta in seconda passata; c8392c5+d0b162f; CI49358760123 (core, 7624533) e desktop49513645618 (c8392c5) success; review Codex round 4 APPROVED | G-SIOC1 PASS con limiti (dati sintetici, 4.1/4.2 fuori dal flusso, join 4.2→4.1 aperto, nessun Windows 11/installer); G-REL aperto |
| U-NORM-05 | U-NORM-01 | DONE | [Addendum autore e oracle](docs/verification/unified-post-m9/U-NORM-05.md) | DEC-SIOC-HIST-02-A01; fonte C20/C18 e PK4.19.1 confermata; check piano locale | G-SIOC0 documentale PASS; G-SIOC1 PASS con limiti alla chiusura di U-NORM-04 |
| U-UI-01 | U-GOV-04 | DONE | [Ponte 89 MIG/post-audit](docs/verification/unified-post-m9/U-UI-01.md) | Overlay master §6, sorgenti76fa08a distinti dalla HEAD/CI; controlli grafo/documenti | Acceptance ponte PASS; G-MIG-0 PASS governance |
| U-UI-02 | T-MIG-P9-07 | DONE | [Scorecard e handoff CAD](docs/verification/unified-post-m9/U-UI-02.md) | scorecard delle 16 righe di parità su 39c1ffa (LocalOnly P9-01, Full P9-08/P9-06, installer rc.5 offline in Windows 11); handoff a CAD da validate_snapshot (nessuna operazione storica nell'IPC); oracle scorecard_oracle.py, 7 controlli; solo documentazione; f08323b; review Codex round 2 APPROVED | Acceptance PASS; non collega-ready: G-CADUI0..3, G-SIOC1, G-OPS, G-REL aperti |
| U-CAD-01 | U-UI-02, U-OPS-02 | DONE | [Scope storico Tauri](docs/verification/unified-post-m9/U-CAD-01.md) | analisi, nessun file di prodotto; producer validate_snapshot, funzioni library con replay ed esito incerto, permessi invariati; sonda compilata con le feature dell'app, oracle 5/5, 36 citazioni; 3 test del core PASS; 84bd4d7, b02ea6c; review Codex round 2 APPROVED; CI NOT_RUN | Acceptance PASS; G-CADUI0 PASS documentale di scope |
| U-CAD-02 | U-CAD-01 | DONE | [DTO storici e preview non forgiabile](docs/verification/unified-post-m9/U-CAD-02.md) | handle opaco del candidato nel backend (history.rs) con ritiro al termine del worker, DTO versionati history_candidate_state/decide (HISTORY.md), client TS; producer in U-CAD-05; desktop 110 PASS, clippy, build, smoke Wayland, Node 211 PASS; dc0ca2a, a1965cc; review Codex round 2 APPROVED; CI remota NOT_RUN | Acceptance PASS; G-CADUI1 NOT_VERIFIED (aggregato con U-CAD-03/04) |
| U-CAD-03 | U-CAD-02, U-OPS-05 | DONE | [Preflight archivio, chiave e namespace](docs/verification/unified-post-m9/U-CAD-03.md) | API core in sola lettura preflight_snapshot; 5 operazioni additive (HISTORY.md), chiave e archivio da dialoghi nativi Rust, nessun percorso al client, nessuna creazione di archivi; file chiave mai input ordinario né destinazione dell'export, anche via hard link (identità Windows nel core) e durante un export (`IPC_BUSY`); desktop 115 PASS, clippy, build, smoke Wayland, Node 214 PASS; prova mirata Windows 11 su fd032c4 PASS; 9bc207c…ee68313; review Codex round 5 APPROVED; CI remota NOT_RUN | Acceptance PASS; G-CADUI1 NOT_VERIFIED (aggregato con U-CAD-04) |
| U-CAD-04 | U-CAD-03 | DONE | [Origini C1, omissioni e consenso](docs/verification/unified-post-m9/U-CAD-04.md) | Decisioni dell'autore 7/12: elenco degli eventi senza origine dalla stessa run (`validate_snapshot_with_missing_origins`, `MissingHistoricalOrigin::attest`), riconoscimento nella conferma nativa Rust con valori escapati; 5 operazioni additive (HISTORY.md), correlazione mai nel JS, documento non regolare rifiutato prima dell'apertura, riferimenti rinnovati a ogni pubblicazione, consenso PROCEED sulle tracce assenti calcolate da Rust e mai Complete; desktop 120 PASS, clippy, build, smoke, Node 216 PASS; 557ed5c, 9762137; review Codex round 2 APPROVED; CI remota NOT_RUN | Acceptance PASS; G-CADUI1 NOT_VERIFIED (run e pannello con U-CAD-05) |
| U-CAD-05 | U-CAD-04 | DONE | [Preview e gating Unknown/Partial](docs/verification/unified-post-m9/U-CAD-05.md) | Decisioni dell'autore 9/12: nessuna approvazione prima di U-CAD-06 (solo abbandono, il worker non scrive), input storici separati dal piano, politica dei dati di riferimento scelta a ogni run, sezione «Storico» nella GUI; producer della run nello slot di validazione unico, la run finisce con il suo job (`terminal`), gating del core (solo `Preview` è un candidato), D09 anche sul percorso storico (`historical_resource_preflight`, ricontrollo `verify_unchanged`), fine tecnica mostrata e report precedente conservato; 4 operazioni additive (HISTORY.md), API core additive; core 1076, desktop 132, Node 227 PASS, clippy, build, smoke; 9e75167, c1fafd2; review Codex round 2 APPROVED; CI remota NOT_RUN | Acceptance PASS; G-CADUI2 NOT_VERIFIED (con U-CAD-06) |
| U-CAD-06 | U-CAD-05, U-OPS-04 | DONE | [Review esatta e CAS commit](docs/verification/unified-post-m9/U-CAD-06.md) | Decisioni dell'autore 9/12: export nativo nel callback di `approve_reviewed` (report, riepilogo, diff e riepilogo di audit, regole U-OPS-04, file atomici, nessun commit se uno fallisce), dopo `NotPublished` nuova decisione esplicita senza tentativi automatici; `history_candidate_approve`, `approval` in `history_run_state`, esiti del core senza rollback dichiarati, CAS testato con due istanze, approvazione fallita o incerta come errore tecnico del job, documenti attestati protetti come destinazioni; nessuna modifica al core; core 1076, desktop 143, Node 232 PASS, clippy, build, smoke; b734e46, 52891ef, efa5ada; review Codex round 3 APPROVED; CI remota NOT_RUN | Acceptance PASS; G-CADUI2 NOT_VERIFIED (con U-CAD-07) |
| U-CAD-07 | U-CAD-06 | DONE | [History read/diff e isolamento account](docs/verification/unified-post-m9/U-CAD-07.md) | Decisioni dell'autore 9/12: diff di una revisione approvata come audit del core sullo storico precedente (`prepare_committed`, nuova query di porta `lookup_identity_occurrence_before`), al renderer solo conteggi, righe con export nativo; provenienza per revisione e ricerca di un record con la chiave scritta in un dialogo nativo Rust (GTK; Win32 verificato solo per tipi); letture solo sull'archivio verificato e sul namespace esatto, radice per account a U-OPS-03; 6 operazioni additive `history_read_*` e flag `namespace` dei parametri (HISTORY.md), API core additive; identità degli input letti conservate per l'istanza come destinazioni protette, storico e diff legati alla linea selezionata, pagina ferma alla generazione riportata; core 1081, desktop 149, Node 242 PASS, clippy, build, smoke; 2c59990, 10dce03; review Codex round 2 APPROVED; CI remota NOT_RUN | Acceptance PASS; G-CADUI2 NOT_VERIFIED (task tutte DONE; qualifica del gate da decidere) |
| U-CAD-08 | U-CAD-07 | DONE | [End-to-end T1/T2/T3 cross-OS](docs/verification/unified-post-m9/U-CAD-08.md) | Test end-to-end sul profilo CAD83 operativo attraverso `AppState::handle` con dialoghi nativi scriptati: ULSS 501 e 502, C1 (Unknown poi violazione con origine attestata), L1 (T2 senza record, T3 senza iniziale non approvabile), quattro file per approvazione, errori, riavvio sullo stesso archivio, replay; 156 frame in `tests/cad-e2e-transcript.json` ripetuti dal client della GUI (`cad-e2e.test.mjs`); fixture CAD83 condivisa in `tests/support/cad83_records.rs`; round 1 senza file di prodotto; CI locale Linux e comandi del job Windows di `desktop.yml` in VM Windows 11 PASS su 7f29812 (rework R1-01); round 2 (R2-01): scenario guidato dall'app React vera, corretti lo stato vuoto di `history_run_state` senza `approval` e il polling di `useHistory` che lasciava la run «in corso»; test GUI PASS su Linux (Chromium) e VM Windows 11 (Edge) su 4184d15; core 1081/1089/1081, desktop 151, Node 243 PASS, clippy, build, smoke; 7f29812, c69fefd, 4184d15, 00aad6a; review Codex round 3 APPROVED; CI remota NOT_RUN | Acceptance PASS; G-CADUI3 NOT_VERIFIED (con U-CAD-09) |
| U-CAD-09 | U-CAD-08 | DONE | [Gate CAD UI finale](docs/verification/unified-post-m9/U-CAD-09.md) | Decisioni dell'autore 11/12: disclosure nell'app (`disclosure.rs`, campo additivo `capabilities` di `app_info`, decoder stretto, sezione «Funzioni e limiti» in Informazioni; SIOC cross-run dichiarato non disponibile, nessuna certificazione), readiness per funzione e qualifica di G-CADUI1..3 in [G-CADUI3.md](docs/verification/unified-post-m9/G-CADUI3.md), push del solo branch con CI e installer; `serde_json` 1.0.157 per RUSTSEC-2026-0649/0650/0659; bundle del test CAD83 in una cartella privata (rifiutato con SharedMutation sul runner Windows); CI48775290187 e Desktop48775295451 (installer) success su 1817f8b; core 1081/1089/1081, desktop 154, Node 245 PASS; Windows 11 dalla VM di U-CAD-08; cbe461e, 8fe9933, 1817f8b, d86d86f; review Codex round 1 APPROVED (R1-01 documentale recepito nel gate) | Acceptance PASS; G-CADUI1..3 PASS con limiti |
| U-PERF-01 | U-GOV-02 | DONE | [Volumi aggregati e oracle](docs/verification/unified-post-m9/U-PERF-01.md) | Fonte anonima CAD187926 record;conteggi/larghezze/byte verificati;SIOC non calibrato;solo documenti | Acceptance analisi PASS;G-PERF aggregato NOT_VERIFIED,misure end-to-end in02 |
| U-PERF-02 | U-PERF-01, T-MIG-P7-08 | DONE | [Profiling end-to-end e bridge](docs/verification/unified-post-m9/U-PERF-02.md) | Codice 008a884 (CLI con buffer) e 889b98c (consenso PROCEED); evidenze 8446561; CAD83 canonico e variante su Linux n=3 e VM Windows 11 n=1; CI49315314237 e desktop49315323509 success | Review Codex round 3 APPROVED; G-PERF PASS per decisione dell'autore |
| U-REL-01 | U-UI-02, U-CAD-09, U-NORM-04, U-OPS-08 | DONE | [Scope della distribuzione interna](docs/verification/unified-post-m9/U-REL-01.md) | app desktop 0.2.0 (core 0.1.1-rc.3), disclosure di tutte le funzioni con i limiti, note di rilascio, registro P0/P1, installer 0.2.0 1cb9f407 in lintra-releases/desktop-0.2.0; 843e7f7+c62ae1a; CI49531766137 e desktop49523755387 (installer) success; review Codex round 1 APPROVED, R1-01 MINOR recepito | Nessun P0/P1 di prodotto; P1 di qualifica Windows 11 aperto (U-REL-02); G-REL NOT_VERIFIED, nessuna distribuzione |
| U-REL-02 | U-REL-01, U-OPS-06, U-REL-03 | DONE | [NSIS per macchina, aggiornamento e disinstallazione conservativi](docs/verification/unified-post-m9/U-REL-02.md) | installer 0.2.0 1cb9f407 (exe 54e922c1) in VM Windows 11 offline, due account standard: Full, chiave, archivio, run CAD approvata, ricerca del record, backup e ripristino; 16 file di dati identici attraverso update a 0.2.1-rc.1, uninstall e reinstall; oracle check_evidence.py; solo documentazione, prodotto = 843e7f7 (CI49531766137 e desktop49523755387); 642d91d; review Codex round 1 APPROVED | P1 Windows 11 chiuso da evidenze; G-REL NOT_VERIFIED fino alla firma dell'autore |
| U-REL-03 | U-OPS-01, U-FIX-01 | DONE | [Sync report e crash/reopen manifest](docs/verification/unified-post-m9/U-REL-03.md) | 3aa0d14;CI43078048297 SUCCESS,7job;kill/fault/reopen3volte per OS,permessi Linux e path Windows PASS | G-DUR PASS software;hardware NOT_TESTED_HARDWARE |
| T-MIG-P0-01 | U-UI-01 | DONE | [Baseline post-audit qualificata](docs/verification/unified-post-m9/T-MIG-P0-01.md) | cb70bee;CI42990775714 success7 job;HEAD documentale42620cf con520 input runtime identici | G-MIG-0 PASS governance; prove UI/runtime successive separate |
| T-MIG-P0-02 | T-MIG-P0-01 | DONE | [Matrice corrente/storia](docs/verification/unified-post-m9/T-MIG-P0-02.md) | Baselinecb70bee qualificata;22 discrepanze riconciliate senza riaprire140 task | G-MIG-0 PASS governance; prove UI/runtime successive separate |
| T-MIG-P0-03 | T-MIG-P0-02 | DONE | [ADR N-24 recepita](docs/verification/unified-post-m9/T-MIG-P0-03.md) | ADR-MIG-001;autore10 novembre,recepimento11;ARCH/DET/N-24 allineati | G-MIG-0 PASS governance; prove UI/runtime successive separate |
| T-MIG-P0-04 | T-MIG-P0-03 | DONE | [Scope e parità obbligatoria](docs/verification/unified-post-m9/T-MIG-P0-04.md) | D01/DEC-MIG-07 recepite;16 capability e stato reale; codice invariato | G-MIG-0 PASS governance; prove UI/runtime successive separate |
| T-MIG-P0-05 | T-MIG-P0-03 | DONE | [ADR OS e offline](docs/verification/unified-post-m9/T-MIG-P0-05.md) | ADR-MIG-002,D14/DEC-MIG-02 recepite;policy core/CLI invariata | G-MIG-0 PASS governance; prove UI/runtime successive separate |
| T-MIG-P0-06 | T-MIG-P0-03 | DONE | [Policy e threat model](docs/verification/unified-post-m9/T-MIG-P0-06.md) | ADR-MIG-003/004,policy autore recepita;test attacco/runtime futuri espliciti | G-MIG-0 PASS governance; prove UI/runtime successive separate |
| T-MIG-P0-07 | T-MIG-P0-04, T-MIG-P0-05 | DONE | [Brief UX e budget misurabili](docs/verification/unified-post-m9/T-MIG-P0-07.md) | Copper Ledger esteso,stati/viewport/a11y e protocollo;nessun tempo DEC-14 inventato | G-MIG-0 PASS governance; prove UI/runtime successive separate |
| T-MIG-P0-08 | T-MIG-P0-01, T-MIG-P0-02, T-MIG-P0-03, T-MIG-P0-04, T-MIG-P0-05, T-MIG-P0-06, T-MIG-P0-07 | DONE | [Gate G-MIG-0](docs/verification/unified-post-m9/T-MIG-P0-08.md) | ADR/evidenze/prerequisiti verificati;cb70bee CI42990775714 positiva | G-MIG-0 PASS governance; ingressoP1 autorizzato |
| T-MIG-P1-01 | T-MIG-P0-08 | DONE | [Spike nativo React/Tauri Linux](docs/verification/unified-post-m9/T-MIG-P1-01.md) | 996947e app invariata;build/Clippy/IPC-render Wayland/capture PASS;144 righe ldd senza missing | Acceptance Linux personale PASS;G-MIG-1 aggregato NOT_VERIFIED |
| T-MIG-P1-02 | T-MIG-P0-08 | DONE | [Spike Windows e prove reali](docs/verification/unified-post-m9/T-MIG-P1-02.md) | bdca1cf/CI43014153420;13/11 Win11 offline runtime presente/assente, due desktop standard, ACL/uninstall/restore PASS | Acceptance Windows spike PASS; G-MIG-1 aggregato NOT_VERIFIED |
| T-MIG-P1-03 | T-MIG-P1-01 | DONE | [Profilo e prove CachyOS](docs/verification/unified-post-m9/T-MIG-P1-03.md) | 151 ELF/99 package;relocated Wayland e loader negativo PASS;binario c53fd4ba invariato | Acceptance personale PASS;G-MIG-1 aggregato bloccato su Win11 |
| T-MIG-P1-04 | T-MIG-P1-01, T-MIG-P1-02 | DONE | [CSP e guard nativi](docs/verification/unified-post-m9/T-MIG-P1-04.md) | 608ccdc/CI43595367523 SUCCESS;9test/Clippy/TS/MSVC/NSIS; native Linux/Win11 18controlli/0TCP0HTTP PASS; VM ripristinata/spenta | G-MIG-1 NOT_VERIFIED |
| T-MIG-P1-05 | T-MIG-P1-01, T-MIG-P1-02 | DONE | [Profilo WebView/font/DPI](docs/verification/unified-post-m9/T-MIG-P1-05.md) | 413b7e4/CI43494464261 SUCCESS; Wayland e Win11 standard/font/DPI100%/capture PASS; VM ripristinata/spenta | Acceptance profilo PASS; G-MIG-1 NOT_VERIFIED |
| T-MIG-P1-06 | T-MIG-P1-02, T-MIG-P1-03, T-MIG-P1-04, T-MIG-P1-05, T-MIG-P1-07 | DONE | [GO piattaforme](docs/verification/unified-post-m9/T-MIG-P1-06.md) | Matrice nativa e CI dei prerequisiti consolidate; nessun nuovo test equivalente | G-MIG-1 PASS; ingressoP2, non release |
| T-MIG-P1-07 | T-MIG-P1-02, T-MIG-P1-04 | DONE | [Installer offline](docs/verification/unified-post-m9/T-MIG-P1-07.md) | CI43595367523/608ccdc; setup/uninstall0, desktop standard e0TCP0HTTP; sentinelle conservate; VM ripristinata/spenta | Acceptance installer PASS; G-MIG-1 inP1-06 |
| T-MIG-P2-01 | T-MIG-P1-06 | DONE | [Ownership processo](docs/verification/unified-post-m9/T-MIG-P2-01.md) | Diagrammi derivati da ADR ratificati; entrypoint reali e confine dipendenze verificati; nessun bridge | G-MIG-2 NOT_VERIFIED; wire non congelato |
| T-MIG-P2-02 | T-MIG-P2-01 | DONE | [Proposta envelope](docs/verification/unified-post-m9/T-MIG-P2-02.md) | Ratifica autore14/11 con7precisazioni; schemaVersion1 envelope/DTO;84vettori PASS/exit0 | AcceptanceP2-02 PASS; G-MIG-2 NOT_VERIFIED |
| T-MIG-P2-03 | T-MIG-P2-02 | DONE | [Run/lifecycle](docs/verification/unified-post-m9/T-MIG-P2-03.md) | Transizioni/race complete;53casi PASS/exit0; fonti Rust e identity/owner/terminali verificati nel modello | Gate design; G-MIG-2 NOT_VERIFIED |
| T-MIG-P2-04 | T-MIG-P2-03 | DONE | [Progresso/terminale](docs/verification/unified-post-m9/T-MIG-P2-04.md) |49scenari PASS/exit0;10k update/consumer lento, slot bounded, terminale indipendente; regressione53 lifecycle PASS | Gate design; G-MIG-2 NOT_VERIFIED |
| T-MIG-P2-05 | T-MIG-P2-02, T-MIG-P2-03 | DONE | [Paging/query](docs/verification/unified-post-m9/T-MIG-P2-05.md) |70casi PASS/exit0; max128righe/2pagine,1MiB, filtri/ordine/handle; JSONL invariato | Gate design; G-MIG-2 NOT_VERIFIED |
| T-MIG-P2-06 | T-MIG-P2-05 | DONE | [Dettaglio/domìni](docs/verification/unified-post-m9/T-MIG-P2-06.md) |58casi PASS/exit0; Unicode/context64, schema/reference catturati, digest/stati espliciti e nessuna enum regex | Gate design; G-MIG-2 NOT_VERIFIED |
| T-MIG-P2-07 | T-MIG-P2-03 | DONE | [Export nativo](docs/verification/unified-post-m9/T-MIG-P2-07.md) |60casi PASS/exit0; path/conferme solo native, replay/stale, receipt parziali; nessuna transazione multi-file | Gate design; G-MIG-2 NOT_VERIFIED |
| T-MIG-P2-08 | T-MIG-P2-02, T-MIG-P2-07 | DONE | [Sicurezza/ACL](docs/verification/unified-post-m9/T-MIG-P2-08.md) | Threat model ADR-MIG-003 già ratificato; ACL generate auditate/exit0; input nativi608ccdc invariati, evidenzeP1-04 riusate | Gate design; G-MIG-2 NOT_VERIFIED |
| T-MIG-P2-09 | T-MIG-P2-03, T-MIG-P2-04, T-MIG-P2-05, T-MIG-P2-06, T-MIG-P2-07, T-MIG-P2-08 | DONE | [Parity/fixture](docs/verification/unified-post-m9/T-MIG-P2-09.md) |14scenari/64file con SHA e attesi indipendenti; comparatore/negativi PASS, native parity NOT_RUN | Gate design; G-MIG-2 NOT_VERIFIED |
| T-MIG-P2-10 | T-MIG-P2-01, T-MIG-P2-02, T-MIG-P2-03, T-MIG-P2-04, T-MIG-P2-05, T-MIG-P2-06, T-MIG-P2-07, T-MIG-P2-08, T-MIG-P2-09, T-MIG-P2-11 | DONE | [Ratifica gate](docs/verification/unified-post-m9/T-MIG-P2-10.md) | Approvazione esplicita autore15/11 del pacchetto45fce38; prerequisiti verificati | G-MIG-2 APPROVED design; ingresso P3 autorizzato |
| T-MIG-P2-11 | T-MIG-P2-03, T-MIG-P2-05, T-MIG-P2-08 | DONE | [Full ratificato](docs/verification/unified-post-m9/T-MIG-P2-11.md) | DTO/ownership e18casi verificati; ratifica autore15/11 in G-MIG-2 | Acceptance design PASS; integrazione nativa ai task previsti |
| T-MIG-P3-01 | T-MIG-P2-10 | DONE | [Scaffold Rust/React](docs/verification/unified-post-m9/T-MIG-P3-01.md) | c8ad22e: Linux release/2test/TS PASS; Windows CI43731922567 test/Clippy/release PASS | Acceptance scaffold PASS; G-MIG-3 NOT_VERIFIED |
| T-MIG-P3-02 | T-MIG-P3-01 | DONE | [Pin/supply chain](docs/verification/unified-post-m9/T-MIG-P3-02.md) | Versioni/SSRI/license e toolchain verificati; npm ci offline/engine-strict exit0, nessun nuovo registry package | Acceptance pin PASS; G-MIG-3 NOT_VERIFIED |
| T-MIG-P3-03 | T-MIG-P3-01 | DONE | [Font e token locali](docs/verification/unified-post-m9/T-MIG-P3-03.md) | Font/OFL byte-identici, fonti/hash e due test asset PASS; baseline WebView distinta | Acceptance copia asset PASS; G-MIG-3 NOT_VERIFIED |
| T-MIG-P3-04 | T-MIG-P3-01, T-MIG-P3-02 | DONE | [Dispatcher Rust](docs/verification/unified-post-m9/T-MIG-P3-04.md) | 10 test Rust e smoke nativo Wayland avvio/chiusura PASS; nessun servizio validazione | Acceptance dispatcher PASS; G-MIG-3 NOT_VERIFIED |
| T-MIG-P3-05 | T-MIG-P3-02, T-MIG-P3-04 | DONE | [Client TS](docs/verification/unified-post-m9/T-MIG-P3-05.md) | 14 test TS/11 Rust e handshake React–Rust nativo Wayland PASS; errori statici e schema strict | Acceptance client PASS; G-MIG-3 NOT_VERIFIED |
| T-MIG-P3-06 | T-MIG-P3-01, T-MIG-P3-02, T-MIG-P3-03, T-MIG-P3-04, T-MIG-P3-05 | DONE | [Integrazione P3](docs/verification/unified-post-m9/T-MIG-P3-06.md) | ce344d4: CI desktop43758529844 SUCCESS + smoke; QG-1/2/3 Linux/Windows CI43758531087 SUCCESS per step; ulteriori prove della run in corso | G-MIG-3 PASS; non qualifica release |
| T-MIG-P4-01 | T-MIG-P3-06 | DONE | [Catalogo e selezione](docs/verification/unified-post-m9/T-MIG-P4-01.md) | 16 Rust/20 Node/8 regressioni configurazione Slint PASS locali; versioni registry già qualificate; CI nativa al blocco | G-MIG-4 NOT_VERIFIED |
| T-MIG-P4-02 | T-MIG-P4-01 | DONE | [Broker file e preflight](docs/verification/unified-post-m9/T-MIG-P4-02.md) | 19 Rust/22 Node/8 regressioni Slint PASS locali; vero dialogo GTK sintetico PASS; Windows al blocco | G-MIG-4 NOT_VERIFIED |
| T-MIG-P4-03 | T-MIG-P4-01, T-MIG-P4-02 | DONE | [Preparazione immutabile](docs/verification/unified-post-m9/T-MIG-P4-03.md) | 23 Rust/24 Node/8 Slint PASS locali; GTK selezione/teardown PASS; MSVC al checkpoint blocco | G-MIG-4 NOT_VERIFIED |
| T-MIG-P4-04 | T-MIG-P4-03 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P4-04.md) | 5e3acdb;32 Rust/28 Node/25 regressioni locali PASS;CI44065663299 SUCCESS Linux/Windows,build e smoke nativi PASS | Acceptance adapter PASS; G-MIG-4 aggregato resta aperto |
| T-MIG-P4-05 | T-MIG-P4-04 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P4-05.md) | 5e3acdb;32 Rust/28 Node/25 regressioni locali PASS;CI44065663299 SUCCESS Linux/Windows,build e smoke nativi PASS | Acceptance adapter PASS; G-MIG-4 aggregato resta aperto |
| T-MIG-P4-06 | T-MIG-P4-04, T-MIG-P4-05 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P4-06.md) | 5e3acdb;32 Rust/28 Node/25 regressioni locali PASS;CI44065663299 SUCCESS Linux/Windows,build e smoke nativi PASS | Acceptance adapter PASS; G-MIG-4 aggregato resta aperto |
| T-MIG-P4-07 | T-MIG-P4-06 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P4-07.md) | a68d17d+5e9cacd (=565623b/3b15f0a);gate merge locale su albero codice identico 1.146 Rust+28 Node PASS/0 fail;review Claude approve round 2;CI nativa al checkpoint blocco | Acceptance indice/cache PASS; G-MIG-4 aggregato resta aperto |
| T-MIG-P4-08 | T-MIG-P4-07 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P4-08.md) | ab679c5;43 nativi/1.112 workspace/31 Node PASS locali, smoke Wayland PASS;review Codex APPROVED con repliche native/Node;CI nativa al checkpoint blocco | Acceptance query/paging PASS; G-MIG-4 aggregato resta aperto |
| T-MIG-P4-09 | T-MIG-P4-08 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P4-09.md) | 5027ee4+7d5cdbc;55 nativi/38 Node/1.113 workspace PASS locali,smoke PASS;review Codex round 2 APPROVED con repliche native/Node;CI nativa al checkpoint blocco | Acceptance dettaglio/guide/reference PASS; G-MIG-4 aggregato resta aperto |
| T-MIG-P4-10 | T-MIG-P4-06, T-MIG-P4-08, T-MIG-P4-09, T-MIG-P4-12 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P4-10.md) | 40ebd23+8ec47f8;62 nativi/41 Node/1.116 workspace PASS locali,smoke PASS;review Codex round 2 APPROVED con repliche native/Node;check Windows BLOCKED (mingw);CI nativa al checkpoint blocco | Acceptance export/About/bridge PASS; G-MIG-4 aggregato resta aperto |
| T-MIG-P4-11 | T-MIG-P4-06, T-MIG-P2-11 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P4-11.md) | f97cb7c+1f33be8;gate merge locale 47 nativi/32 Node/1.112 workspace PASS,smoke PASS;review Codex CHANGES su P411-01,rework senza 2ª review per deroga autore;CI nativa al checkpoint blocco | Acceptance bridge Full PASS; G-MIG-4 aggregato resta aperto |
| T-MIG-P4-12 | T-MIG-P4-11, T-MIG-P4-05 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P4-12.md) | cab4a04;58 nativi/38 Node PASS locali,smoke PASS;review Codex APPROVED con repliche native/Node;CI nativa al checkpoint blocco | Acceptance progresso/cancel/cleanup Full PASS; G-MIG-4 aggregato resta aperto |
| T-MIG-P5-01 | T-MIG-P4-10 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P5-01.md) | 50 Node, 68 Rust Linux/67 MSVC, Clippy PASS; capture/tastiera native 1× Linux 10/10, Win11 VM 11/11, 2× 7/7+7/7; e3c316c+e726310;review Codex round 3 APPROVED;CI delta NOT_RUN,al checkpoint blocco | Acceptance shell/tema PASS; G-MIG-5 NOT_VERIFIED |
| T-MIG-P5-02 | T-MIG-P5-01 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P5-02.md) | 60 Node/lint/build PASS; parità Slint analysis_configuration 8/8 e schema_binding 1/1; selezione nativa Linux 12/12; 375e42b;review Codex APPROVED;CI delta NOT_RUN,al checkpoint blocco | Acceptance selezione PASS; G-MIG-5 NOT_VERIFIED |
| T-MIG-P5-03 | T-MIG-P5-02 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P5-03.md) | 69 Node/lint/build PASS; dialogo GTK4 reale e anteprima campione nativi 16/16 ×3; 7459f00+ac54595;review Codex round 2 APPROVED (P503-01/02 risolti);CI delta NOT_RUN,al checkpoint blocco | Acceptance conferma file/picker PASS; G-MIG-5 NOT_VERIFIED |
| T-MIG-P5-04 | T-MIG-P5-02 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P5-04.md) | 76 Node/lint/build PASS; caselle formati native da tastiera 18/18 ×3; 9ac6834;review Codex APPROVED;CI delta NOT_RUN,al checkpoint blocco | Acceptance formati report PASS; G-MIG-5 NOT_VERIFIED |
| T-MIG-P5-05 | T-MIG-P5-03, T-MIG-P5-04 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P5-05.md) | scope esteso autorizzato: D09 completo (IPC v1 additivo, Rust/Tauri/React); rework 1 P505-01..04; workspace 1116/1071, desktop 81, Node 88 PASS; run nativo 250M record 82,6 s, renderer +26 MiB; scenari nativi 28/28 ×3; fd2a63a+d9bf2bb;review Codex round 2 APPROVED;CI delta NOT_RUN,al checkpoint blocco | Acceptance run/progress/D09 PASS; G-MIG-5 NOT_VERIFIED |
| T-MIG-P5-06 | T-MIG-P5-05 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P5-06.md) | desktop 82, Node 95 PASS; cancel nativo con report precedente, scenari nativi 31/31; 6b6a961+e80c76c;review Codex round 2 APPROVED (P506-01/02 risolti);CI delta NOT_RUN,al checkpoint blocco | Acceptance cancel/terminale/report precedente PASS; G-MIG-5 NOT_VERIFIED |
| T-MIG-P5-07 | T-MIG-P5-01, T-MIG-P5-06 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P5-07.md) | desktop 82, Node 104 PASS; Informazioni nativa 34/34; 3b314d0+9460199;review Codex round 2 APPROVED (P507-01 risolto);CI delta NOT_RUN,al checkpoint blocco | Acceptance provenienza/licenze PASS; G-MIG-5 NOT_VERIFIED |
| T-MIG-P5-08 | T-MIG-P5-01, T-MIG-P5-02, T-MIG-P5-03, T-MIG-P5-04, T-MIG-P5-05, T-MIG-P5-06, T-MIG-P5-07, T-MIG-P5-10 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P5-08.md) | scope esteso autorizzato: finestra Windows nascosta/fit/show; 797447b+3057a02; nativo Linux 43/43+chiusura, Windows VM 1× 17/17 e 200% 9/9+chiusura; workspace 1.116 e desktop 83/82 PASS; review Codex round 2 APPROVED (P508-01..03 risolti); CI45394234948 e desktop45394240320 SUCCESS | G-MIG-5 PASS |
| T-MIG-P5-09 | T-MIG-P5-03, T-MIG-P4-12 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P5-09.md) | Node 116 PASS, desktop 82 PASS; Full nativa 39/39; ebef511;review Codex round 1 APPROVED senza rilievi;CI delta NOT_RUN,al checkpoint blocco | Acceptance selezione Full PASS; G-MIG-5 NOT_VERIFIED |
| T-MIG-P5-10 | T-MIG-P5-09, T-MIG-P5-06 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P5-10.md) | scope esteso autorizzato: handle di piano nel progresso (adapter Rust); desktop 83, Node 124 PASS; monitor Full nativo 43/43; 98bdf80;review Codex round 1 APPROVED (P510-01 MINOR documentale corretto in chiusura);CI delta NOT_RUN,al checkpoint blocco | Acceptance monitor Full/terminali multi-pass PASS; G-MIG-5 NOT_VERIFIED |
| T-MIG-P6-01 | T-MIG-P5-08 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P6-01.md) | scope esteso autorizzato: stack DEC-MIG-08, redesign shell, grafici, motivazione nelle righe (emendamento PAGING), conteggi per tracciato nel core; desktop 85, Node 138, paging 72/72 PASS; nativo 51/51+chiusura; 8c483dd+2a6d836;review Codex round 2 APPROVED (P601-01 risolto);CI delta NOT_RUN,al checkpoint blocco | Acceptance DOM/memoria bounded PASS; G-MIG-6 NOT_VERIFIED |
| T-MIG-P6-02 | T-MIG-P6-01 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P6-02.md) | cinque filtri esatti Slint e query stale safe nel renderer (backend P4-08 invariato); desktop 85, Node 144 PASS; nativo 57/57+chiusura; a9470ac;review Codex round 1 APPROVED senza rilievi;CI delta NOT_RUN,al checkpoint blocco | Acceptance filtri = query Rust, nessun sort/FTS PASS; G-MIG-6 NOT_VERIFIED |
| T-MIG-P6-03 | T-MIG-P6-01, T-MIG-P6-02 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P6-03.md) | selezione per ordinale della query e pannello Dettaglio controllo nel renderer (backend P4-09 invariato); desktop 85, Node 153 PASS; nativo 61/61+chiusura; e9fa7cc;review Codex round 1 APPROVED senza rilievi;CI delta NOT_RUN,al checkpoint blocco | Acceptance valori da Rust, nessun HTML iniettato PASS; G-MIG-6 NOT_VERIFIED |
| T-MIG-P6-04 | T-MIG-P6-03 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P6-04.md) | posizione in byte e guida al campo da Rust nel pannello di dettaglio (backend P4-09 invariato); snapshot Rust+Node e oracolo field_format_guide; desktop 86, Node 158 PASS; nativo 65/65+chiusura; 46995e4;review Codex round 1 APPROVED senza rilievi;CI delta NOT_RUN,al checkpoint blocco | Acceptance snapshot/oracle, nessuna regola in TS PASS; G-MIG-6 NOT_VERIFIED |
| T-MIG-P6-05 | T-MIG-P6-04 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P6-05.md) | dominio ammesso statico/range da Rust nel pannello di dettaglio (backend P4-09 invariato); banco di cattura con TMPDIR per scenario (autorizzato); desktop 86, Node 166 PASS; nativo 68/68+chiusura; 4b2b62f+04af32e;review Codex round 1 APPROVED senza rilievi;CI delta NOT_RUN,al checkpoint blocco | Acceptance parità field_guide, big integer come testo, UI non calcola domini PASS; G-MIG-6 NOT_VERIFIED |
| T-MIG-P6-06 | T-MIG-P6-05 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P6-06.md) | dataset reference consultabile dall'evidenza del run (worker Rust con polling), digest dall'evidenza, cinque stati non verificati senza valori (backend P4-09 invariato); desktop 86, Node 170 PASS; nativo 71/71+chiusura; dfadf53;review Codex round 1 APPROVED senza rilievi;CI delta NOT_RUN,al checkpoint blocco | Acceptance reference snapshot coerente, nessun «valido» con dati mancanti/non verificati PASS; G-MIG-6 NOT_VERIFIED |
| T-MIG-P6-07 | T-MIG-P6-01, T-MIG-P6-03, T-MIG-P6-06 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P6-07.md) | riepilogo Risultati senza conformità globale: successo solo Full completo, LocalOnly neutro con ambito, parziale/troncato/annullato «verifiche parziali», esito non leggibile come alert, report vuoto qualificato (backend invariato); desktop 86, Node 174 PASS; nativo 71/71+chiusura; 4a6be32;review Codex round 1 APPROVED, MINOR documentale P607-01 recepito in chiusura;CI delta NOT_RUN,al checkpoint blocco | Acceptance nessuna conformità globale LocalOnly/incompleti, error states accessibili PASS; G-MIG-6 NOT_VERIFIED |
| T-MIG-P6-08 | T-MIG-P6-07 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P6-08.md) | «Salva il report» in Risultati: solo report_ref e formato, dialogo/conferme/writer/pubblicazioni in Rust (backend P4-10 invariato), receipt con due pubblicazioni non dette atomic pair, ruoli pubblicati, durabilità e pulizia; export per istanza conservato fra report e salvataggi, esito ignoto senza retry cieco; desktop 86, Node 185 PASS; nativo 74/74+chiusura (round 1), JSONL = CLI; 4291843+7aa8e58;review Codex round 1 CHANGES_REQUESTED (P608-01/02), round 2 APPROVED, MINOR documentale P608-03 recepito in chiusura;CI delta NOT_RUN,al checkpoint blocco | Acceptance export intero, byte del writer canonico, nessun atomic pair, overwrite nativo PASS; G-MIG-6 NOT_VERIFIED |
| T-MIG-P6-09 | T-MIG-P6-02, T-MIG-P6-03, T-MIG-P6-04, T-MIG-P6-05, T-MIG-P6-06, T-MIG-P6-07, T-MIG-P6-08 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P6-09.md) | parità golden del percorso desktop: 12 scenari LocalOnly e 3 Full SIOC referential dal worker reale a overview, paging, filtri, dettaglio ed export JSONL/CSV, confrontati con gli oracoli committati; fix ordine by_code dell'overview (PAGING.md); desktop 88, Node 185 PASS; golden core 13+8 PASS; 8784db0;review Codex round 1 APPROVED senza rilievi;CI delta NOT_RUN,dopo P6-10 | Acceptance matrice LocalOnly + backend Full con SHA, golden byte-identici, nessuna feature futura PASS; G-MIG-6 NOT_VERIFIED (UI Full P6-10) |
| T-MIG-P6-10 | T-MIG-P6-09, T-MIG-P5-10 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P6-10.md) | risultati, dettaglio cross-trace ed export Full in React dai DTO Rust (renderer già generico: estratto solo ContextEntries); contenuto XLSX dei 15 golden cella per cella e XLSX nativo Full = CLI validate-flow; dettaglio Full con guida/posizione del tracciato e contesto S/T; desktop 89, Node 190 PASS; nativo 3 scenari Full + 2 baseline; 3a99726;review Codex round 1 APPROVED;CI delta al checkpoint blocco P6 | Acceptance parità Full e LocalOnly con l'oracolo Rust, nessuna logica cross-record in React PASS; G-MIG-6 NOT_VERIFIED (checkpoint P6) |
| T-MIG-P7-01 | T-MIG-P6-09 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P7-01.md) | fuzz IPC sul dispatcher reale AppState::handle: payload delle 32 operazioni con handle vivi (6 281 chiamate, 1 087 rifiuti di protocollo obbligatori) ed envelope/byte (5 323), nessun panic, risposte nel contratto esatto di IPC v1; nessun difetto di prodotto; desktop 92 PASS; 86e77bf+6a614e5;review Codex round 1 APPROVED con MINOR R1, round 2 APPROVED R1 risolto;MSVC e CI remota al checkpoint blocco P7 | Acceptance rifiuto tipizzato e nessun panic PASS; G-MIG-7 NOT_VERIFIED |
| T-MIG-P7-02 | T-MIG-P7-01 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P7-02.md) | XSS, content injection e CSP offline: dati ostili resi come testo (6 test Node, 3 scenari nativi WebKitGTK, collector loopback 0 connessioni), audit della policy di produzione in 25 controlli (CSP, capability, ACL generate, devtools, bundle); mutazione dangerouslySetInnerHTML rilevata dai test; nessun codice di produzione cambiato; b1360c9+3e6c3e3; review Codex round 1 APPROVED con MINOR R1 documentale recepito; Windows/WebView2 e CI remota al checkpoint blocco P7 | Acceptance nessuna esecuzione e nessuna chiamata remota PASS; G-MIG-7 NOT_VERIFIED |
| T-MIG-P7-03 | T-MIG-P7-01, T-MIG-P7-02 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P7-03.md) | privacy DOM/log/temp/cache e crash recovery: difetto corretto, spool della run 0700 su Unix (prima 0755 in /tmp); audit privacy di sorgenti e bundle (27 controlli); campagna nativa con sentinella sintetica (chiusura, SIGKILL+riavvio, core dump registrato come limite); policy e limiti dichiarati, inventario locale aggiornato; bbdd354+3ed2a93+75f1d7f; review Codex round 1 CHANGES (R1 cleanup del banco), round 2 APPROVED con R4 documentale recepito; Windows/WebView2 e CI remota al checkpoint blocco P7 | Acceptance policy/limitazioni dichiarate PASS; dati reali gated DEC-MIG-09; G-MIG-7 NOT_VERIFIED |
| T-MIG-P7-04 | T-MIG-P7-01 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P7-04.md) | benchmark end-to-end attraverso AppState::handle, CLI sugli stessi byte e binario di prodotto: stress 300k/1M e flusso Full sintetico con la forma CAD osservata (0%, 1%, 100% di difetti), n=5 run, oracolo sui conteggi, cancel terminali; input con manifest di 19 file e provenienza per scenario; nessuna soglia di prodotto ratificata inventata; rilievi: RSS ≈200 MiB del motore Full sulla forma CAD (U-PERF-02/G-PERF), JSONL della CLI non bufferizzato 17–50× più lento (decisione autore), query filtrate O(N); nessun codice di produzione cambiato; desktop 94 PASS, 3 ignored; 94d02f6+4123d94+3d88894; review Codex round 1 e 2 CHANGES, round 3 APPROVED; Windows/WebView2 e CI remota al checkpoint blocco P7 | Acceptance misure con protocollo P0-07 e budget strutturali PASS; G-MIG-7 e G-PERF NOT_VERIFIED |
| T-MIG-P7-05 | T-MIG-P7-01 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P7-05.md) | race di LIFECYCLE.md attraverso AppState::handle con thread reali (start concorrenti, richieste del run precedente, cancel contro completamento, chiusura contro lavoro in corso); 60 cicli con thread, descrittori e spool limitati e RSS stabile; shutdown misurato nel dispatcher (1M: p50 33–39 ms) e nel binario (p50 78–130 ms, uscita 0, nessuno spool); difetto corretto: Risultati qualifica il report di un'analisi precedente all'ultima avviata; desktop 98 PASS, 4 ignored; Node 200 PASS; 609ca9c+790b6cc; review Codex round 1 APPROVED con R1 MINOR corretto prima dell'integrazione; Windows/WebView2 e CI remota al checkpoint blocco P7 | Acceptance nessuna vista stale come corrente, nessun leak illimitato, durata dello shutdown misurata PASS; G-MIG-7 NOT_VERIFIED |
| T-MIG-P7-06 | T-MIG-P7-02 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P7-06.md) | accessibilità, tastiera, DPI e localizzazione: oracolo a11y su ogni render di `npm test` (nome accessibile, riferimenti ARIA, id unici, alt); contrasti su 26 coppie testo/sfondo e focus su 7 sfondi nei due temi, guardiano su token e coppie dichiarate insieme; campagna nativa da tastiera (80 scenari + chiusura durante la run), Risultati a work area piena 1780×1040 e 1780×1160 e a scala 2; difetto corretto: lo span sr-only delle anteprime incomplete allargava la pagina (html.scrollWidth 1349 a 640 px), ora contenuto dalla cella; Node 206 PASS, desktop 98 PASS, 4 ignored; c031815+bb407cd; review Codex round 1 CHANGES (R1 MAJOR overflow, R2–R3 MINOR), round 2 APPROVED; Windows/WebView2 al 200% e CI remota al checkpoint blocco P7 | Acceptance parità di flussi e contrasti ratificati PASS; nessun confronto pixel cross-engine (CNF-MIG-03); G-MIG-7 NOT_VERIFIED |
| T-MIG-P7-07 | T-MIG-P7-03, T-MIG-P7-04, T-MIG-P7-05 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P7-07.md) | regressione core/CLI/PERSIST contro la baseline della migrazione cb70bee: golden, fixture, schemi, bundle e lock invariati; passi Linux di ci.yml 21/21 PASS (workspace 1.116 PASS, 9 ignored; core senza bundle 1.071 PASS); tests/cli_version_regression.py, CLI di release baseline contro c223a98 su 13 scenari (golden, Full 0/1/100%, stress 300k/1M, storico con archivio creato dalla baseline) PASS, JSONL byte-identici; runtime di src/persistence invariato; Windows per equivalenza degli input con CI45981634381 su 3b21cce (G-MIG-6), nessuna nuova CI sullo SHA; 95a56ba+35a0029; review Codex round 1 APPROVED con R1–R3 MINOR corretti prima dell'integrazione senza rieseguire test | Acceptance golden byte-stable Linux/Windows PASS, nessuna regressione da decidere; G-MIG-7 NOT_VERIFIED |
| T-MIG-P7-08 | T-MIG-P7-01, T-MIG-P7-02, T-MIG-P7-03, T-MIG-P7-04, T-MIG-P7-05, T-MIG-P7-06, T-MIG-P7-07, T-MIG-P7-09 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P7-08.md) | checkpoint P7 su 51d56d9 (pushato con autorizzazione): CI46632946691 e Desktop46632953655 success; VM Windows 11 MSVC da root nuovo, catture WebView2 (-Flows 32/33 più budget-warning live, iniezione 3/3 con 0 connessioni, privacy closed/killed con inventario, 200% 11/11), export = CLI; Linux: audit 27 controlli, iniezione, privacy; prestazioni per fase e per OS (bridge Linux e MSVC con tempi per fase, binario WebKitGTK e WebView2 300k/1M con latenze p50/p95/max e memoria per processo), intervalli di frame Linux con WAYLAND_DEBUG (WEBKIT_SHOW_FPS senza effetto su WebKitGTK 2.54); intervalli di frame Windows NOT_MEASURED (PresentMon nessun present, Basic Display Adapter) ed esclusi dall'autore; nessun file di prodotto; 6366512…8a9cbfc; review Codex round 1 BLOCKED (R1 misure, R2-R3 MAJOR banco privacy, R4 geometria 200%), rework senza secondo round per decisione dell'autore | Acceptance gate security/performance con scorecard Full (P7-09) e 300k/1M PASS per decisione dell'autore; G-MIG-7 PASS; G-PERF e G-REL aperti |
| T-MIG-P7-09 | T-MIG-P7-03, T-MIG-P7-04, T-MIG-P7-05, T-MIG-P6-10 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P7-09.md) | scorecard Full end-to-end legata allo SHA (apps/lintra-desktop/tests/full_scorecard.py) su 783473c pulito: Linux PASS (18 casi del contratto G-MIG-2, 13 test Full del bridge, 12 scenari WebKitGTK, XLSX = CLI), Windows 11 VM PASS 53/53 (archivio = git archive dello SHA in root nuovo, gate MSVC di desktop.yml e 18 casi con exit 0, catture WebView2 14/14 in sessione console non elevata con lo stesso exe 09219707 della build, XLSX salvato = CLI); controparte Windows del caso native_path in tests/cli_full.rs; nessun file di prodotto cambiato; dd74517+559bbb9+bb11b9d+1b00499+bacdc3d+783473c+36d9ca4; review Codex round 1 BLOCKED (Windows assente), round 2 CHANGES (R2–R3 MAJOR provenienza ed exit code del banco, R4 MINOR), round 3 APPROVED; CI remota non eseguita, Windows da VM distinta dalla CI ufficiale | Acceptance scorecard Full PASS con evidenze e SHA, nessun waiver PASS; G-MIG-7 NOT_VERIFIED (chiuso da P7-08) |
| T-MIG-P8-01 | T-MIG-P7-08 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P8-01.md) | CI dual: desktop.yml sugli stessi eventi di ci.yml (push a main e work/p1-foundations, ogni pull request, avvio manuale) senza filtro di percorso; ci.yml anche sul push del branch di default, job e passi invariati; scripts/tests/test_ci_gates.py rifiuta la perdita di eventi e di gate desktop Linux/Windows MSVC (8 mutazioni nel test, 18 rimozioni di gate verificate da Codex); replica locale dei passi Linux di desktop.yml e ci.yml tutti exit 0 (Node 206, adapter 98 PASS 4 ignored, workspace 1.116 PASS 9 ignored, core senza bundle 1.071 PASS); CI46692403671 e Desktop46692412910 success su 36514d9 (workflow_dispatch, Linux e Windows MSVC); nessun file di prodotto; 857b6f9+36514d9+950e05f; review Codex round 1 APPROVED senza rilievi; scatto dei nuovi eventi push/PR non ancora osservato | Acceptance QG-1/QG-2 con test frontend, cargo workspace, TS lint/typecheck, Windows MSVC PASS; G-MIG-8 NOT_VERIFIED |
| T-MIG-P8-02 | T-MIG-P8-01 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P8-02.md) | scripts/supply_chain.py (solo libreria standard): sbom scrive apps/lintra-desktop/sbom.cdx.json (CycloneDX 1.6, 481 componenti, crate linkate/solo build per target Linux e Windows, npm runtime/dev, legato agli hash delle lock); check offline (SBOM identico al rigenerato, licenze permissive più MPL-2.0 solo da registry con notice: 271 crate linkate e 17 pacchetti npm runtime PASS); advisories su osv.dev (479 versioni, 3 eccezioni motivate glib/proc-macro-error/chrono con revisione entro il 2/3/2027, fallisce su advisory scoperte, eccezioni scadute o errori di rete); 17 test sintetici e 8 mutazioni; calamine =0.38.0 nel core per decisione dell'autore (import del workbook SIOC reale identico byte per byte), patch desktop url/rustix/cookie: 10 delle 13 advisory iniziali corrette; notice MPL di cssparser/selectors, dtoa-short, option-ext; inventario chiuso degli asset statici; gate supply chain nel job Linux di desktop.yml protetto da test_ci_gates.py; CI Windows su copia del checkout in un disco NTFS N: (runner con D: ReFS dal 30/11/2026, prodotto invariato); CI46870375063 e Desktop46876163904 success su 7daa619 (Linux e Windows MSVC); 42bd0e9…ccfeded; review Codex round 1 BLOCKED (CI remota assente), round 2 APPROVED senza rilievi; advisory limitate allo SBOM, notice permissive complete a P8-04/P9-03 | Acceptance versioni lock, liste licenze, policy vulnerability/exception e asset locali PASS; G-MIG-8 NOT_VERIFIED |
| T-MIG-P8-03 | T-MIG-P8-01, T-MIG-P8-02 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P8-03.md) | cargo xtask verify-artifact --product desktop (xtask/src/artifact.rs): eseguibile Tauri, solo x86_64-unknown-linux-gnu; le 4 librerie della CLI più 11 SONAME esatte WebKitGTK 4.1/GTK 3 (eccezione GUI-only ADR-MIG-002), scanner dei path host senza eccezione X11, openssl-sys assente dal grafo del manifest desktop con tauri/custom-protocol; policy CLI e Slint invariate, build-release --product desktop rifiutato; desktop.yml Linux compila con --remap-path-prefix di checkout, cargo e rustup (l'eseguibile aveva 403 path host, ora 0) e verifica prima di smoke e upload, protetto da test_ci_gates.py (12 mutazioni); 9 negativi nativi exit 1; verifier CLI riproducibile e verde; correzione fuori scope autorizzata della race della barriera in report::atomic::durability_tests (CI46901793575 Windows); CI46906701918 e Desktop46906692787 success su d47a74a (Linux e Windows MSVC); 0f3e734…1dd5bbc; review Codex round 1 APPROVED senza rilievi; runtime WebKitGTK a P8-05, verifier Windows desktop e riproducibilità a P8-04/P8-06/P8-08 | Acceptance UI artifact verifier eseguito nativo e verifier CLI immutato e verde PASS; G-MIG-8 NOT_VERIFIED |
| T-MIG-P8-04 | T-MIG-P8-01, T-MIG-P8-02 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P8-04.md) | tauri.windows.conf.json: NSIS perMachine, WebView2 offlineInstaller silenzioso, downgrade disabilitato, italiano/inglese; dati per account in %LOCALAPPDATA%\Lintra (config e profilo WebView, mai Roaming), Linux invariato; app mark dell'autore come icona; desktop-installer.yml manuale da desktop.yml con ricevuta (SHA exe/installer/runtime, firma Authenticode Valid Microsoft) prima dell'upload; Windows 11 VM senza runtime e senza Internet: installazione rc.3 exit 0 con WebView2 offline, due account standard non elevati con finestra, chiusura exit 0 e smoke READY, dati dell'altro account negati 3/3 nei due versi, update rc.4/uninstall/reinstall /S conservano byte per byte budget, sentinelle e profili; CI e Desktop success su d48ba41 (Linux e Windows MSVC) e run installer; 518aaad…e0e9394; review Codex round 1 APPROVED con M1 MINOR (budget sintetico scritto con BOM, quindi conservazione e non caricamento provati; dossier rettificato); runtime rimosso in VM e non OS nuovo, negativi ricevuta e uninstall interattivo NOT_RUN, installer non firmato | Acceptance installer offline perMachine, esecuzione non admin, isolamento due account e conservazione update/uninstall/reinstall PASS; G-MIG-8 NOT_VERIFIED |
| T-MIG-P8-05 | T-MIG-P8-01, T-MIG-P8-03 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P8-05.md) | eseguibile di prodotto costruito su CachyOS/Hyprland/Wayland con la ricetta Linux di desktop.yml (release, custom-protocol, path rimappati) sul sorgente 9afbb6f, binario 5ee96d3a: lint, 207 test frontend, 99 test Rust PASS 4 ignored, clippy, verifier desktop 15 librerie e openssl_sys assente, supply chain check; smoke React/IPC su Wayland, relocated fuori dal checkout, negativa con WebKit mascherata (loader 127, host invariato), inventario 151 ELF/99 pacchetti senza mancanti né RPATH, analisi reale dalla GUI su 250M record sintetici in 67,0 s con tastiera reattiva e memoria limitata; scripts/tauri_runtime_relocated_smoke.py e _missing_library.py estesi al prodotto, sezione app in CACHYOS_GUI_RUNTIME_PROFILE.md; nessun file di prodotto; 512a702+59aedc5+7baf863; review Codex round 1 CHANGES (R1 MAJOR, log esclusi da .gitignore), round 2 APPROVED; CI remota e advisories NOT_RUN, qualifica valida solo per questo host | Acceptance build personale e smoke sulla macchina CachyOS reale PASS, nessuna release GUI Linux; G-MIG-8 NOT_VERIFIED |
| T-MIG-P8-06 | T-MIG-P8-03, T-MIG-P8-04, T-MIG-P8-05 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P8-06.md) | gate di riproducibilità dell'eseguibile desktop in entrambi i job di desktop.yml (decisione dell'autore): scripts/desktop_reproducible.py ricompila frontend ed eseguibile da una cartella target vuota e richiede byte identici, poi l'artefatto contiene solo l'eseguibile confrontato con BUILD.json (SHA, run, immagine del runner, toolchain) e SHA256SUMS; cartella target su alias fisso, Windows con remap dei path, +crt-static ribadito e /Brepro; policy in RUNBOOK_RELEASE.md (solo eseguibile, stesso SHA/toolchain/runner/flag; installer NSIS e WebView2 esclusi); test_desktop_reproducible.py (6 test) e test_ci_gates.py (8 mutazioni nuove); locale: tre build Linux identiche, negativa con byte alterato rifiutata a 0x1000; Desktop47086727225 e CI47086733939 success su 5021446 (Windows reproducible=true 061cf705, Linux 66276a43, script 49/49, gate CLI verde); 791f6d6…17c86e2; review Codex round 1 CHANGES (R1 MAJOR +crt-static perso), round 2 APPROVED con rettifica sugli import UCRT (dinamica per tauri-build come nella baseline); negativa solo Linux, installer non riproducibile, artefatti 7 giorni | Acceptance policy di riproducibilità SHA testata, nessun claim byte-identico non provato sul packaging WebView PASS; G-MIG-8 NOT_VERIFIED |
| T-MIG-P8-07 | T-MIG-P8-04, T-MIG-P8-05, T-MIG-P8-06 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P8-07.md) | zip originali dell'artefatto desktop P8-06 (Desktop47086727225 su 5021446) estratti in una cartella con spazi e lettere accentate, digest Actions verificato prima di estrarre, inventario, SHA256SUMS e BUILD.json, smoke, versione WebView e due negativi per OS: apps/lintra-desktop/tests/extracted_smoke.py (CachyOS) e extracted_smoke.ps1 (Windows 11, account standard, sessione console); CachyOS Wayland/Hyprland WebKitGTK 2.54.3-1 PASS (byte alterato rifiutato, WebKit mascherato exit 127); Windows 11 build 26300.9457 WebView2 158.0.4370.45 PASS (byte alterato rifiutato, WebView2 simulato assente: dialogo e poi panic Tauri exit 101, nessun EdgeUpdate); digest sbagliato rifiutato prima dell'estrazione e fault injection Windows senza processi o cartelle residui; test script 50/50; 5592d3e…a0b0232; review Codex round 1 CHANGES (R1 digest tardivo, R2 processo non chiuso), round 2 APPROVED; panic senza WebView2 da decidere nel prodotto, VM online, CI remota non eseguita | Acceptance risultato per OS con versioni WebView e limiti PASS; G-MIG-8 NOT_VERIFIED |
| T-MIG-P8-08 | T-MIG-P8-01, T-MIG-P8-02, T-MIG-P8-03, T-MIG-P8-04, T-MIG-P8-05, T-MIG-P8-06, T-MIG-P8-07 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P8-08.md), [G-MIG-8](docs/verification/unified-post-m9/G-MIG-8.md) | gate G-MIG-8 su 2edfe80: push di integration c2e52ef e dispatch autorizzati; Desktop47114142288 su c2e52ef rossa solo per RUSTSEC-2026-0628 (calamine 0.38.0), quindi calamine 0.39.0 e zip 9.1.3 (core dev, xtask, desktop) per decisione dell'autore, errore XLSX in Box per result_large_err; import del workbook normativo identico byte per byte, export XLSX identico salvo valori di esecuzione; replica locale 19/19; CI47133309429 e Desktop47133317441 (installer=true) success su 2edfe80; 2edfe80…1d4ad8a; review Codex round 1 APPROVED | G-MIG-8 PASS con limiti: prove Windows 11 (P8-04/P8-07) sull'eseguibile precedente per decisione dell'autore, backup pre-upgrade non applicabile (decisione dell'autore, non PASS), calamine/zip aggiornati anche in core e CLI |
| T-MIG-P9-01 | T-MIG-P8-08 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P9-01.md) | scorecard di parità LocalOnly sulla matrice di MIGRATION_SCOPE_PARITY.md, codice 2edfe80: CI47133309429 e Desktop47133317441 (righe dei test versionate), campagna nativa Linux sull'eseguibile e280c8a2 con copertura 80/80 scenari in quattro run (attempt1 fallito sul dialogo dopo 68 catture, poi rest, checks con collector a 0 connessioni ed export, close con exit 0 e nessuno spool); firma LocalOnly di Claude Code; nessun file di prodotto; 4c454a2+2115027; review Codex round 1 CHANGES (R1 MAJOR, evidenze escluse da .gitignore), round 2 APPROVED | Firma LocalOnly PASS: righe 1–3, 6–8, 10, 11 PASS; 9, 14, 16 PASS con limite (export su share reale non provato, U-OPS-03, G-MIG-8); 12, 13, 15 fuori; Full (righe 4–5) a P9-08; Windows 11 su 2edfe80 non provato; G-MIG-9 NOT_VERIFIED |
| T-MIG-P9-02 | T-MIG-P9-01 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P9-02.md) | piano in RUNBOOK_RELEASE.md (coesistenza, rollback verso Slint, rollback dell'app Tauri); rollback verso la release Slint qualificata lintra-ui 0.1.1-rc.1 (aa7be4f, CI41036453232, digest T-P16-08) con l'app Tauri aperta: CachyOS (legacy_rollback_smoke.py, più la negativa con digest sbagliato) e Windows 11 VM account standard (windows_legacy_probe.ps1), dati Tauri invariati; rollback Tauri con installer rc.3/rc.4 della ricevuta Desktop47133317441 su 2edfe80: downgrade diretto rifiutato (exit 2), disinstallazione con dati conservati, rc.3 installato e fase rollback PASS con gli stessi hash; snapshot ripristinato; nessuna modifica a prodotto o ui/; bbdfc8b; review Codex round 1 APPROVED | Rollback e coesistenza PASS con limiti: rc.4→rc.3 dello stesso sorgente, Full solo da CLI tornando a Slint, nessuna compatibilità di storage provata; G-MIG-9 NOT_VERIFIED |
| T-MIG-P9-03 | T-MIG-P9-01, T-MIG-P9-02, T-MIG-P9-08 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P9-03.md) | cutover approvato dall'autore il 4/12: app desktop 0.1.1-rc.3, source 2edfe80 (CI47133309429 e Desktop47133317441 success), tag annotato desktop-v0.1.1-rc.3 (8455b0fa) pushato da solo su autorizzazione; manifest e SHA256SUMS di 8 artefatti (installer rc.3 7bcead8b, exe Linux e Windows con BUILD.json), digest di SBOM/notice/lock a 2edfe80, supply chain PASS, dist Linux = CI; firma Full valida (regola P9-08 vuota); archivi Slint di rollback conservati fuori dal repository; sezione nel runbook; 1336086; review Codex round 1 APPROVED | Artefatti solo locali senza backup; dist Windows non ricostruito; nessuna distribuzione (G-REL); INTERNAL_USE a P9-05; G-MIG-9 NOT_VERIFIED |
| T-MIG-P9-04 | T-MIG-P9-03 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P9-04.md) | Slint rimosso (ui/, spikes/ui-prototype, workflow UI, prodotto ui di release.py e xtask): workspace a un membro, lock 544→102 pacchetti senza aggiunte, albero di lintra invariato; guard «nessuno Slint» in check_workspace.py anche sul lock desktop; sorgente nei tag ui-v0.1.1-rc.1 (aa7be4f) e slint-legacy-final (1ae43d6) su origin; CI47335283435 e Desktop47335288990 success su 9a95fdd (Linux e Windows MSVC); review Codex R1 APPROVED, R1 MINOR chiuso | G-MIG-9 NOT_VERIFIED; regola firma Full non vuota su questo cleanup (decisione in P9-06/07) |
| T-MIG-P9-05 | T-MIG-P9-03, T-MIG-P9-04 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P9-05.md) | ARCH/DET/PLAN, ADR-MIG-001/002/003, registro MIG, CNF-03, status e guide operative allineati al cutover e al ritiro di Slint; descrizioni correnti collegate ai gate G-MIG-2..8 con i limiti dei dossier; gate documentale T-MIG-P9-05-doc-gate.py: 52 documenti classificati, documents_to_update vuoto, perimetro solo documentale (OFL.md runtime rifiutato); 1a0a5f2+b324025; review Codex round 1 CHANGES (R1 MAJOR, R2 MINOR), round 2 APPROVED | QG-8 PASS per la migrazione; solo documentazione, CI NOT_RUN; regola firma Full non vuota (due README non nel bundle, decisione in P9-06/07); G-MIG-9 NOT_VERIFIED |
| T-MIG-P9-06 | T-MIG-P9-04, T-MIG-P9-05 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P9-06.md) | candidato finale app 0.1.1-rc.5 (core 0.1.1-rc.3), source 39c1ffa dopo il cleanup, nessun tag: CI47354773784 e Desktop47354781681 success (installer rc.5 d388ce9f, exe installato 88cd0e23); suite Linux su CachyOS (core 1071/1079, adapter 99, frontend 207, xtask 22, script 50), smoke Wayland/relocated, audit di sicurezza, scorecard Full Linux PASS; Full Windows 31/31 nei job MSVC; Windows 11 VM install rc.3 e update rc.5 con dati conservati; manifest e digest in lintra-releases/desktop-0.1.1-rc.5; firma Full riusata per decisione dell'autore con nuova esecuzione; c1efb12+39c1ffa+2de1823; review Codex round 1 APPROVED | G-MIG-9 NOT_VERIFIED; Windows 11 senza scenari Full interattivi; artefatti solo locali senza backup; G-REL aperto |
| T-MIG-P9-07 | T-MIG-P9-01, T-MIG-P9-02, T-MIG-P9-03, T-MIG-P9-04, T-MIG-P9-05, T-MIG-P9-06, T-MIG-P9-08 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P9-07.md) | gate finale [G-MIG-9](docs/verification/unified-post-m9/G-MIG-9.md) sul codice 39c1ffa (app 0.1.1-rc.5): firme LocalOnly e Full, Windows 11 NSIS offline, CachyOS smoke, rollback, cutover e ritiro di Slint, documenti, CI47354773784 e desktop47354781681; diff final da cb70bee (golden invariati, final_diff.py), RSK-MIG-01..10 (06 aperto verso G-SIOC1/G-CADUI), scoreboard verso G-REL; handoff e change log in docs/migration/MAINTENANCE_HANDOFF.md; solo documentazione; 92c2d7e; review Codex round 1 APPROVED, R1 MINOR corretto nella chiusura | G-MIG-9 PASS con limiti (LocalOnly nativo su 2edfe80, Full Windows da CI, Windows 11 parziale su rc.5); G-REL aperto |
| T-MIG-P9-08 | T-MIG-P9-01, T-MIG-P7-09 | DONE | [Dossier](docs/verification/unified-post-m9/T-MIG-P9-08.md) | Full accettato dall'autore il 4/12 su 2baa48d ([report di firma](docs/verification/unified-post-m9/T-MIG-P9-08-FULL-SIGNOFF.md)); scorecard Full rieseguita su 2baa48d: Linux PASS 44/44 (contratto 18, bridge 13, nativo 12 + XLSX = CLI), riga Windows PENDING per decisione dell'autore con 31/31 test Full MSVC ok nella CI 2edfe80; visibilità capability: security_audit.py 27/27 (mozilla.org ammesso, regressione da P8-02), solo lintra_ipc, operazioni inventate rifiutate, nessuna operazione storica/approvazione/persistenza; regola di cutover sui file di prodotto provata su 8 alberi sintetici; a80e80c; review Codex round 2 APPROVED | Firma valida per P9-03 solo con file di prodotto identici a 2baa48d; Windows 11 nativo non riprovato; G-MIG-9 NOT_VERIFIED |

U-FIX-01..05 DONE: G-HARD PASS con CI42990775714 sucb70bee,7 job richiesti positivi.
U-NORM-03 DONE per backend normativo,21 oracle3volte/OS; U-NORM-04 DONE il 15/12, G-SIOC1 PASS con limiti.
T-MIG-P0-01..08 DONE; G-MIG-0 PASS per governance e ingresso agli spike, non per runtime/installer.
U-OPS-07 DONE documentale; U-OPS-03 preflight sospeso sull'integrazione root/worker Tauri reale, nessun DONE implicito.
**T-MIG-P1-01 DONE** per spike nativo Linux personale: build debug/Clippy e IPC-render/capture Wayland PASS. P1-02 build CI43014153420 e collaudo Win11 PASS; P1-03 DONE personale. U-PERF-01 DONE per volumi aggregati/oracle. U-OPS-04 DONE dopo CI43078048297 SUCCESS su3aa0d14 (SMB/drive mappato e Linux PASS); U-REL-03 DONE, G-DUR PASS software sulla stessa CI positiva;hardware NOT_TESTED_HARDWARE. P1-04 BLOCKED sul contenimento TCP Windows; P1-05 DONE per profilo/font/DPI100% osservati. P1-06/07 e P2/P3 attendono i prerequisiti. G-MIG-1 aggregato e gli altri gate futuri restano NOT_VERIFIED. Nessuna task indipendente READY, NO_READY_TASK.
Le task non avviate non hanno CI/evidenze implicite. SHA dei dossier risolvibile
con `git log --format=%H -- <percorso-dossier>`, evitando hash autoreferenziali.
U-GOV è sola governance: nessun dato, schema, golden o comportamento modificato.


Handoff 12 novembre2026: U-OPS-04 e U-REL-03 chiuse con evidenze CI effettive;
**31/128 DONE (24,2%)**,97rimanenti. Per questa chiusura solo documenti/log/receipt:
nessun nuovo runtime o CI duplicata. Snapshot dei prerequisiti e dei residui in
`docs/verification/unified-post-m9/U-REL-03-qualification-43078048297.json`.
Prossimo passo del piano invariato: rendere disponibile il collaudo Windows11
clean-room P1-02; build MSVC/NSIS già positiva ma insufficiente per quel gate.
U-OPS-03/U-NORM-04 attendono integrazione Tauri reale; non diventano DONE per
permettere U-OPS-06/08 o G-SIOC1. **NO_READY_TASK**, nessuna delega/background.

Prima ripresa 13 novembre2026 (precedente al mandato amministrativo): recepita in AGENTS.md la direttiva sull'uso selettivo
della VM, senza nuovi gate o task. Per il requisito nativo già previsto da
P1-02 verificati SSH `lintra-win`/`lintra-agent`, preflight in sola lettura e
digest dei due artefatti CI esistenti. Nessun avvio VM, sync, build, installazione
o smoke. Blocco ristretto alla clean-room ripristinabile e ai passaggi elevati/
due account da predisporre o verificare oltre il solo accesso SSH standard; chiesta
disponibilità all'autore. Dettagli e risultati nel dossier P1-02. **31/128 DONE**
e gate invariati; nessuna task indipendente READY.


Handoff successivo 13 novembre2026: mandato amministrativo della sola VM
recepito in AGENTS.md, accessi standard/admin verificati, snapshot attuale
ripristinato prima e dopo le prove. **T-MIG-P1-02 DONE** sull’installer esatto
CI43014153420/bdca1cf: NSIS offline perMachine nei casi runtime presente e
realmente assente dai percorsi/registrazioni, due account standard con desktop/
ACK/capture reali, ACL e conservazione sintetica SQLite/config, uninstall e
ripristino finale PASS. Distinti: assenza preparata controllata vs OS nuovo,
sentinelle vs persistenza prodotto, VM vs CI e gate aggregato futuro.
**32/128 DONE (25,0%)**,96rimanenti. Evidenze nel dossier P1-02; nessun nuovo
gate VM ricorrente o requisito di completamento. P1-04 e P1-05 READY; scegliere
**T-MIG-P1-04** in sequenza, AUTO_CONTINUE. P1-06/07 e P2/P3 non ancora READY.

Avvio sequenziale P1-04: guard origine/navigazioni/popup e prova CSP/ACL nativa
implementati nello spike; Linux strict/unit/Clippy/smoke/security PASS. Windows
MSVC e CI del delta in corso; task IN_PROGRESS, nessun DONE o G-MIG-1 anticipato.


Handoff P1-04 successivo: CI43437870531 SUCCESS su337697d, distinta dal nuovo
filtro SDK. Riprodotto GET di navigazione Windows nonostante il guard; filtro
WebResourceRequested lo elimina. Restano3TCP senza dati: prova zero-network
FAIL esplicita, P1-04 BLOCKED e G-MIG-1 NOT_VERIFIED. Linux0TCP/0HTTP PASS,
3 test/Clippy MSVC PASS; nuova CI richiesta per il delta. P1-02 conserva DONE;
32/128 DONE invariato. Proseguire sequenzialmente con P1-05 indipendente READY.


Handoff P1-05, 13 novembre2026: **T-MIG-P1-05 DONE**. Runtime413b7e4,
CI43494464261 SUCCESS (4test/Clippy/MSVC/NSIS); Wayland/WebKitGTK2.54.2
e Win11/WebView2157.0.4341.46 nel desktop standard/sessione1: font locali,
corpo14/titolo28CSSpx, scala100%, viewport e capture PASS, exit0. Win32DPI96
coerente; nessuna pixel parity universale o qualifica di scale non osservate.
Corretto solo il launcher PowerShell5 per il titolo Unicode; app byte-identica
alla CI, primo FAIL conservato. Tentativo build SSH255 distinto dalla ripresa
riuscita e dal binario CI esatto. VM inizialmente spenta, avviata per il requisito
nativo di questa task, poi ripristinata al checkpoint esistente: modifiche
console/task rimosse, accessi standard/admin conservati e stato finale shut off
verificato dopo virsh shutdown. Nessun gate VM ricorrente o nuova milestone.
**33/128 DONE (25,8%)**,95rimanenti. P1-04 resta BLOCKED su3TCP Windows,
P1-07/06 e P2/P3 attendono quel prerequisito; U-OPS-03/U-NORM-04 attendono
integrazione reale. Nessuna NOT_STARTED con dipendenze tutte DONE:
**NO_READY_TASK**. Le prove P1-05 non risolvono il blocco di rete P1-04.

Ripresa 14 novembre 2026: conservata la frontiera c33cdb8 (33/128 DONE).
Recepita la direttiva sulle verifiche progressive in AGENTS.md; setup skill
esclusivamente utente, ricevuta fuori repo in ~/.codex/setup-evidence/.
Ripresa la diagnosi/correzione circoscritta P1-04 con Connection-Allowlist
sulle risposte asset Windows, senza cambiare CSP/ACL o criterio zero TCP.
Cinque test Rust mirati e Clippy Linux PASS; sorgenti/font/dist identificati
da manifest di39file, cache MSVC riutilizzata. Prove Windows del delta in corso:
il precedente blocco resta aperto fino a evidenza nativa e CI pertinenti.
Nessuna suite workspace/golden/CI/Windows avviata per il solo setup globale.


Handoff P1-04,14 novembre2026: **DONE**, commit608ccdc eCI43595367523 SUCCESS.
Contenimento pre-trasporto e recovery del documento integrati, checkpoint
sintetico privato senza storage web; invarianti CSP/ACL e zeroTCP invariati.
9test Rust, Clippy/TS, native Wayland eWin11 PASS; VM ripristinata/spenta.
**34/128 DONE (26,6%)**. Avviata in sequenza **T-MIG-P1-07** sul nuovo artefatto
CI; nessuna nuova build/CI o regressione workspace richiesta per la sola prova
installer. P1-06/G-MIG-1 attendono gli esiti effettivi di07. AUTO_CONTINUE.


Handoff P1-07,14 novembre2026: **DONE**. Nuovo installer CI43595367523
installato/disinstallato offline nel guest; desktop standard, security0TCP0HTTP,
conservazione di SQLite/config e ripristino/spento PASS. Driver focus Windows
corretto e provato senza cambiare gli input compilati o generare CI equivalente.
**35/128 DONE (27,3%)**. Avviata la decisione tecnica **T-MIG-P1-06** sui dossier
nativi esistenti; nessuna suite o ciclo VM aggiuntivo per consolidare il gate.


Handoff P1-06,14 novembre2026: **DONE — G-MIG-1 GO/PASS** per fattibilità
nativa dello spike. Windows Server/build, Win11/installer/desktop e CachyOS
restano evidenze distinte; runtime/scale/limiti sono espliciti. Nessuna nuova
CI o regressione per il consolidamento; tutte le acceptance del piano intatte.
**36/128 DONE (28,1%)**. Iniziata **T-MIG-P2-01** sui boundary già ratificati e
sui reali entrypoint Rust; nessun nuovo adapter di prodotto prima diG-MIG-2.


Handoff P2-01,14 novembre2026: **DONE** sui boundary già ratificati. Diagrammi
processo/ownership collegati ai servizi reali, nessuna dipendenza WebView nel
core e nessun nuovo bridge. Distinte RunStatus/completeness/evaluation e autorità
storica non deserializzabile. **37/128 DONE (28,9%)**. Prosegue **P2-02**:
wire/limiti concreti da qualificare e ratificare aG-MIG-2, non firme già approvate.


P2-02,14 novembre2026: proposta `MIG-IPC-WIRE-V1-2026-11-14` pronta per
ratifica, non DONE.71vettori stdlib PASS; buffer raw/UTF-8/1MiB/depth32,
versione1, correlazione e taxonomy separata dagli esiti normativi. Il codec è
reference di design, non bridge o qualifica nativa Rust↔TS. Parametri concreti
nuovi da approvare secondo l’acceptanceP2-02; nessuna nuova richiesta D01–D15.
P2-03 e successive attendono il prerequisito; non avviare P3 prima diG-MIG-2.


Ratifica P2-02,14 novembre2026: **DONE**, sette precisazioni dell’autore
conservate integralmente. `schemaVersion = 1` envelope/DTO,1MiB completo
bidirezionale,32livelli, categorie errore esplicite;84vettori mirati PASS.
Niente dataset/raw sanitario/bulk diagnostici in IPC, nessun nuovo consenso
per dettagli ordinari. **38/128 DONE (29,7%)**; avviataP2-03 e successivaP2-04
secondo dipendenze. G-MIG-2 resta aperto; nessun bridge, CI o VM anticipati.


P2-03,14 novembre2026: **DONE** design identità/ownership/stati;53casi PASS.
Nessun successo anticipato da RunCompleted, ack prima di sostituzione, esiti
tecnici e normativi separati;39/128 DONE (30,5%). Prosegue **P2-04** con slot
progresso e terminale distinti, senza nuove firme core o bridge anticipati.


P2-04,14 novembre2026: **DONE** design progresso bounded/terminale indipendente;
49scenari e regressione53lifecycle PASS, nessun rerun del workspace/CI/VM.
**40/128 DONE (31,25%)**. Prosegue **P2-05** su paging/offset/filtri Rust, poi
contratti dettaglio ed export. Tutti i gate applicativi rimangono aperti.


P2-05,14 novembre2026: **DONE** design paging/query.70casi PASS, finestra
massimo2pagine/128righe per pagina e cap intero1MiB. Indici/file/valori restano
Rust; nessun raw sanitario o bulk in IPC.41/128 DONE (32,0%). ProsegueP2-06
su dettaglio minimo e domini catturati; nessuna nuova CI o VM automatica.


Blocco P2-06..09,15 novembre2026: **DONE nel perimetro design**. Dettaglio58
casi ed export60 PASS; ACL effettive generate auditate con input nativi
608ccdc invariati; harness parity definito su14scenari/64file e attesi
indipendenti. Non è nuova parity nativa o funzionalità Rust di prodotto.
**45/128 DONE (35,2%)**. **P2-11 IN_PROGRESS**: Full DTO/ownership e18casi
pubblicati, verifica locale PASS; acceptance approvativa pendente.
[Pacchetto G-MIG-2 pronto](docs/migration/ipc-v1/G-MIG-2_REVIEW.md), ancora
NON APPROVED. Il gate è richiesto esplicitamente prima del bridge/P3; la
ratifica P2-02 non lo supera. P2-10 non DONE e nessuna approvazione inventata.
64digest di evidenze P2 controllati senza mismatch, grafo128task/140fonti
invariato. Nessuna nuova suite Rust/CI/VM per questi contratti. Prossimo
avanzamento dopo ratifica complessiva: chiudere P2-11/P2-10, avviare P3.


15 novembre2026: autore approva esplicitamente **G-MIG-2 e avvioP3** sul
pacchetto45fce38. P2-11/P2-10 DONE,47/128 (36,7%); avviataP3-01 scaffold
affiancato. Nessuna ripetizione CI/VM o reference Python per la sola ratifica.


P3-01 implementata su c8ad22e:4file Rust nel nuovo adapter, manifest/lock
separati e core/CLI/Slint invariati. Build release Linux e2test Rust mirati
PASS, frontend strict PASS. CI Windows43731922567 in corso; task non DONE.
Corretto separatamente il comando YAML inline del workflow diagnostico
SQLite (persistence::), senza cambiare il comando di test o il suo trigger
manuale. La failure43731921269 non ha eseguito job/test SQLite.


Blocco funzionale P3, 15 novembre 2026: **P3-03/04/05 DONE**, **52/128 DONE**.
Dispatcher Rust e client TS bounded v1 integrati con asset/font locali e
provenienza preservata; nessun servizio di validazione anticipato. Fonte
runtime ce344d4; CLI/Slint/core/lock/golden invariati. Regole LF circoscritte
in `.gitattributes` correggono il primo FAIL asset Windows senza normalizzare
i test. CI desktop43758529844 **SUCCESS Linux/Windows**, 16 test Node per OS,
11 Rust Linux/12 Windows e smoke nativi PASS. Regressione locale workspace
core/CLI/Slint e doc test exit0; log/receipt conservati nel dossier P3-06.
**P3-06 IN_PROGRESS / WAITING_GATE** sulla CI ufficiale43758531087 dello stesso
SHA; G-MIG-3 ancora NOT_VERIFIED, G-MIG-4..9/G-REL invariati. Il run legacy
precedente è stato cancellato dalla concurrency esistente, non qualificato.
Nessuna VM, installer o subagente. Nessuna nuova task indipendente READY:
prossima **P4-01 soltanto dopo G-MIG-3 effettivo**, senza nuove ratifiche.


Ripresa 15 novembre 2026: **P3-06 DONE / G-MIG-3 PASS**, 53/128. Verificati
su ce344d4 tutti gli step QG-1/2/3 nativi Linux/Windows e la CI desktop con
smoke. L'attesa aggregata della pipeline ufficiale era più ampia dei criteri
P3: nessuna acceptance modificata e nessuna intera CI dichiarata SUCCESS
mentre ancora in corso. Dossier/receipt conservano ogni singolo step.
**AUTO_CONTINUE P4-01**, poi P4-02/03 nel blocco coerente secondo dipendenze.


Blocco P4-01/02/03, 15 novembre 2026: **56/128 DONE**. Library condivisa
per acquisizione bundle/preflight, broker nativo senza path in JS, parametri
tipizzati e snapshot immutabile LocalOnly/Full. 23 Rust/24 Node/8 Slint PASS
locali, lint/typecheck/build/Clippy PASS, picker GTK reale selezione e teardown
PASS; prima prova del driver di teardown FAIL conservata e corretta.
CI MSVC del blocco in avvio; nessuna qualifica Windows UI anticipata.
La precedente CI ufficiale P3 43758531087 è ora interamente SUCCESS.
G-MIG-4 aperto; **AUTO_CONTINUE P4-04**, poi progresso/cancel/esito.

Ripresa 17 novembre 2026: mandato autore per workflow monoagente e una sola
verifica/attivazione CI dopo implementazione di un blocco funzionale coerente.
Selezionato P4-04/05/06; baseline d78e8d0, branch work/p4-native-lifecycle.
Worker parziale completato con progresso/cancel, report legato al RunRef e
shutdown con join. Blocco IN_PROGRESS fino agli esiti finali locali e nativi;
56/128 DONE invariato, nessun gate o prerequisito sostituito. Nessuna delega,
VM, modifica aiproto/istruzioni/CI. P4-07 e Full attendono la qualifica del blocco.

Checkpoint locale P4-04/05/06 del 17 novembre: implementazione completa,
32 Rust/28 Node/25 regressioni PASS; un ignored GTK preesistente esplicito.
Fmt/Clippy/lint/strict/build e smoke nativo React/IPC PASS. Dossier e receipt
con digest dei sorgenti/log conservati; stato WAITING_GATE sulla CI desktop
Linux/Windows del commit del blocco. L'autore richiede stop dopo commit/push,
con completamento della CI necessaria: nessuna task successiva autorizzata
in questa ripresa. G-MIG-4/G-REL aperti e conteggio56/128 invariato.

Pubblicazione del blocco isolata su work/p4-native-lifecycle-publish dal parent
remoto fa57d35. Commit locale originario f6318d6 e tre precedenti commit locali
di governance/configurazione conservati nel worktree originale, non inviati.
Parità byte degli input runtime verificata rispetto alla build locale; incluse
le due correzioni native preesistenti di d78e8d0. Autorizzazione autore al
push del blocco e completamento CI; repository pubblico di UraganoAngelina
verificato in sola lettura. Hook e configurazioni preservati.

Chiusura blocco P4-04/05/06, 17 novembre 2026: **DONE**, **59/128 (46,1%)**,
69 rimanenti. Runtime5e3acdb, CI44065663299 **SUCCESS** per entrambi i job
Linux/Windows e i singoli step nativi Rust/TS/build/smoke. Parità completa
degli input runtime con il commit locale f6318d6 verificata; il commit di
chiusura aggiunge soltanto evidenze/status, senza duplicare CI. G-MIG-4 e
G-REL restano aperti; UI prodotto e Full appartengono ai blocchi successivi.
**STOP richiesto dall'autore dopo commit/push e CI: nessuna nuova task.**
Prossime tecnicamente disponibili P4-07 e P4-11, da riprendere solo su mandato.

Chiusura T-MIG-P4-07, 18 novembre 2026: **DONE**, **60/128 (46,9%)**, 68
rimanenti. Autore Codex (Lane 3), commit 565623b + correzione 3b15f0a; review
Claude CHANGES al round 1 e approve al round 2 su 3b15f0a; approvazione umana
registrata; merge locale f358db6. Gate di merge locale (9 comandi
configurati) PASS: 1.146 test Rust e 28 Node superati, 0 falliti, 10 ignored
preesistenti; log `gate-merge-1795013997.log`, SHA-256
a54a1324cbd9ef901ae1ff245d1edeca86911f82adc57c30c1c7b90f393b22ad, conservato
nell'archivio locale del runtime dismesso. Integration è stata poi ricostruita
linearmente sul remoto 9171501 senza i commit di governance AIProto: i commit
pubblicati a68d17d e 5e9cacd riapplicano 565623b/3b15f0a e il codice è
identico byte per byte a quello di f358db6 (differiscono solo file di
istruzioni agenti). Nessuna CI remota o prova Windows su questi SHA: la qualifica nativa resta al checkpoint del
blocco P4, come per P4-01..03. G-MIG-4 e G-REL aperti. Workflow AIProto
dismesso; sviluppo successivo autorizzato all'autore Claude, review Codex. Prossime tecnicamente disponibili P4-08 e P4-11.

Chiusura T-MIG-P4-08, 19 novembre 2026: **DONE**, **61/128 (47,7%)**, 67
rimanenti. Autore Claude Code, commit ab679c5 su base 42aa890; review Codex
APPROVED senza rilievi, con repliche indipendenti (43 test nativi, Clippy,
fmt, 31 Node, lint, build) tutte exit 0; integrazione autorizzata dall'autore.
Nessuna CI remota o prova Windows su questo SHA: la qualifica nativa resta al
checkpoint del blocco P4. G-MIG-4 e G-REL aperti. Prossime tecnicamente
disponibili P4-09 e P4-11.

Chiusura T-MIG-P4-11, 19 novembre 2026: **DONE**, **62/128 (48,4%)**, 66
rimanenti. Autore Claude Code. Commit f97cb7c + rework 1f33be8, ribasati
linearmente dopo la chiusura P4-08. Review Codex CHANGES_REQUESTED, con il
solo rilievo P411-01 (E0609 nei test combinati con P4-08), corretto nel
rework. L'autore ha autorizzato l'integrazione senza una seconda review Codex.
Gate di merge locale PASS sull'albero integrato: 47 test nativi, 32 Node e
1.112 workspace (con e senza all-features), Clippy, fmt, build, smoke; log
`T-MIG-P4-11.merge-gate.log` fuori repo, SHA-256 f1a903b2…cd3c. Nessuna CI
remota o prova Windows: la qualifica resta al checkpoint del blocco P4.
G-MIG-4 e G-REL aperti. Prossime tecnicamente disponibili P4-09 e P4-12.

Chiusura T-MIG-P4-09, 19 novembre 2026: **DONE**, **63/128 (49,2%)**, 65
rimanenti. Autore Claude Code, commit 5027ee4 + rework 7d5cdbc. Review Codex
CHANGES_REQUESTED al round 1 (P409-01: tetto di 64 fonti; P409-02: guardia
`rule.when` omessa) e APPROVED al round 2, senza rilievi e con repliche
indipendenti (55 nativi, 38 Node, Clippy, DSL, riproduzioni 64/65 fonti).
Integrazione autorizzata dall'autore: fast-forward di integration su
7d5cdbc. Nessuna CI remota o prova Windows: la qualifica resta al checkpoint
del blocco P4. G-MIG-4 e G-REL aperti. Prossima tecnicamente disponibile
P4-12, poi P4-10.

Chiusura T-MIG-P4-12, 19 novembre 2026: **DONE**, **64/128 (50,0%)**, 64
rimanenti. Autore Claude Code, commit cab4a04 su base 02f5000 (sviluppato da
56627a1 e ribasato dopo P4-09). Review Codex APPROVED senza rilievi, con
repliche indipendenti (58 nativi, 38 Node, lint, build, fmt, Clippy) tutte
exit 0. Integrazione autorizzata dall'autore: fast-forward di integration su
cab4a04, nessun push. Nessuna CI remota o prova Windows: la qualifica resta al
checkpoint del blocco P4. G-MIG-4 e G-REL aperti. Prossima tecnicamente
disponibile P4-10, ultima task del blocco P4.

Chiusura T-MIG-P4-10, 19 novembre 2026: **DONE**, **65/128 (50,8%)**, 63
rimanenti. Autore Claude Code, commit 40ebd23+8ec47f8 su base ec6a9e0. Review
Codex round 1 CHANGES_REQUESTED (P410-01 BLOCKER, protezione input via alias),
round 2 APPROVED con repliche indipendenti (62 nativi, 41 Node, lint, build,
fmt, Clippy, sonda P410-01) tutte exit 0. Integrazione autorizzata
dall'autore: fast-forward di integration su 8ec47f8. Tutte le task del blocco
P4 sono DONE; G-MIG-4 resta aperto fino al checkpoint CI nativo Linux/Windows
del blocco. G-REL aperto. Prossimo passo: checkpoint G-MIG-4, poi T-MIG-P5-01.

Checkpoint G-MIG-4, 20 novembre 2026: **PASS** su 1ab34d8 (fix test-only del
`dead_code` Windows emerso nella CI44588006731 su 1ea8220). Push autorizzato di
integration e work/p1-foundations allo stesso SHA; CI44706977518 (7 job,
Verify MSVC 3.287 e Linux 3.323 test, layer, JSONL byte-identici, snapshot
cross-OS, profili memoria) e Desktop adapter 44706949307 (61/62 nativi, 41
Node, smoke X11) tutte success. Non qualifica Windows 11, installer o release:
G-MIG-8 e G-REL aperti. Conteggio task invariato 65/128. Prossima
tecnicamente disponibile T-MIG-P5-01.

Chiusura T-MIG-P5-01, 20 novembre 2026: **DONE**, **66/128 (51,6%)**, 62
rimanenti. Autore Claude Code, commit funzionali e3c316c+e726310 (prove
e1874f6, documentazione 3af2b3b) sul checkpoint G-MIG-4 73e28ee. Review
Codex round 1 BLOCKED (P501-01 consegna non isolata, P501-02 prove Windows
assenti), round 2 BLOCKED (P501-03 scala 2×), round 3 APPROVED con P501-04
MINOR documentale corretto. La prova a 200% su Windows ha rivelato una
finestra aperta oltre lo schermo: corretta in e726310 (finestra dentro la
work area su Windows). Evidenze native 1×/2× Linux e Windows 11 VM sui
binari finali. Commit separato dell'autore 8337525 (CLAUDE.md, graphify-out)
incluso su sua richiesta. Integrazione autorizzata dall'autore:
fast-forward di integration e work/p1-foundations, nessun push. CI remota sul
delta NOT_RUN, al checkpoint del blocco P5. G-MIG-5 e G-REL aperti. Prossima
tecnicamente disponibile T-MIG-P5-02.

Chiusura T-MIG-P5-02, 20 novembre 2026: **DONE**, **67/128 (52,3%)**, 61
rimanenti. Autore Claude Code, commit 375e42b su base ad974a5. Review Codex
round 1 APPROVED senza rilievi, con repliche indipendenti (lint, 60 Node,
build, test Slint 8+1, probe IPC su 133 descrittori/3 pagine e risposte fuori
ordine, quattro scenari nativi Linux) tutte PASS. Integrazione autorizzata
dall'autore: fast-forward di integration e work/p1-foundations, nessun push.
CI remota, prova Windows e scala 2× del form NOT_RUN, al checkpoint del
blocco P5. G-MIG-5 e G-REL aperti. Prossime tecnicamente disponibili
T-MIG-P5-03 e T-MIG-P5-04.

Chiusura T-MIG-P5-03, 23 novembre 2026: **DONE**, **68/128 (53,1%)**, 60
rimanenti. Autore Claude Code, commit 7459f00 e rework ac54595 su base
cdf8373. Review Codex round 1 APPROVED con due MINOR (P503-01 messaggio del
primo errore, P503-02 focus dopo Esc), corretti nel rework; round 2 APPROVED
senza nuovi rilievi, con repliche indipendenti (lint, 69 Node, build, hash
delle 16 capture, Esc→Spazio→Esc sul dialogo nativo reale) tutte PASS.
Integrazione autorizzata dall'autore: fast-forward di integration, nessun
push. CI remota, dialogo Windows e scenario BOM nativo NOT_RUN, al checkpoint
del blocco P5. G-MIG-5 e G-REL aperti. Prossima tecnicamente disponibile
T-MIG-P5-04.

Chiusura T-MIG-P5-04, 23 novembre 2026: **DONE**, **69/128 (53,9%)**, 59
rimanenti. Autore Claude Code, commit 9ac6834 su base 9ff674d. Review Codex
round 1 APPROVED senza rilievi, con repliche indipendenti (lint, 76 Node,
build, probe delle 8 combinazioni e del cambio formato a dialogo aperto, hash
di binario e 18 capture, due scenari nativi Linux) tutte PASS. Integrazione
autorizzata dall'autore: fast-forward di integration, nessun push. CI remota,
Windows/WebView2, matrice DPI e screen reader NOT_RUN, al checkpoint del
blocco P5. G-MIG-5 e G-REL aperti. Prossima tecnicamente disponibile
T-MIG-P5-05.

Chiusura T-MIG-P5-05, 23 novembre 2026: **DONE**, **70/128 (54,7%)**, 58
rimanenti. Autore Claude Code, commit fd2a63a e rework d9bf2bb su base
81b4006. Scope esteso autorizzato dall'autore: D09 completo (core additivo,
estensione additiva IPC v1 `docs/migration/ipc-v1/BUDGET.md`, backend Tauri,
React). Review Codex round 1 CHANGES_REQUESTED (P505-01..04 MAJOR), corretti
nel rework; round 2 APPROVED senza nuovi rilievi. Integrazione autorizzata
dall'autore: fast-forward di integration, nessun push. CI remota (generale e
desktop, il delta tocca il core), Windows/WebView2 e `%APPDATA%` NOT_RUN, al
checkpoint del blocco P5. G-MIG-5 e G-REL aperti. Prossima tecnicamente
disponibile T-MIG-P5-06.

Chiusura T-MIG-P5-06, 23 novembre 2026: **DONE**, **71/128 (55,5%)**, 57
rimanenti. Autore Claude Code, commit 6b6a961 e rework e80c76c su base
3a5d685. Solo frontend desktop più un test Rust: produzione Rust, IPC v1 e
core invariati. Review Codex round 1 APPROVED con due MINOR non bloccanti
(P506-01 cancel escluso in finalizing, P506-02 risposta cancel persa),
chiusi su richiesta dell'autore nel rework; round 2 APPROVED senza rilievi
aperti. Integrazione autorizzata dall'autore: fast-forward di integration,
nessun push. CI remota, Windows/WebView2 e `npm ci` con i pin esatti NOT_RUN,
al checkpoint del blocco P5. G-MIG-5 e G-REL aperti. Prossima tecnicamente
disponibile T-MIG-P5-07.

Chiusura T-MIG-P5-07, 23 novembre 2026: **DONE**, **72/128 (56,3%)**, 56
rimanenti. Autore Claude Code, commit 3b314d0 e rework 9460199 su base
db3cd7c. Solo frontend desktop, notice e provenienza asset: Rust di
produzione, IPC v1 e core invariati. Review Codex round 1 CHANGES_REQUESTED
con un MAJOR (P507-01, collisione `about.ts`/`About.tsx` su filesystem senza
distinzione di maiuscole), corretto nel rework; round 2 APPROVED senza rilievi
aperti. Integrazione autorizzata dall'autore: fast-forward di integration,
nessun push. CI remota, Windows/WebView2 e `npm ci` con i pin esatti NOT_RUN,
al checkpoint del blocco P5. Inventario licenze Rust completo a P8-02. G-MIG-5
e G-REL aperti. Prossima tecnicamente disponibile T-MIG-P5-09.

Chiusura T-MIG-P5-09, 23 novembre 2026: **DONE**, **73/128 (57,0%)**, 55
rimanenti. Autore Claude Code, commit ebef511 su base 95ed944. Solo frontend
desktop, test e harness nativo: Rust di produzione, IPC v1 e core invariati
(backend Full già presente da P4-11/P4-12). Review Codex round 1 APPROVED
senza rilievi BLOCKER, MAJOR o MINOR. Integrazione autorizzata dall'autore:
fast-forward di integration, nessun push. CI remota, Windows/WebView2 e `npm ci`
con i pin esatti NOT_RUN, al checkpoint del blocco P5. Monitor Full per
tracciato e pass a P5-10. G-MIG-5 e G-REL aperti. Prossima tecnicamente
disponibile T-MIG-P5-10.

Chiusura T-MIG-P5-10, 23 novembre 2026: **DONE**, **74/128 (57,8%)**, 54
rimanenti. Autore Claude Code, commit 98bdf80 su base 76f709d. Scope esteso
autorizzato dall'autore: il campione di progresso nomina il tracciato con
l'handle di piano (adapter Rust desktop; forma DTO, IPC v1 e core invariati);
monitor Full e terminali multi-pass in React. Review Codex round 1 APPROVED,
un MINOR documentale (P510-01, limite di 64 del decoder descritto in modo
inesatto) corretto nel dossier con questa chiusura, nessun rework funzionale.
Integrazione autorizzata dall'autore: fast-forward di integration, nessun
push. CI remota, Windows/WebView2 e `npm ci` con i pin esatti NOT_RUN, al
checkpoint del blocco P5. G-MIG-5 e G-REL aperti. Prossima tecnicamente
disponibile T-MIG-P5-08 (gate di parità del blocco P5).

Chiusura T-MIG-P5-08, 24 novembre 2026: **DONE**, **75/128 (58,6%)**, 53
rimanenti. Autore Claude Code, commit 797447b+3057a02 su base 5e7f078. Gate di
parità del blocco P5: parità LocalOnly/Full con il servizio diretto, flussi
P5-02..P5-10 nativi su Linux e Windows 11 VM (1× e 200%), chiusura durante un
run attivo. Scope esteso autorizzato dall'autore: su Windows la finestra è
creata nascosta, adattata alla work area e poi mostrata (difetto trovato dal
gate: 5 avvii su 32 fuori work area). Review Codex round 1 CHANGES (P508-01
budget dell'account nell'harness, P508-02 oracolo della chiusura, P508-03
prova 200%), round 2 APPROVED senza nuovi rilievi. Galleria UX approvata
dall'autore. Push autorizzato (integration fino a 5e7f078 e
work/T-MIG-P5-08); CI45394234948 e Desktop adapter45394240320 SUCCESS su
3057a02. Integrazione autorizzata: fast-forward di integration. `npm ci` con i
pin esatti NOT_RUN in locale (Node 26.13.1), coperto dalla CI. **G-MIG-5
PASS**; G-REL aperto. Direttiva dell'autore per le task UI successive:
seguire fedelmente `lintra_ui_references` (UI SaaS moderna e responsive).
Prossima tecnicamente disponibile T-MIG-P6-01.

Chiusura T-MIG-P6-01, 24 novembre 2026: **DONE**, **76/128 (59,4%)**, 52
rimanenti. Autore Claude Code, commit 8c483dd+2a6d836 su base 3a91a11.
DataGrid DOM virtualizzata e paginata (TanStack Table/Virtual, ≤ 2 pagine da
128 righe nel renderer, 1.000.000 di diagnostiche nei test). Scope esteso
autorizzato dall'autore: stack DEC-MIG-08 completo, redesign della shell
secondo `lintra_ui_references`, grafici dei risultati sempre visibili con
qualifica di completezza, messaggio/atteso/trovato nelle righe (emendamento
datato di `PAGING.md`), conteggi per tracciato nel core. Review Codex round 1
CHANGES (P601-01, grafici senza qualifica con `report_about` in lettura o
fallito), round 2 APPROVED senza nuovi rilievi. Integrazione autorizzata
dall'autore: fast-forward di integration, nessun push. CI remota,
Windows/WebView2 e `npm ci` con i pin esatti NOT_RUN, al checkpoint del blocco
P6. G-MIG-6 e G-REL aperti. Prossima tecnicamente disponibile T-MIG-P6-02.

Chiusura T-MIG-P6-02, 25 novembre 2026: **DONE**, **77/128 (60,2%)**, 51
rimanenti. Autore Claude Code, commit a9470ac su base d0efe88. Cinque filtri
della vista Slint (codice, ID campo, ID record, codice fiscale, riga) inviati
come digitati alla query Rust di P4-08: corrispondenza esatta, nessun
trim/casefold, nessun ordinamento o ricerca libera nel renderer; risposte
tardive di una query sostituita scartate, filtri legati al RunRef e azzerati
da un nuovo report. Review Codex round 1 APPROVED senza rilievi
(`lintra-review-handoffs/T-MIG-P6-02-CODEX-REVIEW.md`). Integrazione
autorizzata dall'autore: fast-forward di integration, nessun push. CI remota
e Windows/WebView2 NOT_RUN, al checkpoint del blocco P6. G-MIG-6 e G-REL
aperti. Prossima tecnicamente disponibile T-MIG-P6-03.

Chiusura T-MIG-P6-03, 25 novembre 2026: **DONE**, **78/128 (60,9%)**, 50
rimanenti. Autore Claude Code, commit e9fa7cc su base 860e88b. Selezione
delle righe per ordinale nella query (clic e tasti Slint entro la pagina),
dettaglio fissato da Rust con `results_select`, conservato tra le pagine e
azzerato da una nuova query come da IPC v1 `DETAIL`/`PAGING`; pannello
«Dettaglio controllo» con codice, messaggio, riga, tracciato, campo, ID
record, valore letto e atteso come testo, testo completo a finestre da
16 KiB e contesto a pagine da 64 su richiesta; nessun HTML iniettato;
codice fiscale ed episodio non mostrati. Review Codex round 1 APPROVED
senza rilievi (`lintra-review-handoffs/T-MIG-P6-03-CODEX-REVIEW.md`).
Integrazione autorizzata dall'autore: fast-forward di integration, nessun
push. CI remota, Windows/WebView2 e `npm ci` con i pin esatti NOT_RUN, al
checkpoint del blocco P6. G-MIG-6 e G-REL aperti. Prossima tecnicamente
disponibile T-MIG-P6-04.

Chiusura T-MIG-P6-04, 25 novembre 2026: **DONE**, **79/128 (61,7%)**, 49
rimanenti. Autore Claude Code, commit 46995e4 su base 61ebb06. Nel pannello
di dettaglio «Posizione in byte» (`start–end` come in Slint, testo u64 di
Rust) e «Guida al campo» con il testo di `field_format_guide` sullo schema
catturato, letto per intero su richiesta; nessuna regola ricostruita nel
renderer. Snapshot Rust dei testi di guida/posizione dello schema sintetico
accanto all'oracolo esistente; snapshot Node del riquadro. Review Codex
round 1 APPROVED senza rilievi (`lintra-review-handoffs/T-MIG-P6-04-CODEX-REVIEW.md`).
Integrazione autorizzata dall'autore: fast-forward di integration, nessun
push. CI remota, Windows/WebView2 e `npm ci` con i pin esatti NOT_RUN, al
checkpoint del blocco P6. G-MIG-6 e G-REL aperti. Prossima tecnicamente
disponibile T-MIG-P6-05.

Chiusura T-MIG-P6-05, 25 novembre 2026: **DONE**, **80/128 (62,5%)**, 48
rimanenti. Autore Claude Code, commit 4b2b62f+04af32e su base 315b641.
Sezione «Dominio ammesso» nel pannello di dettaglio: dichiarazioni del campo
su richiesta (`results_sources`, pagine di 64, tipo/origine/guardia e
confronto di Rust) e valori di una fonte alla volta (`results_domain`, pagine
di 64, cursore di Rust) come letterali di Rust; interi come testo, nessun
dominio calcolato nel renderer; non enumerabili e pagine vuote espliciti;
fonti reference elencate senza valori (P6-06). Modifica autorizzata del banco
di cattura: `TMPDIR` privato per scenario (spool al SIGTERM avevano riempito
`/tmp` in P6-04 ed esaurito la memoria nella prima campagna P6-05). Review
Codex round 1 APPROVED senza rilievi (`lintra-review-handoffs/T-MIG-P6-05-CODEX-REVIEW.md`).
Integrazione autorizzata dall'autore: fast-forward di integration, nessun
push. CI remota, Windows/WebView2 e `npm ci` con i pin esatti NOT_RUN, al
checkpoint del blocco P6. G-MIG-6 e G-REL aperti. Prossima tecnicamente
disponibile T-MIG-P6-06.

Chiusura T-MIG-P6-06, 26 novembre 2026: **DONE**, **81/128 (63,3%)**, 47
rimanenti. Autore Claude Code, commit dfadf53 su base 1ad7140. Le fonti
reference di «Dominio ammesso» si consultano come le altre: il renderer
interroga la lettura del worker Rust (`results_domain`, poi
`results_domain_state` con il `read_ref`), scarta le risposte superate,
mostra il SHA-256 preso da Rust dall'evidenza del run ed elenca valori solo
per evidenza verificata; `not_captured`, `degraded`, `unavailable`,
`unsupported` e `cancelled` sono dichiarati, mai un dominio vuoto valido.
Banco di cattura: bundle LocalOnly con F2 legato a un dataset reference
(digest reale o errato), 3 scenari. Review Codex round 1 APPROVED senza
rilievi (`lintra-review-handoffs/T-MIG-P6-06-CODEX-REVIEW.md`). Integrazione
autorizzata dall'autore: fast-forward di integration, nessun push. CI
remota, Windows/WebView2 e `npm ci` con i pin esatti NOT_RUN, al checkpoint
del blocco P6. G-MIG-6 e G-REL aperti. Prossima tecnicamente disponibile
T-MIG-P6-07.

Chiusura T-MIG-P6-07, 26 novembre 2026: **DONE**, **82/128 (64,1%)**, 46
rimanenti. Autore Claude Code, commit 4a6be32 su base 132be9f. Riepilogo di
Risultati senza conformità globale: tono di successo solo per Full completo
senza violazioni; LocalOnly completo neutro con «verifiche complete
nell'ambito richiesto»; parziale, troncato e annullato in avviso con
«verifiche parziali»; `report_about` non leggibile come «Esito non
disponibile» con alert; report vuoto qualificato per LocalOnly e per
controlli incompleti. Review Codex round 1 APPROVED
(`lintra-review-handoffs/T-MIG-P6-07-CODEX-REVIEW.md`), MINOR documentale
P607-01 (retry dei conteggi sovradichiarato) corretto nel dossier e
nell'handoff. Integrazione autorizzata dall'autore: fast-forward di
integration, nessun push. CI remota, Windows/WebView2 e `npm ci` con i pin
esatti NOT_RUN, al checkpoint del blocco P6. G-MIG-6 e G-REL aperti.
Prossima tecnicamente disponibile T-MIG-P6-08.

Mini-task fuori piano FIX-RUN-PROGRESS, 26 novembre 2026: integrata, non
conteggiata fra le 128. Barra di avanzamento indeterminata dell'analisi
disegnata in CSS (`style.css`, `.run progress`): dal redesign `8c483dd` il
preflight di Tailwind metteva un bordo sul `<progress>` e WebKitGTK lo
mostrava come blocco grigio fermo. Segmento ciano che scorre, fermo con
movimento ridotto, nessuna percentuale. Commit 616a281 (rebase di d7d33eb
su d2cae98, patch invariata, trailer `Task: FIX-RUN-PROGRESS` aggiunto per
il MINOR PRG-01). Review Codex round 1 APPROVED
(`lintra-review-handoffs/FIX-RUN-PROGRESS-CODEX-REVIEW.md`); evidenze
native fuori dal repository in `lintra-review-handoffs/FIX-RUN-PROGRESS-native/`.
Integrazione autorizzata dall'autore: fast-forward, nessun push. CI remota e
Windows/WebView2 NOT_RUN.

Chiusura T-MIG-P6-08, 27 novembre 2026: **DONE**, **83/128 (64,8%)**, 45
rimanenti. Autore Claude Code, commit 4291843 e 7aa8e58 su base a2d9f75.
«Salva il report» in Risultati: il renderer invia solo `report_ref` e
formato; dialogo, conferme di sovrascrittura e destinazione, writer canonici
e pubblicazioni restano in Rust. La receipt descrive due pubblicazioni
distinte, ruoli pubblicati, durabilità e pulizia. Review Codex round 1
CHANGES_REQUESTED (P608-01: un nuovo report perdeva l'export in corso;
P608-02: un nuovo salvataggio sovrascriveva un esito ignoto), corretti con
un export per istanza conservato fino al receipt; round 2 APPROVED
(`lintra-review-handoffs/T-MIG-P6-08-CODEX-REVIEW.md`), MINOR documentale
P608-03 corretto nel dossier. Integrazione autorizzata dall'autore:
fast-forward di integration, nessun push. Catture native del round 1, non
ripetute nel rework; XLSX verificato per firma ZIP e sidecar. CI remota,
Windows/WebView2 e `npm ci` con i pin esatti NOT_RUN, al checkpoint del
blocco P6. G-MIG-6 e G-REL aperti. Prossima tecnicamente disponibile
T-MIG-P6-09.

Chiusura T-MIG-P6-09, 27 novembre 2026: **DONE**, **84/128 (65,6%)**, 44
rimanenti. Autore Claude Code, commit 8784db0 su base 107b207. Verifica
numerica e golden report: 12 scenari golden LocalOnly e 3 Full SIOC
referential passano dal worker desktop di produzione a overview, paging,
filtri, dettaglio ed export, confrontati con gli oracoli committati (spool e
JSONL byte per byte). Scope deciso dall'autore: matrice LocalOnly più backend
Full; la UI Full resta T-MIG-P6-10. Difetto trovato e corretto: l'overview
elencava `by_code` nell'ordine dell'enum invece che in quello del summary
(PAGING.md). Review Codex round 1 APPROVED senza rilievi
(`lintra-review-handoffs/T-MIG-P6-09-CODEX-REVIEW.md`). Integrazione
autorizzata dall'autore: fast-forward di integration, nessun push. XLSX
verificato solo per firma ZIP e sidecar; catture native non ripetute. CI
remota, Windows/WebView2 e `npm ci` con i pin esatti NOT_RUN, una sola volta
dopo P6-10 per decisione dell'autore. G-MIG-6 e G-REL aperti. Prossima
tecnicamente disponibile T-MIG-P6-10.

Chiusura T-MIG-P6-10, 27 novembre 2026: **DONE**, **85/128 (66,4%)**, 43
rimanenti. Autore Claude Code, commit 3a99726 su base 436aeca. Il renderer
mostrava già i report Full dai DTO Rust; la task ne prova la parità:
contenuto XLSX dei 15 golden (byte = writer canonico, celle = golden e
summary, su richiesta dell'autore), dettaglio Full cross-trace contro spool e
schema catturato, test Node del Full e controllo che nessun sorgente React
contenga logica PASS2, catture native Full (griglia, contesto S/T, export
XLSX) con l'XLSX salvato uguale all'output di `lintra validate-flow`. Review
Codex round 1 APPROVED (`lintra-review-handoffs/T-MIG-P6-10-CODEX-REVIEW.md`);
spazio finale nel dossier rimosso in chiusura. Integrazione autorizzata
dall'autore: fast-forward di integration. Tutte le task MIG-P6 sono DONE;
G-MIG-6 e G-REL restano aperti fino al checkpoint del blocco P6 (CI remota e
Windows/WebView2 sullo stesso SHA). T-MIG-P7-01 richiede G-MIG-6 APPROVED.

Checkpoint G-MIG-6, 27 novembre 2026: **PASS** sul codice 3b21cce
(T-MIG-P6-01..P6-10 DONE). CI remota 45981634381 e Desktop adapter
45981639165 success su 3b21cce (push autorizzato dall'autore), compreso il
confronto byte del JSONL Linux/Windows. Windows 11 VM: fmt, test, Clippy e
build MSVC PASS sugli stessi sorgenti; 9 scene P6 su WebView2 più baseline
10/10; JSONL salvato da Windows uguale alla CLI byte per byte, XLSX uguale a
`validate-flow` cella per cella. Evidenze e strumenti di prova in 002cba6.
Review Codex round 1 APPROVED (`lintra-review-handoffs/G-MIG-6-CODEX-REVIEW.md`).
Conteggio task invariato (85/128). G-MIG-7/8/9 e G-REL aperti. Prossima
tecnicamente disponibile T-MIG-P7-01.

Chiusura T-MIG-P7-01, 27 novembre 2026: **DONE**, **86/128 (67,2%)**, 42
rimanenti. Autore Claude Code, commit 86e77bf e 6a614e5 su base b6aa4b8.
Test negativi e fuzz IPC sul dispatcher reale: payload delle 32 operazioni
con handle vivi di una sessione sintetica, envelope e byte; 11 604 chiamate
senza panic, risposte nel contratto esatto di IPC v1, mutazioni strutturali
rifiutate come errori di protocollo prima dello stato. Nessun difetto di
prodotto, nessun codice di produzione cambiato. Review Codex round 1
APPROVED con MINOR R1 (oracolo senza controllo di `error.schemaVersion` e
chiavi extra), corretto nel round 2 e APPROVED
(`lintra-review-handoffs/T-MIG-P7-01-CODEX-REVIEW.md`). Integrazione
autorizzata dall'autore: fast-forward di integration, nessun push. MSVC e CI
remota dei nuovi test al checkpoint del blocco P7; G-MIG-7 e G-REL aperti.
Prossime tecnicamente disponibili T-MIG-P7-02, T-MIG-P7-04, T-MIG-P7-05.

Chiusura T-MIG-P7-02, 27 novembre 2026: **DONE**, **87/128 (68,0%)**, 41
rimanenti. Autore Claude Code, commit b1360c9 e 3e6c3e3 su base f5472e2.
Prove contro XSS e iniezione di contenuti: payload ostili in nomi di
tracciato e campo, messaggi e value set resi come testo letterale nei test di
rendering e nelle catture native, nessuna connessione al collector loopback;
audit della policy di produzione (CSP senza origini remote, capability e ACL
generate, devtools e withGlobalTauri disattivati, bundle senza sink HTML).
Nessun codice di produzione cambiato. Review Codex round 1 APPROVED con
MINOR R1 documentale (zero connessioni misura il traffico, non l'esecuzione
dell'handler, perché il guard di navigazione ne rifiuterebbe la
destinazione), recepito nel dossier con 3e6c3e3
(`lintra-review-handoffs/T-MIG-P7-02.review-1.md`). Integrazione autorizzata
dall'autore: fast-forward di integration, nessun push. Windows/WebView2,
sonda di esecuzione diretta e CI remota al checkpoint del blocco P7; G-MIG-7
e G-REL aperti. Prossime tecnicamente disponibili T-MIG-P7-03, T-MIG-P7-04,
T-MIG-P7-05, T-MIG-P7-06.

Chiusura T-MIG-P7-03, 27 novembre 2026: **DONE**, **88/128 (68,8%)**, 40
rimanenti. Autore Claude Code, commit bbdd354, 3ed2a93 e 75f1d7f su base
56d93bb. La campagna con sentinella sintetica ha trovato lo spool della run
creato 0755 nel /tmp condiviso (tempfile 3.27 usa l'umask): ora è 0700 su
Unix, con un test che fallisce senza la correzione. La directory copre anche
lo scratch XLSX dell'export. Sentinella assente da log, profilo WebKit, cache
e configurazione; dopo SIGKILL lo spool resta privato e intatto (D05) e il
riavvio parte senza report; il core dump contiene i dati in memoria, limite
dichiarato. Audit privacy di sorgenti e bundle, inventario locale aggiornato.
Review Codex round 1 CHANGES (R1: cleanup del processo nel banco), round 2
APPROVED con R4 documentale recepito
(`lintra-review-handoffs/T-MIG-P7-03.review-{1,2}.md`). Integrazione
autorizzata dall'autore: fast-forward di integration, nessun push.
Windows/WebView2 e CI remota al checkpoint del blocco P7, due account al P8;
G-MIG-7 e G-REL aperti. Prossime tecnicamente disponibili T-MIG-P7-04,
T-MIG-P7-05, T-MIG-P7-06.

Chiusura T-MIG-P7-04, 30 novembre 2026: **DONE**, **89/128 (69,5%)**, 39
rimanenti. Autore Claude Code, commit 94d02f6, 4123d94 e 3d88894 su base
325d4d7. Solo strumenti di misura: banco attraverso il dispatcher reale, CLI
sugli stessi byte e binario di prodotto WebKitGTK, con input in sola lettura,
manifest verificato dopo ogni percorso e provenienza per scenario. Stress
300k/1M e forma CAD sintetica (non le regole CAD83). Rilievi per l'autore:
≈200 MiB di RSS del motore Full sulla forma CAD, da U-PERF-02/G-PERF; JSONL
della CLI non bufferizzato, 17–50 volte più lento del desktop, correzione fuori
scope MIG da decidere; query filtrate O(N) come RSK-MIG-01. Review Codex round
1 CHANGES (R1 cleanup del figlio CLI, R2 provenienza), round 2 CHANGES (R3
setup Windows del banco, R4 documentale), round 3 APPROVED
(`lintra-review-handoffs/T-MIG-P7-04.review-{1,2}.md`,
`T-MIG-P7-04-CODEX-REVIEW.md`). Integrazione autorizzata dall'autore:
fast-forward di integration, nessun push. Windows/WebView2, CI remota,
intervalli di frame e profiling per fase al checkpoint del blocco P7; G-MIG-7,
G-PERF e G-REL aperti. Prossime tecnicamente disponibili T-MIG-P7-05,
T-MIG-P7-06.

Chiusura T-MIG-P7-05, 30 novembre 2026: **DONE**, **90/128 (70,3%)**, 38
rimanenti. Autore Claude Code, commit 609ca9c e 790b6cc su base 53a1e65.
Race di LIFECYCLE.md provate con thread reali sul dispatcher: un solo start
accettato fra quelli concorrenti, richieste del run precedente sempre stale
e nessuna pagina del vecchio report servita dopo la pubblicazione del nuovo,
cancel senza esiti inventati, chiusura che rifiuta nuovo lavoro e rimuove
ogni spool. Su 60 cicli thread, descrittori e spool restano limitati e la RSS
stabile; la crescita vista all'inizio era il registro dei campioni della
misura. Shutdown misurato nel dispatcher e nel binario di prodotto, senza
soglie ratificate. Difetto corretto: mentre una run più recente è attiva,
annullata o fallita, Risultati ora dice che il report mostrato riguarda
un'analisi precedente. Review Codex round 1 APPROVED con R1 MINOR (test di
cancel), corretto prima dell'integrazione senza nuova review
(`lintra-review-handoffs/T-MIG-P7-05-CODEX-REVIEW.md`). Integrazione
autorizzata dall'autore: fast-forward di integration, nessun push.
Windows/WebView2 e CI remota al checkpoint del blocco P7; G-MIG-7 e G-REL
aperti. Prossime tecnicamente disponibili T-MIG-P7-06, T-MIG-P7-07.

Chiusura T-MIG-P7-06, 30 novembre 2026: **DONE**, **91/128 (71,1%)**, 37
rimanenti. Autore Claude Code, commit c031815 e bb407cd su base afddb06.
Ogni render dei test Node passa da un oracolo di accessibilità sul markup
statico; contrasti verificati su 26 coppie testo/sfondo e sul focus in 7
sfondi, nei due temi, con un guardiano che segnala colori e coppie dichiarate
insieme senza verifica (le coppie per sola eredità restano nella tabella
esplicita). Campagna nativa completa solo da tastiera, flussi di Risultati a
work area piena sui due monitor e a scala 2 su un output headless temporaneo.
Difetto corretto al round 2: lo span sr-only «(anteprima incompleta)» delle
celle della griglia, in posizione assoluta senza antenato posizionato,
allargava la pagina (misurato nel binario: 1349 px a 640); ora la cella lo
contiene. Review Codex round 1 CHANGES_REQUESTED (R1 MAJOR overflow, R2 e R3
MINOR), round 2 APPROVED
(`lintra-review-handoffs/T-MIG-P7-06-CODEX-REVIEW.md`). Integrazione
autorizzata dall'autore: fast-forward di integration, nessun push.
Windows/WebView2 al 200%, CI remota e lettori di schermo non eseguiti, al
checkpoint del blocco P7; G-MIG-7 e G-REL aperti. Prossime tecnicamente
disponibili T-MIG-P7-07, T-MIG-P7-09.

Chiusura T-MIG-P7-07, 30 novembre 2026: **DONE**, **92/128 (71,9%)**, 36
rimanenti. Autore Claude Code, commit 95a56ba e 35a0029 su base c223a98.
Regressione core/CLI/PERSIST contro la baseline qualificata della
migrazione cb70bee. Golden, fixture, schemi, bundle e lock sono invariati;
i passi Linux di ci.yml passano 21 su 21. Il nuovo
tests/cli_version_regression.py esegue la CLI di release della baseline e
quella corrente su 13 scenari sintetici (golden, Full 0/1/100% e stress
300k/1M dal corpus rigenerato di P7-04, storico su un archivio SQLite creato
dalla baseline): JSONL byte-identici, summary e XLSX uguali senza i campi
del run. La parte Windows dei golden si basa sulla CI45981634381 di G-MIG-6
su 3b21cce, i cui input core/test/build sono identici. Review Codex round 1
APPROVED con tre MINOR (percorso di output relativo, exit della suite,
frontiera CI citata), corretti in 35a0029 su richiesta dell'autore senza
rieseguire test (`lintra-review-handoffs/T-MIG-P7-07-CODEX-REVIEW.md`).
Integrazione autorizzata dall'autore: fast-forward di integration, nessun
push. Nessuna nuova CI su questo SHA; G-MIG-7 e G-REL aperti. Prossima
tecnicamente disponibile T-MIG-P7-09, poi T-MIG-P7-08.

Chiusura T-MIG-P7-09, 1 dicembre 2026: **DONE**, **93/128 (72,7%)**, 35
rimanenti. Autore Claude Code, commit dd74517…36d9ca4 su base e8b9943.
Qualifica Full end-to-end con fixture sintetiche: full_scorecard.py lega
ogni riga allo SHA sorgente 783473c (worktree pulito) ed è PASS su Linux e
Windows. Linux: 18 casi del contratto Full di G-MIG-2 per nome esatto, 13
test Full del bridge, 12 scenari nativi WebKitGTK e l'XLSX salvato
dall'app uguale alla CLI. Windows 11 (VM, MSVC, WebView2): 53 righe, fra
cui archivio uguale a git archive dello SHA in un root nuovo, gate MSVC di
desktop.yml e 18 casi con exit code 0, catture 14/14 nella sessione console
non elevata con lo stesso exe della build ed export uguale alla CLI. Il
caso native_path, Unix-only, ha ora una controparte cfg(windows). Nessun
file di prodotto cambiato. Review Codex: round 1 BLOCKED (Windows non
eseguito), round 2 CHANGES_REQUESTED (provenienza ed exit code del banco
Windows, ricevuta non versionata), round 3 APPROVED
(`lintra-review-handoffs/T-MIG-P7-09.review-3.md`). Integrazione autorizzata
dall'autore: fast-forward di integration, nessun push. CI remota non
eseguita; G-MIG-7 e G-REL aperti. Il conteggio delle rimanenti MIG nella
testata è corretto da 24 a 17: la tabella contava già 18 T-MIG non DONE
prima di questa chiusura. Prossima tecnicamente disponibile T-MIG-P7-08.

Chiusura T-MIG-P7-08, 1 dicembre 2026: **DONE**, **94/128 (73,4%)**, 34
rimanenti. Autore Claude Code, commit 6366512…8a9cbfc su base 51d56d9.
Checkpoint del blocco P7 (G-MIG-7) sul codice 51d56d9, pushato con
l'autorizzazione dell'autore: CI e Desktop adapter success (Linux e Windows
MSVC, confronto byte JSONL, pixel). Nella VM Windows 11, da root nuovo:
build MSVC e casi del contratto Full, catture WebView2 di iniezione (0
connessioni al collector), privacy (profilo EBWebView, configurazione, TEMP,
dump, WER, ACL dello spool), 200% ed export uguali alla CLI. Su Linux audit
della policy, iniezione e privacy. Prestazioni per fase e per OS: bridge con
i tempi di validazione locale, tra record e finalizzazione su Linux e MSVC;
binario WebKitGTK e WebView2 300k/1M con latenze e memoria per processo;
intervalli di frame Linux. Gli intervalli di frame su Windows non sono
misurabili nella VM (nessun driver GPU) e l'autore li ha esclusi
esplicitamente dal gate. Review Codex round 1 BLOCKED (misure incomplete,
due difetti del banco privacy, geometria del 200%): rework fatto, senza
secondo round per decisione dell'autore. Integrazione autorizzata
dall'autore: fast-forward di integration, nessun push. G-MIG-7 PASS; G-PERF
e G-REL aperti. Prossima tecnicamente disponibile T-MIG-P8-01.

Chiusura T-MIG-P8-01, 2 dicembre 2026: **DONE**, **95/128 (74,2%)**, 33
rimanenti. Autore Claude Code, commit 857b6f9…950e05f su base 78a37eb. La CI
desktop (TypeScript e adapter Tauri) parte ora sugli stessi eventi della CI
core, senza filtro di percorso; la CI core copre anche il push del branch di
default, con job e passi invariati (CI CLI/core invariata per G-MIG-8). Un
test degli script impedisce di togliere eventi o gate. CI e Desktop adapter
success su 36514d9 (stesso codice di 950e05f), Linux e Windows MSVC, con
avvio manuale: lo scatto automatico su push e pull request sarà osservato al
primo push del branch di default o alla prima pull request. Il branch di
default resta non protetto. Review Codex round 1 APPROVED senza rilievi
(`lintra-review-handoffs/T-MIG-P8-01-CODEX-REVIEW.md`). Integrazione
autorizzata dall'autore: fast-forward di integration, nessun push. G-MIG-8 e
G-REL aperti. Prossima tecnicamente disponibile T-MIG-P8-02.

Chiusura T-MIG-P8-02, 2 dicembre 2026: **DONE**, **96/128 (75,0%)**, 32
rimanenti. Autore Claude Code, commit 42bd0e9…ccfeded su base 0e877ce. Lo
script scripts/supply_chain.py versiona lo SBOM CycloneDX dell'eseguibile
desktop e fa fallire la CI desktop Linux su SBOM non aggiornato, licenze fuori
policy (permissive, MPL-2.0 solo da registry con notice) o advisory osv.dev
senza eccezione motivata e non scaduta. calamine aggiornato a 0.38.0 nel core
per decisione dell'autore, eccezione autorizzata a «CI CLI/core invariata»
(G-MIG-8): import del workbook reale identico. La CI Windows lavora su una
copia del checkout in un disco virtuale NTFS, perché dal 30 novembre 2026 i
runner hanno D: in ReFS; il requisito NTFS del prodotto non cambia. CI e
Desktop adapter success su 7daa619 (stesso codice di ccfeded), Linux e Windows
MSVC. Review Codex round 1 BLOCKED (CI remota assente), round 2 APPROVED senza
rilievi (`lintra-review-handoffs/T-MIG-P8-02-CODEX-REVIEW.md`). Rischi residui:
advisory solo sulle versioni dello SBOM, notice permissive e confezionamento a
P8-04/P9-03, eccezioni in scadenza il 2/3/2027. Integrazione autorizzata
dall'autore: fast-forward di integration, nessun push. G-MIG-8 e G-REL aperti.
Prossime tecnicamente disponibili T-MIG-P8-03 e T-MIG-P8-04.

Chiusura T-MIG-P8-03, 2 dicembre 2026: **DONE**, **97/128 (75,8%)**, 31
rimanenti. Autore Claude Code, commit 0f3e734…1dd5bbc su base 6921e64. Il
verifier di xtask ha una policy desktop separata da CLI e Slint per
l'eseguibile Tauri Linux: librerie dirette esatte (le 4 della CLI più 11
WebKitGTK/GTK), nessun path della macchina di build, niente openssl-sys. La CI
desktop Linux compila con i path rimappati e verifica l'eseguibile prima dello
smoke; la policy e la ricetta della CLI restano invariate e verdi. Corretta
anche, con l'autorizzazione dell'autore, la race della barriera in un test di
durabilità del core emersa su Windows. CI e Desktop adapter success su d47a74a
(stesso codice di 1dd5bbc), Linux e Windows MSVC. Review Codex round 1
APPROVED senza rilievi (`lintra-review-handoffs/T-MIG-P8-03-CODEX-REVIEW.md`).
Rischi residui: librerie caricate a runtime da WebKitGTK a P8-05, verifier
Windows desktop e riproducibilità a P8-04/P8-06/P8-08. Integrazione
autorizzata dall'autore: fast-forward di integration, nessun push. G-MIG-8 e
G-REL aperti. Prossime tecnicamente disponibili T-MIG-P8-04 e T-MIG-P8-05.

Chiusura T-MIG-P8-04, 3 dicembre 2026: **DONE**, **98/128 (76,6%)**, 30
rimanenti. Autore Claude Code, commit 518aaad…e0e9394 su base df794a4.
Installer NSIS per macchina con WebView2 offline verificato a ogni build
(versione, SHA-256, firma Microsoft) e dati per account in LocalAppData.
Qualificato su Windows 11 senza runtime e senza rete con due account standard:
esecuzione non elevata, isolamento dei dati, conservazione attraverso update,
uninstall e reinstall. CI e Desktop success su d48ba41, Linux e Windows MSVC.
Review Codex round 1 APPROVED con un MINOR non bloccante
(`lintra-review-handoffs/T-MIG-P8-04-CODEX-REVIEW.md`): il budget sintetico
del probe ha il BOM e non è valido, per cui la prova riguarda la conservazione
e non il caricamento; dossier rettificato, risultati storici invariati. Rischi
residui: runtime rimosso e non OS nuovo, negativi della ricevuta e uninstall
interattivo NOT_RUN, installer non firmato. Integrazione autorizzata
dall'autore: fast-forward di integration, nessun push. G-MIG-8 e G-REL aperti.
Prossima tecnicamente disponibile T-MIG-P8-05.

Chiusura T-MIG-P8-05, 3 dicembre 2026: **DONE**, **99/128 (77,3%)**, 29
rimanenti. Autore Claude Code, commit 512a702…7baf863 su base 9afbb6f.
L'eseguibile di prodotto è costruito sul PC CachyOS/Hyprland/Wayland con la
ricetta Linux di desktop.yml e qualificato con gli strumenti di P1-03:
smoke su Wayland, copia relocated, negativa senza WebKit, inventario runtime
e un'analisi reale dalla GUI su 250M record sintetici. Nessun file di
prodotto cambiato. Review Codex round 1 CHANGES_REQUESTED (quattro log
esclusi da .gitignore), round 2 APPROVED
(`lintra-review-handoffs/T-MIG-P8-05-CODEX-REVIEW.md`). CI remota e advisories
NOT_RUN. Rischi residui: qualifica valida solo per questo host e versioni,
riproducibilità a P8-06. Integrazione autorizzata dall'autore: fast-forward
di integration, nessun push. G-MIG-8 e G-REL aperti. Prossima tecnicamente
disponibile T-MIG-P8-06.

Chiusura T-MIG-P8-06, 3 dicembre 2026: **DONE**, **100/128 (78,1%)**, 28
rimanenti. Autore Claude Code, commit 791f6d6…17c86e2 su base cc2d837.
desktop.yml verifica a ogni run, su Linux e Windows, che una build pulita
dell'eseguibile desktop sia identica byte per byte a quella del job e carica
solo quell'eseguibile con BUILD.json e SHA256SUMS; su Windows remap dei path,
+crt-static e /Brepro. Policy in RUNBOOK_RELEASE.md: installer NSIS e WebView2
esclusi, nessuna riproducibilità fra host. Desktop e CI success su 5021446.
Review Codex round 1 CHANGES_REQUESTED (+crt-static perso), round 2 APPROVED
(`lintra-review-handoffs/T-MIG-P8-06-CODEX-REVIEW.md`). Rischi residui:
riproducibilità limitata al runner, artefatti Actions a 7 giorni, negativa
solo Linux. Push del solo branch e dispatch CI autorizzati dall'autore;
integrazione autorizzata: fast-forward di integration, nessun push. G-MIG-8 e
G-REL aperti. Prossima tecnicamente disponibile T-MIG-P8-07.

Chiusura T-MIG-P8-07, 3 dicembre 2026: **DONE**, **101/128 (78,9%)**, 27
rimanenti. Autore Claude Code, commit 5592d3e…a0b0232 su base 735ddb3.
Gli zip dell'artefatto desktop CI sono stati estratti e provati su CachyOS
(WebKitGTK 2.54.3-1) e su Windows 11 (WebView2 158.0.4370.45, account
standard, sessione console): smoke PASS, byte alterato e digest sbagliato
rifiutati, runtime WebView mancante senza avvio. Limite registrato: senza
WebView2 il prodotto mostra il dialogo e poi va in panic Tauri (exit 101).
Review Codex round 1 CHANGES_REQUESTED (R1, R2), round 2 APPROVED
(`lintra-review-handoffs/T-MIG-P8-07-CODEX-REVIEW.md`). VM con login
dell'autore, nessun admin né snapshot. Integrazione autorizzata: fast-forward
di integration, nessun push. G-MIG-8 e G-REL aperti. Prossima tecnicamente
disponibile T-MIG-P8-08.

Chiusura T-MIG-P8-08 e gate G-MIG-8, 3 dicembre 2026: **DONE**, **102/128
(79,7%)**, 26 rimanenti. Autore Claude Code, commit 2edfe80…1d4ad8a su base
c2e52ef. G-MIG-8 PASS con limiti su 2edfe80 (CI47133309429, Desktop47133317441
con installer): la Desktop su c2e52ef era rossa solo per RUSTSEC-2026-0628,
risolto aggiornando calamine a 0.39.0 e zip a 9.1.3 per decisione
dell'autore. Limiti: prove Windows 11 sull'eseguibile precedente, backup
pre-upgrade non applicabile (alla prima distribuzione non ci sarà backup,
decisione dell'autore), calamine nuovo provato sul solo workbook normativo.
Review Codex round 1 APPROVED (`lintra-review-handoffs/T-MIG-P8-08-CODEX-REVIEW.md`).
Push di integration a c2e52ef e del solo work/T-MIG-P8-08 autorizzati;
integrazione autorizzata: fast-forward di integration, nessun push. G-REL
aperto. Prossima tecnicamente disponibile T-MIG-P9-01.

Chiusura T-MIG-P9-01, 4 dicembre 2026: **DONE**, **103/128 (80,5%)**, 25
rimanenti. Autore Claude Code, commit 4c454a2…2115027 su base 24bda7f, solo
documentazione. Scorecard di parità LocalOnly firmata sul codice 2edfe80
(CI47133309429, Desktop47133317441, campagna nativa Linux 80/80 scenari
sull'eseguibile e280c8a2). Full resta alla firma umana di T-MIG-P9-08. Limiti:
Windows 11 non provato su 2edfe80, export desktop su share reale non provato,
le 68 catture del run fallito senza ricevuta propria; righe SIOC cross-run,
CAD/storico e backup fuori dalla firma. Review Codex round 1 CHANGES_REQUESTED
(R1, evidenze ignorate), round 2 APPROVED
(`lintra-review-handoffs/T-MIG-P9-01-CODEX-REVIEW.md`). Integrazione
autorizzata: fast-forward di integration, nessun push. G-MIG-9 e G-REL aperti.
Prossime tecnicamente disponibili T-MIG-P9-02 e T-MIG-P9-08.

Chiusura T-MIG-P9-02, 4 dicembre 2026: **DONE**, **104/128 (81,3%)**, 24
rimanenti. Autore Claude Code, commit bbdfc8b su base 198b082. Piano di
rollback e coesistenza nel runbook di release; prove native CachyOS e Windows
11 VM del ritorno alla release Slint qualificata 0.1.1-rc.1 accanto all'app
Tauri e del rollback Tauri rc.4→rc.3 (downgrade diretto rifiutato,
disinstallazione conservativa, reinstallazione con dati invariati). Slint non
rimosso. Limiti: installer dello stesso sorgente, Full solo da CLI sul legacy,
nessuna compatibilità di storage provata. Review Codex round 1 APPROVED
(`lintra-review-handoffs/T-MIG-P9-02-CODEX-REVIEW.md`). Integrazione
autorizzata: fast-forward di integration, nessun push. G-MIG-9 e G-REL aperti.
Prossima tecnicamente disponibile T-MIG-P9-08 (signoff Full, firma umana).

Chiusura T-MIG-P9-08, 4 dicembre 2026: **DONE**, **105/128 (82,0%)**, 23
rimanenti. Autore Claude Code, commit 89ee0d0 e a80e80c su base 2baa48d. Full
accettato esplicitamente dall'autore su 2baa48d (prodotto = 2edfe80): scorecard
Linux PASS 44/44, Windows PENDING per decisione dell'autore con i test Full MSVC
della CI; capability non qualificate non esposte. La firma vale per il cutover
solo se `git diff --name-only 2baa48d <SHA> -- . ':(exclude)docs'
':(exclude,glob)*.md' ':(exclude)apps/lintra-desktop/tests'` è vuoto. Review
Codex round 1 CHANGES_REQUESTED (regola di cutover troppo ampia, monitor),
round 2 APPROVED (`lintra-review-handoffs/T-MIG-P9-08-CODEX-REVIEW.md`).
Integrazione autorizzata: fast-forward di integration, nessun push. G-MIG-9 e
G-REL aperti. Prossima tecnicamente disponibile T-MIG-P9-03 (cutover).

Chiusura T-MIG-P9-03, 4 dicembre 2026: **DONE**, **106/128 (82,8%)**, 22
rimanenti. Autore Claude Code, commit 1336086 su base 0bf6a40. Cutover
controllato approvato dall'autore: l'app desktop React/Tauri 0.1.1-rc.3
(source 2edfe80, tag desktop-v0.1.1-rc.3 su origin) è la GUI di riferimento;
Slint 0.1.1-rc.1 resta per il rollback fino a P9-04. Artefatti CI con digest
e manifest, conservati in lintra-releases/ fuori dal repository. Non è una
distribuzione: G-REL aperto. Review Codex round 1 APPROVED
(`lintra-review-handoffs/T-MIG-P9-03-CODEX-REVIEW.md`). Integrazione
autorizzata: fast-forward di integration, nessun push di branch. Prossima
tecnicamente disponibile T-MIG-P9-04 (rimozione di Slint in fase separata).

Chiusura T-MIG-P9-04, 4 dicembre 2026: **DONE**, **107/128 (83,6%)**, 21
rimanenti. Autore Claude Code, commit 9a95fdd e 0f7eb5f su base 1ae43d6.
Slint non è più nel grafo dei prodotti né nel repository; il sorgente resta
nei tag annotati ui-v0.1.1-rc.1 e slint-legacy-final su origin, il rollback
negli archivi qualificati rc.1 fuori dal repository. Branch del task pushato e
CI/Desktop eseguite su autorizzazione: success su Linux e Windows MSVC. La
regola della firma Full di P9-08 non è vuota su questo cleanup (nessun
sorgente di prodotto cambia): il riuso della firma sullo SHA finale va deciso
in P9-06/P9-07. Review Codex round 1 APPROVED
(`lintra-review-handoffs/T-MIG-P9-04-CODEX-REVIEW.md`), R1 MINOR chiuso nella
chiusura. Integrazione autorizzata: fast-forward di integration, nessun push
di integration. Prossima tecnicamente disponibile T-MIG-P9-05 (aggiornamento
ARCH/DET/PLAN/ADR e status).

Chiusura T-MIG-P9-05, 4 dicembre 2026: **DONE**, **108/128 (84,4%)**, 20
rimanenti. Autore Claude Code, commit 1a0a5f2 e b324025 su base 73905f9.
Documenti di architettura, ADR, registri e guide operative descrivono l'app
Tauri come GUI corrente e Slint come prodotto legacy nei tag di archivio; le
descrizioni correnti rinviano ai gate G-MIG-2..8 senza convertire in PASS i
limiti dichiarati (export su share reale, U-OPS-03, frame Windows
NOT_MEASURED, eccezioni supply chain al 2/3/2027). Solo documentazione: suite
e CI non eseguite. Review Codex round 1 CHANGES_REQUESTED, round 2 APPROVED
(`lintra-review-handoffs/T-MIG-P9-05-CODEX-REVIEW.md`). Integrazione
autorizzata: fast-forward di integration, nessun push. Prossima tecnicamente
disponibile T-MIG-P9-06 (release finale e prove cross-OS post cleanup).

Chiusura T-MIG-P9-06, 4 dicembre 2026: **DONE**, **109/128 (85,2%)**, 19
rimanenti. Autore Claude Code, commit c1efb12, 39c1ffa e 2de1823 su base
12ec76f. Candidato finale dell'app desktop 0.1.1-rc.5 (source 39c1ffa,
successivo alla rimozione di Slint), senza tag: CI e Desktop con installer
success su quello SHA, suite Linux locali e native, Full Linux nella scorecard
e Full Windows nei test MSVC, aggiornamento rc.3→rc.5 su Windows 11. La regola
della firma Full non è vuota (94 percorsi, nessun sorgente di prodotto): firma
riusata su decisione dell'autore del 4/12 con la nuova esecuzione Full. Branch
del task pushato su autorizzazione, nessun push di integration. Review Codex
round 1 APPROVED (`lintra-review-handoffs/T-MIG-P9-06-CODEX-REVIEW.md`).
Prossima tecnicamente disponibile T-MIG-P9-07 (gate finale e handoff
maintenance).

Chiusura T-MIG-P9-07, 4 dicembre 2026: **DONE**, **110/128 (85,9%)**, 18
rimanenti, tutte U-*: le 89 task T-MIG sono DONE. Autore Claude Code, commit
92c2d7e su base 7e06a67, solo documentazione. **G-MIG-9 PASS** sul codice
39c1ffa (app 0.1.1-rc.5) con i limiti del gate: la migrazione tecnica
Slint → React/TypeScript/Tauri 2 è conclusa. Non è una distribuzione: G-REL
richiede ancora G-CADUI3, G-SIOC1, G-OPS2 e G-DUR (scoreboard nel gate).
Review Codex round 1 APPROVED (`lintra-review-handoffs/T-MIG-P9-07-CODEX-REVIEW.md`),
R1 MINOR (mappa dei gate dello scoreboard) corretto nella chiusura.
Integrazione autorizzata: fast-forward di integration, nessun push. Prossima
tecnicamente disponibile U-UI-02 (scorecard LocalOnly/Full e handoff a CAD);
già disponibili U-OPS-03, U-NORM-04 e U-PERF-02.

Chiusura U-UI-02, 4 dicembre 2026: **DONE**, **111/128 (86,7%)**, 17
rimanenti, tutte U-*. Autore Claude Code, commit 63de35a e f08323b su base
f8a29eb, solo documentazione. Scorecard LocalOnly/Full e installer sul codice
finale 39c1ffa; handoff a CAD con la mappa delle API storiche del core
(producer snapshot `validate_snapshot`, CLI audit-only); l'app non è
dichiarata pronta per i colleghi. Review Codex round 1 R1 MAJOR (producer
CAD) corretto, round 2 APPROVED (`lintra-review-handoffs/U-UI-02-CODEX-REVIEW.md`).
Integrazione autorizzata: fast-forward di integration, nessun push. Prossima
tecnicamente disponibile U-CAD-01 (scope storico Tauri, G-CADUI0; dipendenze
U-UI-02 e U-OPS-02 DONE); già disponibili U-OPS-03, U-NORM-04 e U-PERF-02.

Chiusura U-CAD-01, 7 dicembre 2026: **DONE**, **112/128 (87,5%)**, 16
rimanenti, tutte U-*. Autore Claude Code, commit 84bd4d7 e b02ea6c su base
3113962, solo documentazione ed evidenze. Scope storico Tauri: producer
`validate_snapshot`, funzioni library esatte con stato, replay ed esito
incerto, nessun permesso Tauri nuovo, nessuna norma fuori dal core.
**G-CADUI0 PASS** documentale di scope. Review Codex round 1 R1 MAJOR (API di
replay e commit incerto) e R2 MINOR (stato) corretti, round 2 APPROVED
(`lintra-review-handoffs/U-CAD-01-CODEX-REVIEW.md`). Integrazione autorizzata:
fast-forward di integration, nessun push. Prossima tecnicamente disponibile
U-CAD-02 (DTO storici e preview non forgiabile, G-CADUI1); già disponibili
U-OPS-03, U-NORM-04 e U-PERF-02.

Chiusura U-CAD-02, 7 dicembre 2026: **DONE**, **113/128 (88,3%)**, 15
rimanenti, tutte U-*. Autore Claude Code, commit dc0ca2a e a1965cc su base
6608c5c. Handle opaco del candidato storico nel backend, decisione monouso
verso il worker senza review dal renderer, ritiro del candidato quando il
worker termina; estensione additiva IPC v1 `history_candidate_state` e
`history_candidate_decide` ([HISTORY.md](docs/migration/ipc-v1/HISTORY.md)).
Producer della preview in U-CAD-05, esiti dell'approvazione in U-CAD-06: in
produzione lo slot resta vuoto. G-CADUI1 NOT_VERIFIED. Review Codex round 1
R1 MAJOR (slot bloccato dopo la scomparsa del worker) e R2 MINOR (gating
documentato) corretti, round 2 APPROVED
(`lintra-review-handoffs/U-CAD-02-CODEX-REVIEW.md`). `verify_full_contract.py`
resta FAIL preesistente (baseline `3aa0d14` di `tests/cli_full.rs`, cambiato
in 1b00499), fuori dalla CI e dallo scope. Integrazione autorizzata:
fast-forward di integration, nessun push. Prossima tecnicamente disponibile
U-CAD-03 (preflight archivio, chiave e namespace, G-CADUI1; dipendenze U-CAD-02
e U-OPS-05 DONE); già disponibili U-OPS-03, U-NORM-04 e U-PERF-02.

Chiusura U-CAD-03, 7 dicembre 2026: **DONE**, **114/128 (89,1%)**, 14
rimanenti, tutte U-*. Autore Claude Code, commit 9bc207c, e78dd62, eec6c88,
fd032c4, 26ce13e ed ee68313 su base 792ceee. Decisione dell'autore: API del
core in sola lettura `HistoricalValidationService::preflight_snapshot`.
Preflight di archivio, chiave e namespace con dialoghi nativi Rust e cinque
operazioni additive IPC v1 ([HISTORY.md](docs/migration/ipc-v1/HISTORY.md)).
Il file della chiave non diventa mai un input ordinario o una destinazione
dell'export: protezione per tutta l'istanza, alias riconosciuti anche su
Windows (volume e indice del file in `ProtectedInput`, che rafforza anche
l'export) e nessuna scelta di chiave mentre un export scrive. Review Codex in
cinque round: R1-01/02, R2-01/02, R3-01/02 e R4-01 corretti, round 5
APPROVED (`lintra-review-handoffs/U-CAD-03-CODEX-REVIEW.md`). Prova mirata in
Windows 11 su fd032c4 PASS; CI remota, suite Windows completa e
riproducibilità NOT_RUN. Rischio NOT_VERIFIED: sostituzione esterna di un
input fra `validation_start` e l'apertura nel worker (qualificata nel
dossier, nessuna eccezione approvata). `verify_full_contract.py` resta FAIL
preesistente. G-CADUI1 NOT_VERIFIED. Integrazione autorizzata: fast-forward
di integration, nessun push. Prossima tecnicamente disponibile U-CAD-04
(dipendenza U-CAD-03 DONE, G-CADUI1); già disponibili U-OPS-03, U-NORM-04 e
U-PERF-02.

Chiusura U-CAD-04, 9 dicembre 2026: **DONE**, **115/128 (89,8%)**, 13
rimanenti, tutte U-*. Autore Claude Code, commit 557ed5c e 9762137 su base
42c000d. Decisioni dell'autore del 7 dicembre: eventi Unknown scelti nella GUI
dall'elenco prodotto dalla stessa run, identificativi e attestazioni in Rust,
handle opachi in React, riconoscimento dell'evento in una conferma nativa
Rust. API additive del core (`validate_snapshot_with_missing_origins`,
`MissingHistoricalOrigin`) e cinque operazioni additive IPC v1
([HISTORY.md](docs/migration/ipc-v1/HISTORY.md)); consenso PROCEED sulle
tracce assenti esatte, la run resta Partial. Review Codex in due round: R1-01
(NUL nella conferma nativa), R1-02 (FIFO che blocca il thread IPC) e R1-03
(riferimenti di una pubblicazione precedente) corretti, round 2 APPROVED
(`lintra-review-handoffs/U-CAD-04-CODEX-REVIEW.md`). CI remota, Windows e
riproducibilità NOT_RUN. Rischio NOT_VERIFIED: sostituzione ostile del
documento fra controllo del tipo e apertura (qualificata nel dossier, nessuna
eccezione approvata). `verify_full_contract.py` resta FAIL preesistente.
G-CADUI1 NOT_VERIFIED: producer, run e pannello arrivano con U-CAD-05.
Integrazione autorizzata: fast-forward di integration, nessun push. Prossima
tecnicamente disponibile U-CAD-05 (dipendenza U-CAD-04 DONE, G-CADUI2); già
disponibili U-OPS-03, U-NORM-04 e U-PERF-02.

Chiusura U-CAD-05, 9 dicembre 2026: **DONE**, **116/128 (90,6%)**, 12
rimanenti, tutte U-*. Autore Claude Code, commit 9e75167 e c1fafd2 su base
6694893. Decisioni dell'autore del 9 dicembre: nessuna approvazione prima di
U-CAD-06 (la GUI offre solo l'abbandono, il worker non scrive), input
storici separati dal piano, politica dei dati di riferimento scelta a ogni
run senza default, sezione «Storico» completa. Run storica nello slot di
validazione unico con gating del core (solo una `Preview` è un candidato);
quattro operazioni additive IPC v1
([HISTORY.md](docs/migration/ipc-v1/HISTORY.md)); API additive del core
(`ResolvedHistoricalSchema::schema`, `historical_resource_preflight`). Review
Codex in due round: R1-01 (run attiva dopo un annullamento prima del corpo
storico), R1-02 (D09 non applicato alla run storica) e R1-03 (fine tecnica
con pannello vuoto) corretti, round 2 APPROVED
(`lintra-review-handoffs/U-CAD-05-CODEX-REVIEW.md`). CI remota, Windows,
riproducibilità e processo Tauri interattivo NOT_RUN.
`verify_full_contract.py` resta FAIL preesistente. G-CADUI2 NOT_VERIFIED:
approvazione e CAS arrivano con U-CAD-06. Integrazione autorizzata:
fast-forward di integration, nessun push. Prossima tecnicamente disponibile
U-CAD-06 (dipendenze U-CAD-05 e U-OPS-04 DONE, G-CADUI2); già disponibili
U-OPS-03, U-NORM-04 e U-PERF-02.

Chiusura U-CAD-06, 9 dicembre 2026: **DONE**, **117/128 (91,4%)**, 11
rimanenti, tutte U-*. Autore Claude Code, commit b734e46, 52891ef e efa5ada
su base 6b1ad2b. Decisioni dell'autore del 9 dicembre: export nativo dei
quattro file (report, riepilogo, diff e riepilogo di audit) nel callback di
`approve_reviewed` prima del commit, con le regole U-OPS-04; dopo un commit
incerto riconciliato `NotPublished`, nuova decisione esplicita con nuova
conferma e destinazione, senza tentativi automatici. Nuova operazione IPC v1
`history_candidate_approve` e campo `approval` in `history_run_state`
([HISTORY.md](docs/migration/ipc-v1/HISTORY.md)); `history_candidate_decide`
accetta solo l'abbandono. Nessuna modifica al core. Review Codex in tre
round: R1-01 (documento di attestazione sovrascrivibile), R1-02 (candidato
obsoleto dopo una risposta persa), R1-03 (commit incerto chiuso come
validazione) e il residuo R2-01 (identità del documento catturata dopo la
conferma) corretti, round 3 APPROVED
(`lintra-review-handoffs/U-CAD-06-CODEX-REVIEW.md`). CI remota, Windows,
riproducibilità e processo Tauri interattivo NOT_RUN.
`verify_full_contract.py` resta FAIL preesistente. G-CADUI2 NOT_VERIFIED:
history read/diff e isolamento account arrivano con U-CAD-07. Integrazione
autorizzata: fast-forward di integration, nessun push. Prossima tecnicamente
disponibile U-CAD-07 (dipendenza U-CAD-06 DONE, G-CADUI2); già disponibili
U-OPS-03, U-NORM-04 e U-PERF-02.

Chiusura U-CAD-07, 9 dicembre 2026: **DONE**, **118/128 (92,2%)**, 10
rimanenti, tutte U-*. Autore Claude Code, commit 2c59990 e 10dce03 su base
a00d736. Decisioni dell'autore del 9 dicembre: diff di una revisione
approvata con un'API core additiva (audit sullo storico precedente), al
renderer solo conteggi e righe con export nativo; provenienza per revisione
e ricerca di un record con la chiave scritta in un dialogo nativo Rust;
letture solo sull'archivio verificato e sul namespace esatto, radice per
account a U-OPS-03; dialogo Win32 verificato solo per tipi. Sei operazioni
IPC v1 `history_read_*` e flag `namespace` nei parametri
([HISTORY.md](docs/migration/ipc-v1/HISTORY.md)); nel core solo aggiunte,
compresa la query di porta `lookup_identity_occurrence_before`. Review Codex
in due round: R1-01 (export su un input rinominato), R1-02 (diff di un altro
namespace ancora mostrato) e R1-03 (pagina oltre la generazione) corretti,
round 2 APPROVED (`lintra-review-handoffs/U-CAD-07-CODEX-REVIEW.md`). CI
remota, Windows, riproducibilità e processo Tauri interattivo NOT_RUN.
`verify_full_contract.py` resta FAIL preesistente. G-CADUI2 NOT_VERIFIED:
U-CAD-05, 06 e 07 sono DONE, la qualifica del gate resta all'autore.
Integrazione autorizzata: fast-forward di integration, nessun push. Prossima
tecnicamente disponibile U-CAD-08 (dipendenza U-CAD-07 DONE, G-CADUI3); già
disponibili U-OPS-03, U-NORM-04 e U-PERF-02.

Chiusura U-CAD-08, 11 dicembre 2026: **DONE**, **119/128 (93,0%)**, 9
rimanenti, tutte U-*. Autore Claude Code, commit 7f29812, c69fefd, 4184d15 e
00aad6a su base fadfc0a. Scenario CAD83 T1/T2/T3 su ULSS 501 e 502 attraverso
`AppState::handle` con dialoghi nativi scriptati (C1, L1, report, errori,
riavvio, replay), trascrizione di 156 frame ripetuta dal client della GUI, e
lo stesso percorso guidato dall'app React vera in Chromium/Edge. Il test ha
trovato e corretto due difetti di prodotto: lo stato vuoto di
`history_run_state` senza `approval` e il polling di `useHistory` che
lasciava la run «in corso»; nessuna modifica al core fuori dai test. Per
decisione dell'autore del 10 dicembre le prove Windows vengono dalla VM
Windows 11 MSVC, senza push. Review Codex in tre round: R1-01 (prove
Windows), R2-01 (percorso GUI) e R2-02 (percorsi Windows serializzati)
corretti, round 3 APPROVED (`lintra-review-handoffs/U-CAD-08-CODEX-REVIEW.md`).
CI remota, processo Tauri interattivo con webview e dialoghi reali, smoke
Windows e riproducibilità NOT_RUN. `verify_full_contract.py` resta FAIL
preesistente. G-CADUI3 NOT_VERIFIED, si chiude con U-CAD-09. Integrazione
autorizzata: fast-forward di integration, nessun push. Prossima tecnicamente
disponibile U-CAD-09 (dipendenza U-CAD-08 DONE, G-CADUI3); già disponibili
U-OPS-03, U-NORM-04 e U-PERF-02.

Chiusura U-CAD-09, 11 dicembre 2026: **DONE**, **120/128 (93,8%)**, 8
rimanenti, tutte U-*. Autore Claude Code, commit cbe461e, 8fe9933, 1817f8b e
d86d86f su base 2f1132e. Disclosure delle funzioni storiche nell'app (testo
fisso in `disclosure.rs`, campo additivo `capabilities` di `app_info`,
sezione «Funzioni e limiti» in Informazioni; SIOC fra invii diversi non
disponibile, nessuna certificazione), readiness per funzione e qualifica di
G-CADUI1..3 in [G-CADUI3.md](docs/verification/unified-post-m9/G-CADUI3.md).
`serde_json` 1.0.157 per RUSTSEC-2026-0649/0650/0659; bundle del test CAD83 in
una cartella privata, rifiutato dal core con SharedMutation sul runner
Windows. Per decisione dell'autore push del solo branch: CI48775290187 e
desktop48775295451 (installer) success su 1817f8b; Windows 11 dalla VM di
U-CAD-08. Review Codex round 1 APPROVED; R1-01 (lo smoke non prova la
concorrenza del trasporto Tauri) recepito nel limite 5 del gate.
`verify_full_contract.py` resta FAIL preesistente. **G-CADUI1..3 PASS con
limiti**; G-REL resta NOT_VERIFIED. Integrazione autorizzata: fast-forward di
integration, nessun push di integration. Prossima scelta dall'autore U-OPS-03
(WAITING_INTEGRATION); disponibili anche U-NORM-04 e U-PERF-02; U-REL-01
bloccata da U-NORM-04 e U-OPS-08.

Chiusura U-OPS-03, 11 dicembre 2026: **DONE**, **121/128 (94,5%)**, 7
rimanenti, tutte U-*. Autore Claude Code, commit f0944f7, fcd08b4, 58e2a00,
b24a90f e 3af91a4 su base 85ad440. Radice per account `Lintra` con `spool` e
`archives` privati (API core additive `PrivateDirectory::provision` e
`verify_container`), spool di run, anteprime e diff fuori dalla temp di
sistema, creazione di archivi solo nella cartella dell'account,
`app_info.account_data` e avviso. Per decisione dell'autore push del solo
branch: CI48815502611 e desktop48815508721 (installer) success su b24a90f;
VM Windows 11 con due account sull'eseguibile di f0944f7. Review Codex round 1
CHANGES (R1-01 contenitore Windows non verificato, R1-02 avviso troppo ampio),
round 2 APPROVED. `verify_full_contract.py` resta FAIL preesistente.
**G-OPS1 PASS con limiti**; G-OPS0, G-OPS2 e G-REL restano NOT_VERIFIED.
Integrazione autorizzata: fast-forward di integration, nessun push di
integration. Prossima U-OPS-06 (BACKUP-B, G-OPS2; dipendenze DONE); disponibili
anche U-PERF-02 e U-NORM-04; U-REL-01 bloccata da U-NORM-04 e U-OPS-08.

Chiusura U-OPS-06 (11 dicembre 2026): BACKUP-B manuale, consistente e
verificato. Il core copia l'archivio con `VACUUM INTO` in una cartella nuova
prenotata in modo atomico (mai dentro l'archivio), la riapre con la chiave e
ne confronta il contenuto; senza una prova `VerifiedBackup` del contenuto
attuale l'upgrade irreversibile 1→2 si ferma senza scrivere. L'app ha
`Lintra/backups` e «Crea un backup» nella card «Chiave e archivio».
CI48848932032 e desktop48848937871 success su 52901b9. Review Codex round 1
CHANGES (R1-01 pulizia concorrente, R1-02 destinazione interna), round 2
APPROVED; R2-01 MINOR (cartella vuota dopo un errore della prenotazione)
rinviato a U-OPS-08 per decisione dell'autore. `verify_full_contract.py`
resta FAIL preesistente. G-OPS2 resta NOT_VERIFIED fino a U-OPS-08.
Integrazione autorizzata: fast-forward di integration, nessun push di
integration. Prossima U-OPS-08 (restore isolato, dipendenza DONE); disponibili
anche U-PERF-02 e U-NORM-04; U-REL-01 bloccata da U-NORM-04 e U-OPS-08.

Chiusura U-OPS-08 (12 dicembre 2026): restore isolato dall'app. Il core apre il
backup in sola lettura con la chiave (un journal attivo lo fa rifiutare senza
toccarlo), lo copia con BACKUP-B in una cartella nuova di `Lintra/archives` e
ne verifica tutta la storia: namespace, revisioni consecutive, sorgenti
firmate, record, manifest, fatti, colonna delle identità e indice `latest`. Una
copia che non si verifica viene rimossa; nessun archivio esistente viene
scritto. Corretto anche R2-01 di U-OPS-06. CI48903440411 e desktop48903444415
success su 738e357. Review Codex round 1 CHANGES (R1-01 panic sulla
generazione, R1-02 indice `latest` non verificato, R1-03 backup riscritto prima
del rifiuto della chiave), round 2 APPROVED. `verify_full_contract.py` resta
FAIL preesistente. Con U-OPS-08 tutte le task di G-OPS2 (U-OPS-01…08) sono
DONE; il gate resta NOT_VERIFIED finché l'autore non decide se qualificarlo con
limiti o dopo una prova backup/restore sulla VM Windows 11. Integrazione
autorizzata: fast-forward di integration, nessun push di integration. Si
sblocca U-OPS-09 (dipendenze DONE); disponibili anche U-PERF-02 e U-NORM-04;
U-REL-01 bloccata da U-NORM-04.

Chiusura U-PERF-02 (14 dicembre 2026): profiling end-to-end del profilo CAD83
reale sulla forma osservata (187.926 record), chiamata diretta e bridge.
- Workload canonico (B2 assente, PROCEED): valido, parziale, non approvabile;
  5–7 s su Linux e 11 s nella VM Windows.
- Fornitura completa (variante con B2 vuoto): il tempo va nella
  finalizzazione storica in SQLite; l'approvazione è fatta di scritture
  SQLite (13,5 GB per una T1); la memoria cresce in passata 1 e ha il picco
  nella finalizzazione. Nella VM Windows la finalizzazione cresce più del
  resto.
- Il bridge costa qualche percento. Nessuna regressione attribuibile;
  DEC-17 non riaperta.
- CLI con JSONL bufferizzato: 1M diagnostiche da 104,6 a 0,85 s, byte
  identici.
- Corretto un difetto preesistente: dopo PROCEED per B2 una fornitura
  reinviata completa finiva in errore tecnico (`invalid_binding`).
- CI49315314237 e desktop49315323509 success su 889b98c. Review Codex round 1
  BLOCKED, round 2 CHANGES (R2–R5), round 3 APPROVED. `verify_full_contract.py`
  resta FAIL preesistente.
- Le quattro ottimizzazioni proposte nel dossier restano decisioni
  dell'autore.
G-PERF PASS e G-OPS2 PASS con limiti per decisione dell'autore. Integrazione
autorizzata: fast-forward di integration, nessun push di integration.
Prossima U-OPS-09 (dipendenze DONE); U-NORM-04 attende la scelta dell'autore
sul join SIOC 4.2→4.1; U-REL-01 bloccata da U-NORM-04.

Chiusura U-OPS-09 (14 dicembre 2026): checklist per l'uso di dati reali
(`docs/REAL_DATA_CHECKLIST.md`), con 11 domande da chiarire con l'azienda e
le 18 superfici dell'inventario.
- Una voce si chiude solo con la risposta dell'azienda e la verifica che le
  condizioni siano attuate; diniego o condizione pendente la lasciano aperta.
- Non si applica ai dati sintetici; l'app non la controlla e non blocca
  nulla. Le risposte stanno fuori dal repository.
- Oracolo: copertura dell'inventario, completezza, collegamenti, rimandi,
  nessun nome della checklist nei sorgenti; ogni controllo con una mutazione.
- Corretta la riga della chiave nell'inventario, ferma a prima di U-CAD-03.
Review Codex round 2 APPROVED su 949e35e. G-REAL PASS documentale per
decisione dell'autore. Integrazione autorizzata: fast-forward di integration,
nessun push di integration. La verifica aziendale prosegue a cura
dell'autore, fuori dal progetto.
Prossima U-NORM-04, che attende la scelta dell'autore sul join SIOC
4.2→4.1; U-REL-01 e U-REL-02 dipendono da essa.

Chiusura U-NORM-04 (15 dicembre 2026): flusso SIOC operativo e golden
cross-run, sulla «strada 1» scelta dall'autore il 14/12 (DEC-SIOC-SCOPE-01).
- Profilo operativo versionato con i soli tracciati 1–3; `cross-run.1`
  invariato, 4.1 e 4.2 restano nel padre e fuori dal flusso dell'operatore.
- Core: `preflight_cross_run` e budget D09 storico per i profili cross-run;
  PK ripetuta dei tracciati 1–3 rifiutata in seconda passata.
- Desktop: run mensile SIOC e consultazione dello storico nella sezione
  «Storico»; nessuna origine C1/PROCEED CAD sotto SIOC; baseline di gennaio
  proposta solo per un invio vuoto e approvabile; disclosure con i limiti.
- CI49358760123 (core, 7624533) e desktop49513645618 (c8392c5) success.
  Review Codex: round 1 CHANGES (R1-01 MAJOR, R1-02/03 MINOR), round 2
  BLOCKED (CI del rework), round 3 CHANGES (R3-01 MINOR), round 4 APPROVED.
G-SIOC1 PASS con limiti per decisione dell'autore. Integrazione autorizzata:
fast-forward di integration, nessun push di integration.
Prossima U-REL-01 (dipendenze DONE), poi U-REL-02.

Chiusura U-REL-01 (15 dicembre 2026): scope della distribuzione interna,
nessun freeze clinico (D14).
- App desktop 0.2.0 (core e CLI 0.1.1-rc.3) in manifest, lock, SBOM e
  workflow dell'installer, con un test che tiene allineati i sette valori.
- «Funzioni e limiti» dichiara ogni funzione della release: LocalOnly, Full,
  export, storico CAD, run SIOC, backup e ripristino, con i limiti.
- Note di rilascio `docs/releases/desktop-0.2.0.md`; registro P0/P1 nel
  dossier: nessun difetto P0/P1 di prodotto, P1 di qualifica Windows 11
  aperto a carico di U-REL-02.
- Installer 0.2.0 `1cb9f407…` in lintra-releases/desktop-0.2.0 (fuori dal
  repository), nessun tag né release GitHub, non firmato Authenticode.
- CI49531766137 e desktop49523755387 (installer) success su 843e7f7.
  Review Codex round 1 APPROVED, R1-01 MINOR recepito nella chiusura.
G-REL NOT_VERIFIED: nessuna distribuzione. Integrazione autorizzata:
fast-forward di integration, nessun push di integration.
Prossima U-REL-02 (dipendenze U-REL-01, U-OPS-06, U-REL-03 DONE).

Chiusura U-REL-02 (15 dicembre 2026): installer 0.2.0 su Windows 11.
- Installer `1cb9f407…` (exe `54e922c1…`, ricevuta CI 49523755387) installato
  offline per macchina nella VM Windows 11, snapshot senza Lintra.
- Due account standard, sessioni console non elevate: Full, chiave, archivio,
  run CAD83 approvata con report, ricerca del record, backup e ripristino
  verificati; dati dell'altro account negati.
- Aggiornamento a 0.2.1-rc.1 di prova, disinstallazione e reinstallazione:
  16 file di dati identici byte per byte; archivi riaperti con la stessa
  chiave. Oracle `check_evidence.py`.
- Limiti: WebView2 già presente, VM e non PC fisico, aggiornamento solo verso
  la variante di prova, LocalOnly/SIOC/CSV/XLSX/diff/origini/rete non
  esercitati su Windows 11, dati sintetici, installer non firmato, disclosure
  della 0.2.0 più prudente della prova.
- Review Codex round 1 APPROVED su 642d91d. Integrazione autorizzata:
  fast-forward di integration, nessun push di integration.
Tutte le 128 task DONE. G-REL: componenti positivi con limiti e P1 Windows 11
chiuso da evidenze; resta NOT_VERIFIED fino alla firma dell'autore, che cita
l'hash dell'installer e i limiti. Nessuna distribuzione prima della firma.
