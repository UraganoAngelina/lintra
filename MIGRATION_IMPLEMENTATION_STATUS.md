# Stato migrazione React/TypeScript/Tauri 2

Il registro autorevole per le **89 task T-MIG-P0..P9**, prerequisiti, SHA,
prove e gate è [UNIFIED_IMPLEMENTATION_STATUS](UNIFIED_IMPLEMENTATION_STATUS.md).
Questa vista non duplica gli ID né conta le task come parte delle140originali.

Piano originale MIG v1.1 conservato come fonte storica; delta vigente nel
[ponte post-M9](docs/unified-post-m9/MIGRATION_BRIDGE.md) e master unificato v1.0.
Il [grafo](docs/unified-post-m9/DEPENDENCY_GRAPH.json) contiene esattamente89MIG
e39U-* con dipendenze originali preservate e un ingresso U-UI-01→P0-01.

Alla ricezione U-UI-01: **0/89 DONE**, tutte NOT_STARTED; G-MIG-0..9 NOT_VERIFIED.
Questo è il punto di importazione, non un contatore live duplicato: consultare
sempre il registro autorevole per gli avanzamenti successivi.

Scelte di prodotto MIG e D01–D15 già ratificate il10novembre2026. I gate tecnici
e gli ADR specifici P0/P2 richiedono le proprie evidenze. Nessuna nuova ratifica
globale, nessuna falsa GO Tauri derivata dal completamento M9.

Aggiornamento 4 dicembre 2026 (T-MIG-P9-05): cutover (T-MIG-P9-03) e ritiro di
Slint (T-MIG-P9-04) eseguiti. Contatore e gate nel registro autorevole.

Aggiornamento 4 dicembre 2026 (T-MIG-P9-07): gate finale
[G-MIG-9](docs/verification/unified-post-m9/G-MIG-9.md) sul codice `39c1ffa`
(app 0.1.1-rc.5); handoff, change log e scoreboard verso G-REL in
[MAINTENANCE_HANDOFF](docs/migration/MAINTENANCE_HANDOFF.md). La migrazione
tecnica non è la release interna (G-REL).
