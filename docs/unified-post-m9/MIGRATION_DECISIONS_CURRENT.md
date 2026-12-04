# Registro MIG corrente — 11 novembre2026, aggiornato 4 dicembre2026

La fonte30 ottobre resta storica. Questo registro collega le decisioni già
approvate dall'autore10 novembre, gli ADR recepiti e le prove; non inventa
nuove approvazioni. Stato runtime/implementazione nello stato unificato.

Aggiornamento 4 dicembre2026 (T-MIG-P9-05): le colonne di evidenza e residuo
riflettono i gate MIG registrati nello stato unificato, con i limiti scritti
nei rispettivi dossier. G-MIG-9 e G-REL restano aperti.

| Decisione | Stato corrente | Evidenza / gate residuo |
| --- | --- | --- |
| DEC-MIG-01 | USER_APPROVED / RECEIVED | ADR-MIG-001; coesistenza conclusa: rollback dimostrato (P9-02), cutover (P9-03) e ritiro di Slint (P9-04) il 4/12; esito di G-MIG-9 in [G-MIG-9](../verification/unified-post-m9/G-MIG-9.md) (T-MIG-P9-07) |
| DEC-MIG-02 | USER_APPROVED / RECEIVED | ADR-MIG-002; Win11 NSIS offline/perMachine e CachyOS personale: G-MIG-1 e G-MIG-8 PASS con i limiti dei dossier |
| DEC-MIG-03 | USER_APPROVED / RECEIVED | ADR-MIG-003; CSP e guard nativi P1-04 (G-MIG-1); fuzz IPC, XSS/CSP offline e privacy DOM/log/temp/cache P7-01/02/03, WebView2 in P7-08 (G-MIG-7); audit capability P9-08. Limite: crash dump non provocato |
| DEC-MIG-04 | USER_APPROVED product / TECHNICAL_CONTRACT_P2 | Contratto IPC v1 e lifecycle ratificati dall'autore il 15/11 (G-MIG-2 APPROVED design, pacchetto 45fce38); bridge provato in P4 (G-MIG-4), fuzz e race P7-01/05 (G-MIG-7) |
| DEC-MIG-05 | USER_APPROVED / RECEIVED | ADR-MIG-001 e brief UX; galleria UX approvata dall'autore (G-MIG-5), a11y/tastiera/DPI P7-06 (G-MIG-7), parità LocalOnly P9-01 |
| DEC-MIG-06 | TECHNICAL_BASELINE_VERIFIED | cb70bee, CI42990775714 success7 job; nessun WIP08 attuale |
| DEC-MIG-07 | USER_APPROVED / RECEIVED | Parità LocalOnly (P9-01) e signoff Full dell'autore (P9-08); storico U-CAD e SIOC restano nei gate propri, aperti |
| DEC-MIG-08 | USER_APPROVED product / SUPPLY_CHAIN_CHECKED | SBOM, licenze e advisories verificati da `scripts/supply_chain.py` nella CI desktop (P8-02, G-MIG-8 PASS); eccezioni motivate in P8-02, da rivedere entro il 2/3/2027 |
| DEC-MIG-09 | USER_APPROVED / RECEIVED | ADR-MIG-004; test sintetici, G-REAL limitato alle autorizzazioni dei dati specifici |

| Conflitto storico | Esito per G-MIG-0 | Residuo effettivo |
| --- | --- | --- |
| CNF-MIG-01 N-24 | CLOSED: ADR-MIG-001 + ARCH/DET/N-24 | Parità LocalOnly (P9-01), signoff Full (P9-08), rollback (P9-02), cutover (P9-03) e ritiro (P9-04) DONE; esito di G-MIG-9 in [G-MIG-9](../verification/unified-post-m9/G-MIG-9.md) (T-MIG-P9-07) |
| CNF-MIG-02 OS/WebView | POLICY_CLOSED: ADR-MIG-002, eccezioni GUI-only | G-MIG-1 e G-MIG-8 PASS (Win11 NSIS offline, due account, CachyOS) con i limiti dei dossier |
| CNF-MIG-03 pixel/UX | POLICY_CLOSED: brief/protocollo P0-07 | Galleria UX (G-MIG-5) e a11y/prestazioni P7 (G-MIG-7); intervalli di frame Windows NOT_MEASURED per decisione dell'autore |
| CNF-MIG-04 stati storici | CLOSED: matrici U-GOV-02 eP0-02 | Nessuna task originale da rieseguire |
| CNF-MIG-05 package/clap/build Git | CLOSED: confini reali documentati | Nessun refactor implicito; mantenere boundary nei futuri adapter |
| CNF-MIG-06 WIP08/baseline | CLOSED: P0-01 e CI sucb70bee | Ogni nuovo delta richiede le sue prove, non eredita il PASS di cb70bee |

Clap è dipendenza del package che contiene anche la CLI; gli import sono nei
moduli CLI. Il core non importa una GUI. build.rs legge Git durante la build
per la provenienza, non a runtime. Lo script workspace e le prove native
qualificano i confini correnti; nessuna ricostruzione del package è richiesta
per rendere vere formule storiche troppo generiche.

Rischi RSK-MIG-01..10 della fonte (RAM/paging, late events, XSS/privacy,
receipt parziali, SHA/CI, scope regionale, SQLite/recovery, temp/chiave,
account/installer e Full effettivo): verifica aggregata nel gate finale
[G-MIG-9](../verification/unified-post-m9/G-MIG-9.md#rischi-rsk-mig-0110)
(T-MIG-P9-07, 4 dicembre 2026). Chiusi per la migrazione 02, 04, 05, 07, 09 e
10; mitigati con limiti 01, 03 e 08; **aperto RSK-MIG-06** (SIOC/CAD), che
passa a G-SIOC1 e G-CADUI. Le policy
chiuse non sono evidenze di runtime, né un'autorizzazione di pubblicazione.

Riferimenti: [ratifica](RATIFICATION_2026-11-10.md),
[ADR001](../adr/ADR-MIG-001.md), [ADR002](../adr/ADR-MIG-002.md),
[ADR003](../adr/ADR-MIG-003.md), [ADR004](../adr/ADR-MIG-004.md),
[scope](MIGRATION_SCOPE_PARITY.md),
[brief UX](../ui-design-documentation/MIGRATION_TAURI_BRIEF.md),
[budget](MIGRATION_PERFORMANCE_BUDGET.md),
[gate0](../verification/unified-post-m9/G-MIG-0.md).
