# ADR-MIG-001 — Sostituzione mirata N-24 per il nuovo adapter desktop

Decision owner: **autore del progetto Lintra**. Decisione ricevuta in chat
il10 novembre2026 (D01–D15 e mandato unificato; DEC-MIG-01/04/05/07/08 già
approvate). Recepimento: Codex,11 novembre2026, T-MIG-P0-03.
Stato: **USER_APPROVED / REPOSITORY_RATIFIED**. Gate tecnici al 4 dicembre2026:
G-MIG-0..8 registrati nello stato unificato (G-MIG-2 come design approvato),
G-MIG-9 nel gate finale di T-MIG-P9-07
([G-MIG-9](../verification/unified-post-m9/G-MIG-9.md); «Esito» sotto).

Autorità: [ADR-POST-M9-001](../unified-post-m9/RATIFICATION_2026-11-10.md),
recepito in U-GOV-03 `2cd4bdf`, e
[master unificato](../unified-post-m9/MASTER_PLAN_UNIFICATO.md) §§1/6/7.
Non si inventano una nuova firma, un ID chat o una nuova approvazione tecnica.
La ratifica dell'autore è già acquisita; questo ADR la rende consultabile nel
repository. L'approvazione del prodotto non rende PASS i gate MIG.

## Decisione e ambito sostituito

Il nuovo eseguibile desktop usa **React, TypeScript strict, Vite, Tailwind CSS,
shadcn/ui, TanStack Table/Virtual e Tauri2**. Questa scelta sostituisce la
prescrizione esclusiva Slint di N-24/ARCH§39D/DET Addendum B **per il nuovo
adapter**, dopo il gate G-MIG-0. Non sostituisce la library, la CLI o i contratti
normativi; il package condiviso non viene rifatto per spostare clap.

Slint resta operativo e verificato durante la migrazione. Cutover e ritiro
seguono parità LocalOnly+Full, rollback e gate previsti; i test/contratti Slint
restano applicabili al prodotto legacy finché presente. L'adozione React non
riapre le140 task M9 e non cancella le loro evidenze.

Il nuovo adapter è separato dal core/CLI: dipendenze GUI/WebView e frontend
appartengono all'adapter. Rust conserva parsing, compile dello schema, regole,
reference, validazione, proiezioni, namespace, indici/query, report e SQLite.
React presenta lo stato e raccoglie richieste: non implementa regole cliniche,
confronti PK, storia CAD/SIOC o classificazioni normative in TypeScript.
I controlli D11 approvati restano nell'implementazione Rust qualificata.

Un Rust Job Manager possiede file, spool e risultati, con **una validazione
attiva per istanza**. IPC typed e bounded; risultati paginati/virtualizzati,
progresso separato dal dettaglio JSONL. Cancelled, Partial, Unknown, errori
tecnici e normativi conservano il proprio significato. Le firme e i limiti
concreti, stati run/report e ownership saranno verificati nei contratti MIG-P2;
questo ADR non finge una firma già implementata né inventa soglie numeriche.

## Parità, scope e sicurezza

LocalOnly e Full multi-tracciato sono entrambi obbligatori. Non basta riprodurre
la Slint attuale a file singolo. CAD storico è nello stesso master attraverso
U-CAD-01..09 dopo U-UI-02; SIOC normativo e il suo contesto applicativo vengono
collegati al servizio Rust dopo G-MIG-4. Nessun audit-only con flag artificiale
rende disponibile una approval. Nessuna capability è presentata pronta senza
il proprio gate e il perimetro dichiarato dal profilo.

Redesign moderno e responsive durante la migrazione; parità di comportamenti,
stati, diagnostici ed export. Token di design condivisi e font/asset locali.
Le immagini della nuova WebView si qualificano per OS insieme ad accessibilità
e keyboard/focus; non si pretende identità RGB fra motori WebView differenti.
Il vecchio confronto RGB Slint continua a valere per la vecchia UI. Brief,
viewport, prove e budget prestazionali saranno definiti inP0-07 e qualificati
nelle task previste, senza soglie DEC-14 o parallelismo automatico.

Offline/local-only: niente rete applicativa, CDN, telemetry, updater o server.
Dati/file posseduti da Rust, niente storage web persistente di dati sanitari o
key material nel renderer. Nessuna nuova cifratura/password custom/retention;
ACL/ownership e chiave comune esterna32B invariati. Export locale consentito,
shared con warning/consenso; receipt e writer canonici preservati. Threat model
e supply chain/versioni/licenze saranno recepiti inP0-06 e nei gate tecnici.

GUI Windows11 x86_64 con NSIS offline/perMachine e WebView2 offline; Linux GUI
solo build/smoke personale CachyOS. Le eccezioni N-19/N-20/N-23/QG-5/QG-7 sono
limitate all'adapter; policy core/CLI invariata. Dettagli OS e prove inP0-05/ADR
relativo; nessuna promessa di portabilità Linux GUI universale. Windows2025 CI
non equivale alla clean-room Windows11 o a due account/non-admin.

## Verifica e condizioni di efficacia

P0-03 chiude il recepimento della decisione N-24, non G-MIG-0. Tauri non viene
implementato prima diP0-08; gli spike, il bridge, la sicurezza e la distribuzione
mantengono tutti i gate originari. MM9/cutover non è già distribuzione ai colleghi:
G-REL richiede MIG9+CADUI3+SIOC1+OPS2+DUR, installer qualificato e signoff.
Non è concessa pubblicazione/tag/release arbitraria.

Source of truth corrente per questo delta: questo ADR e master unificato;
ARCH§39D/DET Addendum B conservano i dettagli legacy dove non sostituiti.
La voce N-24 del master originale rinvia qui, con applicabilità esplicita.
Gli ADR di OS/security e i contratti MIG successivi non possono spostare
norme nel renderer, indebolire CAS/immutabilità o abbassare i gate.

## Esito: cutover e ritiro di Slint (aggiornamento 4 dicembre2026)

Registrazione, in T-MIG-P9-05, dell'esecuzione delle condizioni fissate qui
sopra. Non è una nuova decisione e non chiude G-MIG-9.

- Parità LocalOnly: [T-MIG-P9-01](../verification/unified-post-m9/T-MIG-P9-01.md).
- Signoff Full dell'autore («Accetto», 4/12, su `2baa48d`):
  [T-MIG-P9-08](../verification/unified-post-m9/T-MIG-P9-08-FULL-SIGNOFF.md).
- Rollback verso Slint dimostrato su CachyOS e Windows 11:
  [T-MIG-P9-02](../verification/unified-post-m9/T-MIG-P9-02.md).
- Cutover controllato approvato dall'autore: app desktop `0.1.1-rc.3`, source
  `2edfe80`, tag `desktop-v0.1.1-rc.3`
  ([T-MIG-P9-03](../verification/unified-post-m9/T-MIG-P9-03.md)).
- Slint rimosso dal repository e dal grafo dei prodotti; sorgente nei tag
  `ui-v0.1.1-rc.1` e `slint-legacy-final`, rollback dagli archivi qualificati
  `lintra-ui 0.1.1-rc.1`
  ([T-MIG-P9-04](../verification/unified-post-m9/T-MIG-P9-04.md)).

Da qui, «Slint resta operativo e verificato durante la migrazione» descrive un
periodo concluso: test e contratti Slint non si applicano più a eseguibili del
repository. Restano aperti T-MIG-P9-06/07 (G-MIG-9) e G-REL; la regola di
riuso della firma Full di T-MIG-P9-08 vale per lo SHA finale.

Aggiornamento in T-MIG-P9-07 (4 dicembre2026): candidato finale `0.1.1-rc.5`,
source `39c1ffa`, con suite native Linux e Windows e firma Full riusata per
decisione dell'autore ([T-MIG-P9-06](../verification/unified-post-m9/T-MIG-P9-06.md));
gate finale, rischi e scoreboard verso G-REL in
[G-MIG-9](../verification/unified-post-m9/G-MIG-9.md); handoff e change log in
[MAINTENANCE_HANDOFF](../migration/MAINTENANCE_HANDOFF.md). G-REL resta aperto.

## Testo N-24 precedente conservato come storia

«UI: Slint, eseguibile separato, renderer software di riferimento, font
incorporati, token di design unici, attribuzione Slint in “Informazioni”, test
visivi in CI; client di ValidationService, nessuna logica normativa».
I dettagli applicabili a Slint restano in ARCH§39D/DET Addendum B. I principi
separazione, token/font locali e client del servizio Rust restano nella nuova
UI; renderer Slint, attribuzione specifica e pixel equality non si trasferiscono
come vincoli tecnici impliciti alla WebView. Le attribuzioni delle dipendenze
adottate devono essere realmente verificate/versionate, non dedotte da questo ADR.
