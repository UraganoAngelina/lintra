# Candidato storico CAD: estensione additiva IPC v1

U-CAD-02, 7 dicembre 2026 (gate G-CADUI1). Estensione additiva del
[wire ratificato](CONTRACT.md), nel perimetro deciso da U-CAD-01
([dossier](../../verification/unified-post-m9/U-CAD-01.md), D-2/D-3/D-4).
Quell'estensione non cambiava campi o valori esistenti. Le forme cambiate dopo
portano `schemaVersion` 2: l'elenco è in [Versione dei DTO](CONTRACT.md#versione-dei-dto).

## Principio

La preview del core (`HistoricalValidationPreview`) e il `HistoricalReview`
che ha prodotto restano sul thread worker che possiede repository e preview.
Lo slot del backend tiene soltanto:
- un riferimento opaco al candidato;
- i campi della review mostrati all'utente;
- il canale della decisione, usabile una sola volta.

Il renderer risponde con il riferimento e la conferma che ha mostrato, mai con
una review: non può forgiare, modificare o sostituire il candidato. Il worker
approva la review che ha conservato (`approve_reviewed`), quindi nessun valore
arrivato dal JS raggiunge il core come review. Il core stesso non permette di
deserializzare un `HistoricalReview` (`historical_validation.rs`, doctest
`compile_fail`).

Un candidato viene pubblicato solo per un esito `Preview` del core, nello stato
che il core riporta: approvabile o no lo decide il core, non lo slot né il JS
(U-CAD-01 D-5).

## Riferimento

```json
{"schemaVersion":1,"instance_id":"<32 hex minuscoli>","candidate_id":"<32 hex minuscoli>"}
```

`instance_id` è il nonce dell'istanza applicativa (lo stesso di RunRef),
`candidate_id` un nonce di 128 bit nuovo per ogni candidato. La sintassi valida
non concede nulla: il riferimento deve coincidere con quello del candidato
corrente. Un candidato per istanza: quello che attende la decisione di un
worker vivo non viene sostituito (`IPC_BUSY` verso il producer). Il worker
tiene un handle per tutto il tempo in cui possiede la preview. Se il worker
termina (cancel, chiusura, errore), il candidato viene ritirato: il suo
riferimento diventa stale e lo slot accetta il candidato successivo. Il
ritiro riguarda solo il candidato di quel worker.

## Operazioni

| Operazione | Payload | Risposta |
| --- | --- | --- |
| `history_candidate_state` | `{schemaVersion, candidate: riferimento \| null}` | stato del candidato |
| `history_candidate_decide` | `{schemaVersion, candidate, confirmation, decision: abandon}` | stato del candidato dopo l'abbandono |
| `history_candidate_approve` | `{schemaVersion, candidate, confirmation, format: jsonl\|csv\|xlsx}` | esito dei dialoghi nativi e stato del candidato (U-CAD-06) |

Da U-CAD-06 `decision: "approve"` in `history_candidate_decide` è
`IPC_INVALID_MESSAGE`: l'approvazione ha la sua operazione, con conferma e
destinazione native.

`candidate: null` risincronizza dopo un reload o una risposta persa.
`confirmation` è testo ASCII stampabile (spazio compreso), da 1 a 256 byte: il
limite rifiuta solo input fuori misura. Il controllo vero è l'uguaglianza con
la conferma del candidato.

Stato del candidato, con forma fissa:

```json
{"schemaVersion":1,"candidate":null,"state":null,"review":null}
{"schemaVersion":1,"candidate":{…},"state":"awaiting_decision","review":{"schemaVersion":1,"base_generation":"3","candidate_revision":"4","confirmation":"APPROVE 4 <fingerprint hex>"}}
```

| state | Significato | Decisione |
| --- | --- | --- |
| `awaiting_decision` | candidato nuovo (core `Validated`) | ammessa una volta |
| `already_committed` | replay di un invio già approvato (core `ApprovedImmutable`): la revisione è quella esistente | nessuna (`IPC_INVALID_STATE`) |
| `approve_requested` | approvazione consegnata al worker | nessuna (`IPC_STALE_CONTEXT`) |
| `abandon_requested` | abbandono consegnato al worker | nessuna (`IPC_STALE_CONTEXT`) |

`base_generation` e `candidate_revision` sono u64 in testo decimale canonico;
`base_generation` è `null` per il primo snapshot del namespace. `confirmation`
è la stringa del core (`HistoricalReview::confirmation`), da mostrare così com'è.
Il client rifiuta una conferma che non nomina la `candidate_revision` mostrata
accanto a essa.

`approve_requested` vuol dire che il worker ha ricevuto la decisione, non che
lo storico sia stato scritto. Gli esiti dell'approvazione (commit, conflitto
CAS, esito incerto e riconciliazione) arrivano in `history_run_state`
(sezione U-CAD-06).

## Errori

| Caso | Codice |
| --- | --- |
| Campo mancante o in più, tipo sbagliato, nonce non esadecimale minuscolo, `decision` fuori enum, conferma vuota, troppo lunga o non ASCII | `IPC_INVALID_MESSAGE` |
| `schemaVersion` del payload o del riferimento diversa da quella attesa | `IPC_UNSUPPORTED_VERSION` |
| Nessun candidato, riferimento di un'altra istanza, di un candidato precedente o inventato | `IPC_STALE_CONTEXT` |
| Conferma diversa da quella del candidato | `IPC_STALE_CONTEXT`, nessuna decisione inviata |
| Seconda decisione | `IPC_STALE_CONTEXT` |
| Worker non più in attesa (cancel, chiusura): la preview non esiste più. Il candidato viene ritirato dallo slot, che torna `candidate: null` e accetta il candidato successivo | `IPC_STALE_CONTEXT` |
| Decisione su `already_committed` | `IPC_INVALID_STATE` |
| Prima di `app_info`, o prima che esista la configurazione (lo stesso gating delle altre operazioni del backend, come `catalog_page`) | `IPC_INVALID_STATE` |

## Preflight di archivio, chiave e namespace (U-CAD-03)

Prima di una run storica il backend verifica, con le funzioni del core:
- la chiave (`FilePersistenceKeyProvider::load`: file di 32 byte, sorgente
  sicura);
- l'archivio (`SQLitePersistenceAdapter::open`: header, integrità e audit
  HMAC dell'archivio confrontato con la chiave);
- il namespace (`HistoricalValidationService::preflight_snapshot`).

L'ultima è un'API del core in sola lettura: esegue gli stessi controlli che
`validate_snapshot` fa prima di leggere un input, con lo stesso codice
(risoluzione storica, policy del profilo, binding di namespace e periodo,
audit dell'archivio, generazione corrente). Non legge input, non apre
sessioni e non scrive.

File della chiave e cartella dell'archivio si scelgono in dialoghi nativi
aperti da Rust. Il renderer invia solo il Key ID (non segreto, D06), i
riferimenti opachi, l'ID dell'invio e i valori del namespace, e non riceve
mai un percorso. Un archivio nuovo si crea solo nella cartella `archives`
della radice dati per account (U-OPS-03, decisione dell'autore dell'11
dicembre 2026): il renderer manda un nome, Rust crea
`<radice>/archives/<nome>` con `SQLitePersistenceAdapter::create` e la chiave
caricata, e lo tiene come archivio verificato. Fuori dall'app gli archivi si
creano con `lintra history init`.

Il nome è un solo nome di cartella, uguale su Windows e Linux: da 1 a 64
caratteri ASCII fra lettere, cifre, `-` e `_`, che inizia con una lettera o
una cifra e non è un nome di dispositivo Windows (`CON`, `PRN`, `AUX`, `NUL`,
`COM1`…`COM9`, `LPT1`…`LPT9`, senza distinzione di maiuscole). Niente punti,
spazi, separatori o lettere accentate. Il nome non deve contenere dati
personali.

| Operazione | Payload | Risposta |
| --- | --- | --- |
| `history_archive_state` | `{schemaVersion}` | stato |
| `history_key_choose` | `{schemaVersion, key_id}` | stato; apre il dialogo del file |
| `history_archive_choose` | `{schemaVersion}` | stato; apre il dialogo della cartella |
| `history_archive_create` | `{schemaVersion, name}` | stato; crea l'archivio nella cartella per account |
| `history_archive_backup` | `{schemaVersion, archive_ref}` | backup verificato dell'archivio mostrato (U-OPS-06, T-UR-119) |
| `history_archive_restore` | `{schemaVersion}` | ripristino isolato di un backup; apre il dialogo della cartella (U-OPS-08) |
| `history_namespace_parameters` | `{schemaVersion, schema_ref}` | parametri del profilo storico |
| `history_namespace_check` | `{schemaVersion, schema_ref, archive_ref, submission_id, values}` | esito del preflight |

Stato, a forma fissa:

```json
{"schemaVersion":1,"key":{"schemaVersion":1,"key_id":"…"},"archive":{"schemaVersion":1,"archive_ref":"<32 hex>","storage_format":"3","name":"storico-cad"},"rejection":null}
```

- `name` (M-FLUSSI-07) è il nome della cartella dell'archivio, perché Storico
  dica quale archivio legge anche quando è stato scelto nel dialogo: solo
  lettere e cifre ASCII, `-` e `_`, iniziale lettera o cifra, al massimo 128
  byte. Un nome diverso (spazi, accenti, possibili dati personali) arriva
  `null`; il percorso non lascia mai Rust.

- Un archivio esiste solo insieme alla chiave che lo ha verificato. Una nuova
  scelta della chiave lo lascia cadere; una chiave rifiutata lascia `key` e
  `archive` a `null`.
- Un dialogo annullato non cambia nulla.
- `archive_ref` è un nonce di 128 bit, nuovo a ogni verifica.
- `rejection` è valorizzato solo nella risposta alla scelta rifiutata:
  - chiave: `key_id_invalid`, `key_source_invalid`, `key_unavailable`,
    `key_unsafe`, `key_changed`, `key_length`, `key_is_input` (il file è un
    input del piano, della run corrente o dell'ultimo report, quindi i suoi
    byte possono già essere in diagnostici o report: rifiutato prima di
    leggerlo);
  - archivio: `key_inside_archive` (il file della chiave sta dentro la
    cartella, regola della CLI), `archive_missing`, `archive_unrecognized`,
    `archive_corrupt`, `archive_unsafe` (cartella non privata o percorso non
    sicuro), `archive_filesystem`, `archive_version`,
    `archive_upgrade_required`, `archive_busy`, `archive_unavailable`,
    `key_mismatch` (stesso Key ID, byte diversi), `protection_incompatible`.

  Ogni motivo è un errore del core, uno a uno, tranne `key_is_input`.

Il file della chiave non è mai un input ordinario. Un file caricato come
chiave resta escluso per tutta la vita dell'istanza, anche dopo una scelta di
chiave rifiutata o la scelta di un'altra chiave: `plan_input_choose` lo
rifiuta con `IPC_INVALID_STATE` prima di leggerlo, e `validation_start`
rifiuta un piano che ha un input diventato nel frattempo un suo alias.

Un file caricato come chiave non è nemmeno una destinazione dell'export, né
come report né come file di riepilogo (`.summary.json`), anche quando l'export
era stato preparato prima di caricare la chiave: `export_prepare` risponde
`rejected` con `destination_not_allowed`, prima di ogni conferma, ed
`export_execute` termina `failed` senza pubblicare nulla. Vale anche per le
chiavi caricate in precedenza. Mentre un export sta scrivendo,
`history_key_choose` risponde `IPC_BUSY` senza aprire il dialogo: il worker ha
già fissato i file da proteggere e non conoscerebbe una chiave caricata dopo.
Quando l'export termina o viene annullato, la scelta torna disponibile.

Gli alias si riconoscono con la regola che l'export usa per gli input
(`ProtectedInput::names`): stesso percorso canonico oppure stessa identità del
file, cioè dispositivo e inode su Unix, numero di serie del volume e indice
del file su Windows. Sono quindi coperti anche gli hard link, compresi quelli
creati dopo il caricamento della chiave.

Il namespace parte dallo schema del catalogo (`schema_ref` di `catalog_page`),
risolto come snapshot storico. Il compilatore ordinario di un piano Full
rifiuta le capability di persistenza, quindi uno schema CAD non diventa mai un
piano. `history_namespace_parameters` restituisce
`{schemaVersion, schema_ref, kind: snapshot|cross_run, parameters: [{schemaVersion, parameter_id,
value_kind: text|integer, namespace: bool}], rejection: null}`, nella stessa
forma dei descrittori del piano (`namespace` da U-CAD-07), oppure `kind: null,
parameters: null` con `rejection: "not_historical"`. `kind` (U-NORM-04) dice
come Rust esegue lo schema: `snapshot` (CAD), `cross_run` (SIOC, sezione
U-NORM-04). Domini e intervalli restano nel core.

`values` è `[{schemaVersion, parameter_id, value: {schemaVersion, kind:
text|integer, text}}]`: al massimo 32 voci, ogni ID una volta. Il valore ha lo
stesso DTO di `plan_parameter_set`. `submission_id` e gli ID vanno da 1 a 128
byte, senza caratteri di controllo; le altre regole sono del core. Esito:

```json
{"schemaVersion":2,"preflight":{"schemaVersion":2,"archive_ref":"…","kind":"snapshot","base_generation":null,"year":2026,"quarter":1,"month":null},"rejection":null}
{"schemaVersion":2,"preflight":null,"rejection":"invalid_binding"}
```

- Il periodo è un trimestre per `kind: "snapshot"` (`month: null`). Per
  `kind: "cross_run"` è il mese di invio (SIOC, `quarter: null`) o il trimestre
  (HOSPICE, `month: null`): esattamente uno dei due.
- `base_generation` è la generazione corrente del namespace in quell'archivio
  (testo u64, `null` se mai scritto). La run la osserva di nuovo e la riporta
  nella review: può cambiare fra preflight e run.
- Motivi del rifiuto:
  - `invalid_request`: ID dell'invio rifiutato dal core;
  - `not_historical`;
  - `invalid_binding`: valore assente, in più, fuori dominio o oltre i64;
  - `key_mismatch`, `protection_incompatible`;
  - i motivi di archivio elencati sopra;
  - solo per `history_archive_create`: `archive_exists`, la cartella ha già
    un archivio (il core non scrive sopra). Una cartella esistente vuota e
    privata viene usata; una non privata dà `archive_unsafe` e resta com'è.
- Una creazione rifiutata, come una scelta rifiutata, toglie l'archivio
  corrente e conserva la chiave.

Backup (U-OPS-06, BACKUP-B; decisione dell'autore dell'11 dicembre 2026: il
backup si fa dall'app, nella card «Chiave e archivio»). `archive_ref` è
l'archivio che la sezione mostra: se nel frattempo Rust ne tiene un altro, per
esempio quello risolto da Analisi, la risposta è `IPC_STALE_CONTEXT` e nulla è
copiato; al rientro in Storico la sezione rilegge lo stato e risolve di nuovo
l'archivio del flusso scelto (T-UR-119). Rust copia l'archivio
verificato con `SQLitePersistenceAdapter::backup` in una cartella nuova di
`<radice>/backups`, chiamata `<nome>-AAAAMMGG-hhmmss` (UTC; `<nome>` è quello
della cartella dell'archivio se rispetta la regola dei nomi, altrimenti
`archivio`). Risposta:

```json
{"schemaVersion":2,"backup":{"schemaVersion":1,"name":"cad-20261211-142101","storage_format":"3"},"rejection":null}
{"schemaVersion":2,"backup":null,"rejection":"backup_unverified"}
```

- La copia è transazionale (`VACUUM INTO` della connessione dell'archivio),
  mai una copia del file aperto: prende lo stato confermato, anche con un altro
  processo che scrive.
- Rust la riapre con la chiave dell'archivio (stessi controlli di «Scegli
  l'archivio») e ne confronta il contenuto logico con quello dell'archivio letto
  subito dopo la copia, sotto lo stesso lock (`VACUUM INTO` non può stare in
  una transazione: una scrittura di un altro processo in quell'istante fa
  fallire la verifica, non passa inosservata). Se non coincide, `backup_unverified`: la cartella
  viene rimossa e l'archivio resta com'era.
- `backup_left`: il backup non è riuscito, per qualsiasi motivo, e il sistema
  non ha permesso di rimuovere la copia. Resta in `backups`, non verificata;
  l'archivio non è cambiato (T-UR-075).
- `backup_exists`: c'è già una cartella con quel nome, anche se l'ha appena
  creata un'altra istanza; Rust non scrive sopra e non la rimuove.
  Gli altri motivi sono quelli di archivio elencati sopra.
- Il renderer riceve solo il nome della cartella, mai un percorso. L'archivio
  corrente resta scelto in ogni caso.
- Il backup si apre anche come qualsiasi archivio, con «Scegli l'archivio» e
  la stessa chiave; ma da quel momento le run scrivono nel backup. Per
  ripartire da un backup senza toccarlo c'è il ripristino (sotto).
- Lo stesso valore di verifica è la prova che il core chiede prima
  dell'upgrade irreversibile 1→2 (`upgrade_storage_v1_to_v2`): senza un backup
  verificato del contenuto attuale l'upgrade si ferma con `BackupRequired` e
  non scrive nulla.

Ripristino isolato (U-OPS-08; decisioni dell'autore dell'11 dicembre 2026:
ripristino dall'app, nella stessa card, con verifica di tutta la storia).
Con la chiave caricata, Rust apre il dialogo della cartella. Il backup scelto
viene ripristinato con `SQLitePersistenceAdapter::restore` in una cartella
nuova di `<radice>/archives`, chiamata `<nome>-ripristino-AAAAMMGG-hhmmss`
(UTC; `<nome>` è quello della cartella scelta se rispetta la regola dei nomi,
altrimenti `archivio`). Risposta:

```json
{"schemaVersion":2,"state":{…stato…},"restored":{"schemaVersion":1,"name":"cad-20261211-142101-ripristino-20261211-150000","namespaces":"2","revisions":"3","records":"3","facts":"2"}}
{"schemaVersion":2,"state":{…stato con rejection…},"restored":null}
```

- Il backup viene aperto in sola lettura con la chiave (header, versione,
  `quick_check`, audit HMAC, foreign key): SQLite non può scriverci. Un backup
  con un journal da recuperare (una transazione interrotta) è rifiutato con
  `restore_unverified`, e database e journal restano come sono. La copia è quella di BACKUP-B:
  `VACUUM INTO`, cartella prenotata in modo atomico, mai dentro il backup,
  riaperta e confrontata.
- Poi Rust verifica tutta la storia della copia (`verify_history`): ogni
  namespace, ogni revisione da 1 alla generazione (una revisione mancante è un
  danno, non un'assenza), con sorgente firmata, record, manifest e fatti.
  Verifica anche la colonna delle identità usata dalle ricerche e l'indice
  `latest`: deve contenere esattamente l'occorrenza più recente di ogni
  identità. `restored` riporta i conteggi, come testo u64. Una copia che non si verifica
  viene rimossa.
- Il ripristino diventa l'archivio corrente. Come per una scelta, un ripristino
  rifiutato toglie l'archivio corrente e conserva la chiave. Un dialogo
  annullato non cambia nulla e risponde con lo stato attuale e `restored` a
  `null`.
- Nessun archivio esistente, backup compreso, viene scritto; il renderer
  riceve solo il nome della cartella e i conteggi.
- Motivi del rifiuto: quelli di «Scegli l'archivio» (compreso
  `key_inside_archive`), più `restore_exists` (il nome è già preso; Rust non
  scrive sopra) e `restore_unverified` (la copia non corrisponde al backup ed
  è stata rimossa, oppure il backup ha un journal da recuperare) e
  `restore_left` (il ripristino non è riuscito e la copia, non verificata, non
  si è potuta rimuovere: resta fra gli archivi). Un backup con la storia danneggiata dà `archive_corrupt`.

| Caso | Codice |
| --- | --- |
| Campo mancante o in più, tipo sbagliato, testo vuoto, troppo lungo o con controlli, ID ripetuto, più di 32 valori, intero non decimale | `IPC_INVALID_MESSAGE` |
| `schemaVersion` diversa da quella attesa, anche in un valore | `IPC_UNSUPPORTED_VERSION` |
| `history_archive_choose` o `history_archive_create` senza chiave caricata | `IPC_INVALID_STATE` |
| `history_archive_create` con la radice per account non disponibile (`app_info.account_data` ≠ `ready`) | `IPC_INVALID_STATE` |
| `history_archive_create` con un nome fuori dalla regola | `IPC_INVALID_MESSAGE` |
| `history_archive_backup` senza archivio verificato o con la radice per account non disponibile | `IPC_INVALID_STATE` |
| `history_archive_restore` senza chiave caricata o con la radice per account non disponibile | `IPC_INVALID_STATE` |
| `history_archive_choose`, `history_archive_create`, `history_archive_backup` o `history_archive_restore` durante una run storica attiva | `IPC_BUSY` |
| `history_key_choose` mentre un export sta scrivendo | `IPC_BUSY` |
| `schema_ref` o `archive_ref` diversi da quelli correnti | `IPC_STALE_CONTEXT` |
| Prima di `app_info` o della configurazione | `IPC_INVALID_STATE` |
| Dialogo nativo fallito | `IPC_TECHNICAL_FAILURE` |

## Origini C1, omissioni e consenso PROCEED (U-CAD-04)

Decisioni dell'autore, 7 dicembre 2026:
- l'elenco degli eventi da attestare è un sottoprodotto della stessa run;
- l'operatore riconosce l'evento in un dialogo nativo aperto da Rust.

**Core.** `validate_snapshot_with_missing_origins` è `validate_snapshot` che
riempie anche l'elenco delle entità rimaste Unknown per mancanza di origine
(`MissingHistoricalOrigin`). Un'entità vi compare se è citata da record
sorgente della run e non ha né un'iniziale viva nell'inventario qualificato,
né un'origine nell'archivio, né un'attestazione passata alla run.

L'elenco non aggiunge valutazioni e non cambia esiti: `validate_snapshot`
delega a questa funzione con un elenco scartato. I valori di correlazione
restano nel tipo del core. `attest` costruisce l'attestazione C1 dai valori
del record stesso, con i controlli di `from_document`: documento non vuoto il
cui SHA-256 è quello dichiarato, riferimento e responsabile non vuoti, periodo
valido. Un'attestazione non può quindi nominare un evento diverso da quello
elencato. La run controlla ancora che l'origine non sia successiva al proprio
periodo (`InvalidRequest`).

**Ciclo di vita.** La run (U-CAD-05) pubblica nel backend:
- l'elenco degli eventi senza origine;
- le tracce che ha trovato assenti, calcolate da Rust sugli input.

Tutto è legato all'archivio verificato (`archive_ref`) e allo scope della run,
cioè namespace e periodo. La run successiva dello stesso scope riprende le
attestazioni e il consenso. Un altro archivio, una nuova chiave o un altro
scope li scartano. Lo stesso scope conserva le attestazioni; il consenso
resta solo se le tracce assenti sono esattamente le stesse. Fino a U-CAD-05
nessuna run pubblica in produzione: le pagine sono vuote (`period: null`,
`omission: null`).

| Operazione | Payload | Risposta |
| --- | --- | --- |
| `history_origins_page` | `archive_ref`, `offset` (testo u64) | pagina di eventi |
| `history_origin_attest` | `archive_ref`, `origin_ref`, `year`, `quarter`, `reference`, `responsible`, `evidence_sha256` | esito |
| `history_origin_withdraw` | `archive_ref`, `origin_ref` | esito |
| `history_omissions_state` | `archive_ref` | omissioni |
| `history_omissions_consent` | `archive_ref`, `omission_ref`, `confirmation` | omissioni |

Pagina, al massimo 64 eventi:

```json
{"schemaVersion":1,"archive_ref":"…","period":{"schemaVersion":1,"year":2026,"quarter":1},
 "offset":"0","entries":[{"schemaVersion":1,"origin_ref":"…","join_id":"initial","trace_id":"O",
 "lines":["1"],"line_count":"1","attestation":null}],"next_offset":"1","has_more":false}
```

Un evento è citato da:
- un `origin_ref` opaco (32 hex, nonce nuovo a ogni pubblicazione, anche per
  un evento attestato che la pubblicazione conserva);
- gli ID di collegamento e tracciato dello schema;
- le prime 8 righe dell'input che lo citano, più il totale.

Le righe sono già ammesse nell'IPC delle diagnostiche. `attestation` è `null`
oppure `{schemaVersion, year, quarter, reference, responsible,
evidence_sha256}`.

**Attestazione.** Il renderer invia il riferimento e i dati dichiarati:
- periodo d'origine (anno 1–9999, trimestre 1–4);
- riferimento e responsabile (1–256 byte, non vuoti, senza controlli);
- SHA-256 atteso del documento (64 hex minuscoli).

Rust poi, in quest'ordine:
1. rifiuta un'origine successiva al periodo della run (`period_after_run`),
   prima di ogni dialogo;
2. apre il dialogo nativo del documento (annullato: `cancelled`);
3. rifiuta un file caricato come chiave in questa istanza
   (`document_is_key`), prima di leggerlo;
4. legge il documento:
   - `document_unavailable` se non è un file regolare, controllato prima di
     aprirlo (una FIFO o un device non bloccano il thread della GUI) e di
     nuovo sul file aperto, oppure se non è leggibile;
   - `document_empty` se è vuoto;
   - `document_too_large` oltre 64 MiB;
5. costruisce l'attestazione con il core; un hash diverso da quello
   dichiarato dà `evidence_mismatch`;
6. apre la conferma nativa, con Annulla come scelta predefinita. È l'unico
   punto in cui compaiono i valori di correlazione: nomi e valori dei campi
   dell'evento, collegamento, tracciato, righe, periodo, riferimento,
   responsabile, SHA-256. I valori sono resi come nelle diagnostiche: i
   caratteri di controllo (NUL compreso) e le barre rovesciate sono
   escapati, e i byte esatti compaiono in esadecimale quando il testo è
   escapato o non decodificabile, così l'API nativa non tronca né nasconde
   nulla. L'attestazione usa comunque i byte originali. Annullata:
   `cancelled`.

L'orario dell'attestazione è quello di Rust. L'esito è:

```json
{"schemaVersion":1,"origin_ref":"…","outcome":"attested","rejection":null}
{"schemaVersion":1,"origin_ref":"…","outcome":"rejected","rejection":"evidence_mismatch"}
```

`outcome` è `attested`, `cancelled`, `rejected` o, per il ritiro,
`withdrawn`. Il ritiro rimette l'evento fra quelli da attestare.

**Omissioni e PROCEED.** `history_omissions_state` restituisce
`{schemaVersion, archive_ref, omission, rejection: null}`. `omission` è
`null` se non manca alcuna traccia, altrimenti `{schemaVersion, omission_ref,
traces, consent}`: le tracce assenti come le ha calcolate Rust. Anche
`omission_ref` è nuovo a ogni pubblicazione, quando il consenso è
conservato.

Il consenso richiede la conferma letterale `PROCEED` (maiuscole, senza
spazi); ogni altro testo dà `rejection: "confirmation_mismatch"` e non
registra nulla. Rust costruisce `MissingTraceProceedConsent` con le tracce
che ha calcolato, mai con un elenco del JS, quindi le omissioni sono esatte.
Il consenso non rende la run Complete: il core la tiene Partial, e le regole
Unknown o saltate non diventano mai approvabili.

| Caso | Codice |
| --- | --- |
| Campo mancante o in più, anno o trimestre fuori dominio, testo vuoto o con controlli, hash non esadecimale minuscolo | `IPC_INVALID_MESSAGE` |
| `archive_ref` diverso dall'archivio verificato; `origin_ref` o `omission_ref` mai pubblicati o di una pubblicazione precedente | `IPC_STALE_CONTEXT` |
| Attestare un evento già attestato; ritirare un'attestazione inesistente | `IPC_INVALID_STATE` |
| Dialogo nativo fallito | `IPC_TECHNICAL_FAILURE` |

## Run storica, preview e gating (U-CAD-05)

Decisioni dell'autore, 9 dicembre 2026:
1. nessuna approvazione prima di U-CAD-06 (superata da U-CAD-06: vedi la
   sezione sull'approvazione);
2. gli input della run hanno un percorso storico separato: piano e
   `configuration_select` restano invariati (uno schema CAD non diventa mai
   un piano, U-CAD-03);
3. la politica dei dati di riferimento si sceglie a ogni run, senza default;
4. la GUI ha una sezione «Storico» completa.

| Operazione | Payload | Risposta |
| --- | --- | --- |
| `history_run_traces` | `schema_ref` | tracce del profilo e input scelti |
| `history_input_choose` | `schema_ref`, `trace_id` | esito del dialogo nativo |
| `history_run_start` | `schema_ref`, `archive_ref`, `submission_id`, `values`, `reference_policy` | run avviata o motivo |
| `history_run_state` | nessun campo oltre `schemaVersion` | stato della run |

**Tracce e input.** `history_run_traces` restituisce le tracce del profilo
storico nell'ordine del profilo, ciascuna con l'anteprima dell'input scelto
(gli stessi contatori di `plan_input_choose`) oppure `null`; uno schema
senza profilo dà `traces: null, rejection: "not_historical"`.
`history_input_choose` apre il dialogo nativo dei file; un file caricato
come chiave è `IPC_INVALID_STATE`, Annulla dà `disposition: "cancelled"` e
lascia la scelta precedente.

```json
{"schemaVersion":1,"schema_ref":"i_schema_0","traces":[{"schemaVersion":1,"trace_id":"A","input":{"schemaVersion":1,"file_size":"8","sampled_bytes":"8","lf":"1","crlf":"0","lone_cr":"0","reached_eof":true}},{"schemaVersion":1,"trace_id":"B1","input":null}],"rejection":null}
```

**Avvio.** `values` ha la forma di `history_namespace_check` (al massimo 32,
ID unici). `reference_policy` è `strict` o
`continue_with_available_evidence` (`DatasetPreparationPolicy`). Rust, in
quest'ordine:
1. rifiuta l'avvio con una run storica attiva (`IPC_BUSY`);
2. divide le tracce del profilo in presenti (input scelto) e assenti;
   nessun input è `IPC_INVALID_STATE`;
3. ricontrolla che nessun input sia la chiave e che ogni input sia ancora
   leggibile;
4. lega i valori come `history_namespace_check` (stessi motivi di rifiuto);
5. se mancano tracce senza il consenso PROCEED per esattamente quelle
   tracce, pubblica le omissioni (U-CAD-04) e risponde `rejection:
   "consent_required"` senza avviare nulla;
6. legge il budget soft D09 (`resource-budget.json`) come all'avvio
   ordinario: un file non valido è `IPC_INVALID_STATE` e non avvia nulla;
7. avvia il worker nello slot di validazione unico dell'istanza (`Jobs`):
   gate D09, progresso, annullamento, ack e report come la validazione
   ordinaria.

```json
{"schemaVersion":2,"run":{"schemaVersion":1,"instance_id":"…","run_id":"2"},"rejection":null}
{"schemaVersion":2,"run":null,"rejection":"consent_required"}
```

Con un budget configurato il worker conta prima gli stessi input e
reference della richiesta, con lo schema risolto sul percorso storico
(`historical_resource_preflight` nel core); oltre soglia attende la scelta
esplicita (`validation_budget`, `validation_budget_decide`) legata alla run;
la sezione «Storico» la chiede con lo stesso dialogo dell'analisi ordinaria.
Un rifiuto chiude il job `not_started`. Subito prima della lettura,
`verify_unchanged` ricontrolla file, richiesta e hash dello schema sullo
stesso percorso: un file cambiato chiude il job come errore tecnico.

Il worker esegue `validate_snapshot_with_missing_origins` sull'archivio
verificato dal preflight, con attestazioni e consenso dello stesso scope.
Alla fine pubblica gli eventi senza origine e le tracce assenti per la run
successiva. Una `Preview` del core va nello slot del candidato
(`history_candidate_state`) e attende l'operatore. Abbandono, annullamento
e chiusura dell'app cancellano la preview. L'approvazione è descritta nella
sezione U-CAD-06.

**Stato.** `history_run_state` restituisce la run corrente, oppure tutti i
campi `null` se non ce n'è:

```json
{"schemaVersion":1,"run":{…},"archive_ref":"…","phase":"awaiting_decision","rejection":null,
 "outcome":{"schemaVersion":1,"approvable":true,"status":"completed_valid","completeness":"complete",
  "truncated":false,"non_definitive":false,"unknown_evaluations":"0","skipped_evaluations":"0",
  "reference_completeness":"complete","missing_origins":"0","cross_run":null,
  "traces":[{"schemaVersion":1,"trace_id":"A","presence":"present","records":"5"}],
  "candidate":{"schemaVersion":1,"state":"validated",
   "audit":{"schemaVersion":1,"inserted":"1","updated":"0","disappeared":"0","reactivated":"0","unchanged":"4"},
   "origins":[]}},
 "decision":null,"approval":null,"terminal":null}
```

- `phase`: `running`, `awaiting_decision` (preview in attesa della
  decisione) o `finished`. La run finisce con il suo job: `finished`
  esattamente quando `terminal` non è `null`, anche se il worker non ha
  raggiunto la valutazione (annullamento prima dell'avvio o al gate D09,
  budget rifiutato).
- `terminal`: l'esito terminale del job nella forma di `outcome` di
  `validation_state` (`validation`, `technical_failure`, `not_started`).
  `not_started` vale solo per un annullamento prima della valutazione. Se il
  core si ferma dopo, senza restituire una summary, il terminale è
  `validation` con `cancelled`, `partial` e senza report, e `outcome` resta
  `null` (T-UR-100).
  Resta anche dopo l'ack e dopo un'altra run nello slot. Con la politica
  `strict` e le evidenze di riferimento incomplete l'esito è
  `technical_failure`, con `rejection`, `outcome` e `decision` a `null`;
  la sezione «Storico» lo mostra come avviso e il report precedente resta.
- `rejection`: un errore del core dopo l'avvio, con i motivi del preflight
  più `generation_conflict` e `submission_already_approved` (l'ID di invio
  nomina già uno snapshot approvato con un'altra sorgente:
  `E_APPROVED_SESSION_IMMUTABLE` del core); il job termina come errore
  tecnico.
- `outcome`: fatti aggregati della run, mai record o valori. `approvable` è
  `true` solo per una `Preview` del core, e solo allora `candidate` non è
  `null`. Il gating è quindi del core: Unknown, Partial, PROCEED, evidenze
  di riferimento incomplete e origini mancanti danno `ValidationOnly`, che
  la GUI mostra con i suoi fatti e senza alcuna decisione. Una traccia
  assente ha `records: null`.
- `candidate.origins`: le origini attestate che la preview registrerebbe;
  `state: "already_committed"` per uno snapshot già nell'archivio.
- `decision`: `abandoned`, `cancelled`, `approved`, `not_approved` o
  `outcome_unknown`, solo per una preview conclusa. Il worker la registra prima
  che il job termini: fino al terminale la risposta resta quella di una run
  aperta, senza decisione né approvazione, salvo un tentativo
  `not_published` che attende una nuova decisione (T-UR-125).
- `approval`: l'ultimo tentativo di approvazione (U-CAD-06), `null` prima
  del primo.

Il client rifiuta come `IPC_INVALID_MESSAGE` una risposta in cui
`approvable` e `candidate` non concordano, una decisione senza candidato o
prima della fine, un `awaiting_decision` senza candidato, un `finished`
senza `terminal` o un `terminal` prima della fine.

**Ciclo di vita.** Il job della run va confermato con
`validation_acknowledge` come una validazione ordinaria, prima di un nuovo
avvio. La run resta attiva finché il suo job non è terminale; da quel
momento chiave e archivio si possono cambiare di nuovo. Mentre la preview attende una decisione lo stadio del job è
`finalizing`: `validation_cancel` risponde `too_late`, e la run si chiude
abbandonando il candidato. Con una run attiva, la scelta di chiave e
archivio è `IPC_BUSY`. Il report della run è quello ordinario, pubblicato al
termine (dopo la decisione, per una preview).

| Caso | Codice |
| --- | --- |
| Campo mancante o in più, policy sconosciuta, valori duplicati o oltre 32, testo vuoto o con controlli | `IPC_INVALID_MESSAGE` |
| `schema_ref` o `trace_id` sconosciuti, `archive_ref` diverso dall'archivio verificato | `IPC_STALE_CONTEXT` |
| Nessun input, input che è la chiave, schema senza profilo in `history_input_choose` o all'avvio, job precedente terminato ma non confermato, `resource-budget.json` non valido | `IPC_INVALID_STATE` |
| Run storica o validazione ancora in corso | `IPC_BUSY` |
| Input non più leggibile, dialogo nativo fallito | `IPC_TECHNICAL_FAILURE` |

## Approvazione (U-CAD-06)

Decisioni dell'autore, 9 dicembre 2026:
1. export nativo: «Approva» apre una conferma nativa e il dialogo di
   salvataggio. Nel callback di `approve_reviewed`, prima del commit, il
   worker pubblica report, riepilogo, diff di audit (JSONL) e riepilogo
   dell'audit con le regole di U-OPS-04: destinazione locale libera,
   condivisa con avviso e consenso, sovrascrittura come scelta separata.
   Ogni file è atomico; se uno fallisce non c'è commit;
2. dopo `CommitOutcomeUnknown` riconciliato come `NotPublished` l'errore resta
   visibile; una nuova approvazione richiede una nuova conferma e una nuova
   destinazione. Nessun nuovo tentativo automatico.

**Richiesta.** Il renderer invia il riferimento, la conferma che ha ricevuto
e il formato del report. Nessun percorso, nessun consenso, nessun flag di
sovrascrittura. Rust, in quest'ordine e senza lock durante i dialoghi:
1. controlla riferimento, stato `awaiting_decision` e conferma come
   `history_candidate_decide` (stessi codici, prima di aprire un dialogo);
2. chiede la conferma nativa «Approvare il candidato?» con revisione e base;
3. apre il dialogo di salvataggio per l'estensione del formato;
4. ricava i quattro file: `<file>`, `<file>.summary.json` (come l'export),
   `<file>.audit.jsonl` e `<file>.audit-summary.json`;
5. rifiuta, senza chiedere altro, una destinazione relativa, con la cartella
   inesistente, una cartella o un collegamento al posto di un file, un file
   dentro la cartella dell'archivio o negli spool privati, un input della
   run, un file caricato come chiave o un documento attestato in questa
   istanza, anche ritirato o di un altro archivio (`ProtectedInput`, anche
   tramite alias o hard link). L'identità del documento è quella del file
   letto, catturata prima della lettura e ricontrollata dopo, mai il
   percorso riletto dopo la conferma;
6. valuta le destinazioni (`ReportDestinationAssessment`): se una è
   condivisa o indeterminata chiede il consenso con il testo dell'export;
7. se un file esiste chiede la sostituzione, separatamente;
8. affida il piano al worker e invia la decisione.

```json
{"schemaVersion":1,"disposition":"requested","candidate":{…,"state":"approve_requested",…}}
{"schemaVersion":1,"disposition":"native_confirmation_declined","candidate":{…}}
```

`disposition` è `requested`, `native_confirmation_declined`,
`native_selection_cancelled` o `destination_not_allowed`. Senza `requested`
non è stato chiesto né scritto nulla e `candidate` è lo stato attuale dello
slot (può essere cambiato durante i dialoghi). Con `requested` il client
esige lo stesso candidato in `approve_requested` con la stessa conferma.

**Worker.** Il worker chiama `approve_reviewed` sulla review che ha tenuto.
Nel callback pubblica i quattro file: prima prepara i due file di audit
(diff copiati dallo spool privato in `0700`, riepilogo nella busta della CLI
`{"format_version":1,"phase":"historical_preview","audit":…}`), poi il report
e il suo riepilogo con il motore di export e l'autorizzazione delle
destinazioni, infine completa i due file di audit. Prima e dopo il report
ricontrolla destinazioni e autorizzazione (`verify_unchanged`). Se un file
non viene pubblicato il callback fallisce e il core non apre la
transazione. L'esito è quello del core, senza rollback dichiarati:

| Esito del core | `approval.outcome` | `decision` | `terminal` del job |
| --- | --- | --- | --- |
| commit | `committed`, con `revision` | `approved` | `validation` |
| annullamento | `cancelled` | `cancelled` | `validation` |
| file non pubblicati tutti | `publication_failed` | `not_approved` | `technical_failure` |
| `GenerationConflict` (CAS) | `generation_conflict` | `not_approved` | `technical_failure` |
| altro errore del core | `technical_failure` | `not_approved` | `technical_failure` |
| `CommitOutcomeUnknown` | `commit_outcome_unknown` e una sola riconciliazione in sola lettura (`resolve_outcome`) | vedi sotto | vedi sotto |

Come la CLI (exit 1) e U-CAD-01 D-3, un'approvazione senza commit o con
commit incerto chiude il job come errore tecnico; `outcome` e `approval`
restano nello stato della run e il report precedente resta in Risultati.

`resolution` vale `published` (con `revision`), `conflicting_submission` o
`unavailable`, la decisione è `outcome_unknown` e il job termina con
`technical_failure`; oppure `not_published`:
in quel caso la preview torna `Validated`, il candidato viene ripubblicato con
un riferimento nuovo e la run resta `awaiting_decision` con l'errore in
`approval`. Nessun tentativo automatico. Mentre una decisione è attesa il
client rilegge lo slot a ogni polling, e dopo una richiesta di approvazione
fallita (anche una risposta persa) rilegge lo slot senza ripeterla: il
riferimento nuovo arriva anche se la risposta si è persa.

```json
"approval":{"schemaVersion":1,"outcome":"committed","revision":"4","resolution":null,
 "files":{"schemaVersion":1,"published_roles":["report","summary","audit","audit_summary"],
  "destination":{"schemaVersion":1,"local_files":"4","remote_files":"0","undetermined_files":"0","warning_acknowledged":false}}}
```

`files` è `null` se il callback non è stato chiamato; altrimenti elenca i
ruoli pubblicati, anche dopo un conflitto (i file restano dove sono e lo si
dice). Il client rifiuta una `revision` senza commit confermato,
`resolution` fuori da `commit_outcome_unknown`, un commit con meno di quattro
file, `approved` senza `committed`, `not_approved` o `outcome_unknown` senza
il loro esito, un `awaiting_decision` dopo un tentativo che non sia
`not_published`, `approved` senza terminale `validation` e `not_approved` o
`outcome_unknown` senza terminale `technical_failure`.

| Caso | Codice |
| --- | --- |
| Campo mancante o in più (anche un percorso), formato fuori enum, conferma non valida | `IPC_INVALID_MESSAGE` |
| Riferimento stale, conferma diversa, decisione già inviata | `IPC_STALE_CONTEXT`, nessun dialogo |
| `already_committed`, nessuna run con candidato | `IPC_INVALID_STATE` |
| Dialogo nativo fallito | `IPC_TECHNICAL_FAILURE` |

## Consultazione dello storico (U-CAD-07)

Decisioni dell'autore, 9 dicembre 2026:
1. diff: il core confronta la revisione N con lo storico che la precede
   (`HistoricalAuditService::prepare_committed`). È lo stesso audit prodotto
   dall'approvazione di N. Al renderer arrivano solo i conteggi; le righe si
   esportano con il dialogo nativo, con le regole di destinazione dell'audit
   di U-CAD-06;
2. provenienza per revisione e ricerca di un record per chiave: i valori
   della chiave si scrivono in un dialogo nativo aperto da Rust. La risposta
   porta solo revisione e invio;
3. isolamento: ogni lettura passa dall'archivio verificato con la sua chiave
   (`archive_ref`) e dal namespace che il core lega dai suoi soli parametri.
   Nessun percorso nel renderer. La radice per account resta a U-OPS-03;
4. Windows: dialogo della chiave Win32 con template in memoria
   (`DialogBoxIndirectParamW`); verificato solo per tipi, esecuzione NOT_RUN.

`history_namespace_parameters` aggiunge a ogni parametro `namespace: bool`:
`true` per i parametri che individuano la linea dello storico (per CAD solo
`sending_ulss`), `false` per il periodo, che appartiene a una run. Le
letture inviano solo i primi.

| Operazione | Payload | Risposta |
| --- | --- | --- |
| `history_read_snapshots` | linea, `after` | pagina di revisioni con provenienza |
| `history_read_diff` | linea, `revision` | `{started, rejection}` |
| `history_read_diff_state` | `{schemaVersion}` | `{diff}` |
| `history_read_diff_cancel` | `{schemaVersion}` | `{diff}` dopo la richiesta di annullamento |
| `history_read_diff_export` | `archive_ref`, `revision` | esito dell'export nativo |
| `history_read_record` | linea, `trace_id` | esito della ricerca |

La linea è `{schemaVersion, schema_ref, archive_ref, values}`: `schema_ref`
del catalogo, `archive_ref` dell'archivio verificato ora (un altro dà
`IPC_STALE_CONTEXT`), `values` nella forma di `history_namespace_check` con
esattamente i parametri `namespace: true`. Un parametro in più o in meno è
`invalid_binding`. Le revisioni (`after`, `revision`) sono testo decimale,
senza zeri iniziali, al più 20 cifre; `revision` è maggiore di zero.

**Revisioni.** `load_submission_page` legge al più 128 revisioni dopo
`after` (`null` = dall'inizio), in ordine:

```json
{"schemaVersion":2,"generation":"2","next":null,"rejection":null,
 "snapshots":[{"schemaVersion":1,"revision":"1","submission_id":"T1",
  "created_at":"2026-12-09T10:00:00+00:00","validator_version":"…",
  "validation_mode":"full","validation_status":"completed_valid",
  "state":"approved_immutable","proceed_consent":false,
  "reference_data":[{"schemaVersion":1,"dataset_id":"…","version":"…"}],
  "traces":[{"schemaVersion":1,"trace_id":"O","presence":"present","record_count":"2"},
            {"schemaVersion":1,"trace_id":"T","presence":"absent","record_count":null}]}]}
```

`created_at` è l'inizio della validazione, non il momento dell'approvazione: la
tabella lo mostra come «Inizio validazione» (T-UR-129). `submission_id` può
venire dalla CLI, che non lo limita: oltre 128 byte arriva tagliato a un
carattere intero e chiuso da «…», qui e nella ricerca di un record; ogni azione
nomina la revisione, mai questo testo (T-UR-126).

`next` è il cursore della pagina seguente quando la pagina è piena. La
pagina si ferma alla generazione che riporta: un commit di un'altra istanza
fra il legame della linea e la lettura aggiunge revisioni oltre quella
generazione, e queste restano alla lettura successiva. Le revisioni
approvate non cambiano, cresce solo la generazione, quindi la pagina è lo
storico com'era a quella generazione (review Codex R1-03). Rust
rifiuta come errore tecnico un buco nelle revisioni o una revisione di un
altro namespace; il client rifiuta revisioni non consecutive dopo il
cursore, oltre la generazione, un cursore su una pagina incompleta e
`record_count` incoerente con la presenza. Con un rifiuto `generation`,
`snapshots` e `next` sono `null` e `rejection` è un codice di archivio o di
namespace (`not_historical`, `invalid_request`, `invalid_binding`, codici di
storage e protezione), oppure `import_interrupted` (sezione «Archivio del flusso
e Full da Analisi»); gli stessi rifiuti valgono per il diff e per la ricerca.

**Diff.** `history_read_diff` verifica la linea e che `revision` non superi
la generazione (altrimenti `revision_unknown`), poi avvia un worker. Ne gira
uno alla volta: un secondo durante il calcolo dà `IPC_BUSY`. Il worker
carica lo snapshot, rifà l'audit sullo storico precedente
(`lookup_identity_occurrence_before`, nuova query della porta: SEARCH sugli
indici, senza scansioni) e scrive le righe in uno spool privato `0700`
(busta `{"format_version":1,"phase":"historical_revision","audit":…}`). Se
la generazione cambia durante il calcolo il diff fallisce con
`history_changed`, mai una risposta mista.

```json
{"schemaVersion":1,"diff":{"schemaVersion":1,"archive_ref":"…","revision":"2",
 "phase":"ready","reason":null,
 "counts":{"schemaVersion":1,"inserted":"1","updated":"0","disappeared":"0","reactivated":"0","unchanged":"1"},
 "traces":[{"schemaVersion":1,"trace_id":"O","presence":"present","baseline_revision":"1"}],
 "export":null}}
```

`phase` è `running`, `ready`, `failed` o `cancelled`. `counts` e `traces`
esistono solo con `ready`, `reason` solo con `failed`: `history_changed`,
`history_inconsistent`, `no_comparable_baseline`, `not_historical`,
`schema_incompatible`, `protection_incompatible`, codici di storage,
`technical_failure`. Un nuovo archivio o una nuova chiave annullano e
scartano il diff; la chiusura della finestra lo annulla.

**Export.** Solo per il diff `ready` mostrato (`archive_ref` e `revision`
uguali, altrimenti `IPC_STALE_CONTEXT`; un diff non pronto dà
`IPC_INVALID_STATE`). Rust apre il dialogo di salvataggio per `.jsonl` e
ricava `<file>` (righe) e `<file>.summary.json`. Applica le regole
dell'approvazione: niente archivio, spool, input, chiavi o documenti
attestati di questa istanza, niente cartelle o collegamenti. Un input già
letto da una run dell'istanza è riconosciuto dall'identità catturata alla
lettura, anche se poi è stato rinominato o un altro file ha preso il suo
percorso (review Codex R1-01); consenso per
destinazioni condivise e sovrascrittura chiesta a parte. I due file sono
atomici, uno dopo l'altro.

```json
{"schemaVersion":1,"disposition":"published","reason":null,
 "export":{"schemaVersion":1,"published_roles":["audit","audit_summary"],"destination":{…}}}
```

`disposition` è `published`, `failed` (con i ruoli pubblicati, anche
nessuno) o `not_requested` con `reason` `native_selection_cancelled`,
`native_confirmation_declined` o `destination_not_allowed`. L'ultimo export
resta anche in `diff.export`.

**Record.** Rust chiede al core i campi della chiave di record del tracciato
(`historical_record_key_fields`) e apre un dialogo nativo con un campo per
componente, limitato alla larghezza. I valori si scrivono come nel file. Il
core li riempie con il fill dichiarato, li riduce al valore logico e li
protegge con la chiave dell'archivio (`protect_historical_record_key`); poi
cerca l'ultima occorrenza nel namespace, con la generazione letta prima e
dopo.

```json
{"schemaVersion":2,"disposition":"found","reason":null,"field_id":null,"generation":"3",
 "occurrence":{"schemaVersion":1,"revision":"1","submission_id":"T1","created_at":"…","current":false}}
```

| `disposition` | `reason` | Altri campi |
| --- | --- | --- |
| `found` | `null` | `occurrence`, `generation`; `current` vale solo se la revisione è la generazione |
| `not_found` | `null` | `generation`: assente in questo archivio e namespace, non altrove |
| `cancelled` | `null` | dialogo annullato |
| `invalid` | `component_not_ascii`, `component_too_long`, `component_missing` | `field_id` del campo |
| `rejected` | `not_declared`, `history_changed`, codici di linea o di storage | — |

| Caso | Codice |
| --- | --- |
| Campo mancante o in più (anche un percorso), revisione non canonica | `IPC_INVALID_MESSAGE` |
| `archive_ref` non attuale, export di un diff non mostrato | `IPC_STALE_CONTEXT` |
| Un diff già in calcolo | `IPC_BUSY` |
| Export di un diff non pronto | `IPC_INVALID_STATE` |
| Dialogo nativo fallito, buco nelle revisioni | `IPC_TECHNICAL_FAILURE` |

## Profili cross-run SIOC (U-NORM-04)

Decisione dell'autore DEC-SIOC-SCOPE-01 (14 dicembre 2026): il profilo
operativo `SIOC 2026-04-20.cross-run-monthly.1` contiene solo i tracciati
1–3. 4.1 e 4.2 li invia solo Azienda Zero; la loro logica resta in
`cross-run.1`. Lo stesso percorso storico della sezione «Storico» esegue i
profili `cross_run_validation` del core (`HistoricalValidationService::validate`),
con queste differenze, tutte additive:

- **Preflight.** `history_namespace_check` lega il mese di invio
  (`reporting_month`) con `HistoricalValidationService::preflight_cross_run`
  e risponde `kind: "cross_run"`, `quarter: null`, `month`. Un profilo
  trimestrale (HOSPICE) lega il trimestre: `month: null`, `quarter`.
- **Avvio.** Un invio cross-run comprende tutti i tracciati del profilo: senza un
  input per ciascuno l'avvio risponde `rejection: "traces_required"` senza
  pubblicare omissioni né chiedere PROCEED. Il budget D09 usa lo stesso
  profilo (`historical_resource_preflight`).
- **Esito.** `outcome.cross_run` è `null` per una run snapshot; per una run
  cross-run riporta i conteggi del core (`CrossRunValidationSummary`), u64 e
  i64 come testo decimale:

```json
"cross_run":{"schemaVersion":2,"base_generation":"2","reporting_year":"2026","reporting_month":"2",
 "reporting_quarter":null,"initial_baseline":false,"unreported_errors":"0",
 "traces":[{"schemaVersion":1,"trace_id":"1","baseline_revision":"2","carry_forward_identical":"1",
  "new_records":"0","historical_key_content_mismatch":"0","reused_records":"0",
  "missing_previous_records":"0","indeterminate":false,"unknown_reason":null}]}
```

  Uno solo fra `reporting_month` e `reporting_quarter` è valorizzato, l'altro è
  `null`.
  `unknown_reason` è il nome della causa che il core assegna a un confronto
  indeterminato (per esempio `missing_initial_baseline`). Nessuna origine C1
  e nessuna omissione vengono pubblicate per una run cross-run. Lo slot
  dell'ultima run CAD sullo stesso archivio resta in Rust per tornare al CAD,
  ma con uno schema cross-run la GUI non lo chiede né mostra i pannelli
  origini/PROCEED; scegliendo di nuovo uno schema snapshot lo rilegge.
  `initial_baseline` è vero per ogni primo invio di gennaio: la GUI propone
  di approvarlo come baseline solo se l'esito è approvabile e ogni tracciato
  presente ha 0 record (`traces[].records`). Che i tracciati siano determinati
  non basta: un record senza chiave viene contato e rifiutato, ma non ha
  un'identità da confrontare (review Codex R3-01).
- **Approvazione.** Come per lo snapshot (U-CAD-06), sullo stesso candidato.
- **Consultazione.** Come per il CAD (sezione U-CAD-07): revisioni approvate
  della linea (`organisation_namespace`), diff di una revisione e ricerca di
  un record per chiave primaria. `history_namespace` del core risolve anche
  i profili cross-run; la chiave di un tracciato SIOC si scrive campo per
  campo nel dialogo nativo (per il tracciato 1: 1.1, 1.17, 1.18).

Verifica: `state::cad_e2e::sioc` registra le frame reali in
`apps/lintra-desktop/tests/sioc-e2e-transcript.json`, che
`cad-e2e.test.mjs` decodifica con il client della GUI.

## Archivio del flusso e Full da Analisi (M-FLUSSI-02)

Decisioni dell'autore D-09 e D-10 (15/12/2026) e del 16/12/2026; scelte
S-02 e S-05 nel dossier `docs/verification/m-flussi/M-FLUSSI.md`.

Ogni flusso storico ha un archivio predefinito nella cartella dati
dell'account, `storico/storico-<flusso>`; «Seleziona archivio storico» può
indicarne un altro, ricordato per l'account. Analisi e Storico lo risolvono
con la stessa funzione (`Preflight::resolve_active`). Un archivio mancante,
non valido o non accessibile è un rifiuto esplicito, mai uno storico vuoto
né un bootstrap: l'archivio si crea solo con «Crea l'archivio del flusso»
o si sostituisce con «Importa archivio storico».

Il Key ID e la posizione del file della chiave scelto una volta sono
ricordati per l'account (`storico/impostazioni.json`, cartella privata; mai
i byte della chiave) e ricaricati all'avvio con le stesse verifiche di una
scelta; un ricaricamento fallito è `key_reload_failed` alla prima
`history_archive_state`, e l'operatore sceglie di nuovo la chiave. Una chiave
che si trova proprio in `impostazioni.json` o nel suo file temporaneo
`impostazioni.json.tmp` vale per la sessione, ma le impostazioni non si scrivono
(`settings_unsaved`): il file della chiave non viene mai sostituito.

| Operazione | Payload | Risposta |
| --- | --- | --- |
| `history_archive_default` | `schema_ref` | `{state, active}` |
| `history_archive_create_default` | `schema_ref` | `{state, active}` |
| `history_archive_select` | `schema_ref` (dialogo nativo sulla cartella `storico`) | `{state, active}` |
| `history_archive_import` | `schema_ref` (dialogo nativo, poi conferma nativa) | `{state, active, imported}` |
| `analysis_history_start` | `plan_ref` | come `history_run_start` |

`state` è lo stato di `history_archive_state`; `active` è `{flow_id, name,
default}` (nome della cartella, mai un percorso) oppure `null`. Rifiuti in
`state.rejection`: quelli di archivio e ripristino, più `key_missing`,
`account_unavailable`, `not_historical`, `archive_exists`,
`settings_unsaved`, `archive_other_flow`, `import_declined`,
`import_interrupted`, `import_undone`, `import_left`. `active` e `rejection` sono due fatti
distinti: un rifiuto può convivere con l'archivio attivo di prima, e la GUI
mostra entrambi (T-UR-121). `settings_unsaved` vale anche dopo una creazione o
un import, quando la scelta precedente ricordata non si è potuta togliere
(T-UR-122).

L'import ripristina il backup scelto nella cartella `storico-<flusso>-importato-<data>` con il
ripristino isolato di U-OPS-08 (integrità, formato, protezione, storia
intera), rifiuta ogni revisione di un altro flusso, mostra nella conferma
nativa organizzazioni (i valori di namespace), periodi, revisioni e record e
segnala le organizzazioni diverse da quelle dell'archivio attuale (solo
informazione, decisione del 16/12). Confermato, l'archivio attuale è
rinominato `storico-<flusso>-sostituito-<data>` (mai cancellato) e la copia
diventa l'archivio del flusso, attivo senza riavvio; se il secondo rename
fallisce il primo viene annullato. Se anche l'annullamento fallisce, o Lintra si
chiude fra i due rename, restano entrambe le cartelle con la stessa data: la
prima operazione successiva sul flusso, anche dopo un riavvio, rimette al suo
posto l'archivio precedente; finché non ci riesce risponde `import_interrupted` e
non crea né usa un altro archivio (T-UR-120). Vale anche per un archivio
ricordato, scelto a mano o aperto con «Scegli l'archivio»:

- la risoluzione, la scelta e l'avvio di una run, da Analisi o da Storico,
  rilasciano l'archivio in uso, e nessuna run parte;
- la verifica del namespace e le letture (revisioni, diff, record) rifiutano con lo
  schema di quel flusso ma non rilasciano l'archivio, che può servire alla run di un
  altro flusso e resta valido per gli schemi che non hanno nulla da ripristinare.

Dopo `import_interrupted` la GUI chiede a Rust quale archivio è rimasto in uso,
toglie verifica, revisioni e diff mostrati e lascia il motivo. Senza archivio in
uso, rientrando in Storico lo risolve di nuovo.

Il ripristino riuscito si dice una volta (`import_undone`), nella prossima risposta
delle quattro operazioni della tabella per lo stesso archivio, cioè flusso e versione
con archivio separato: SIOC di aprile non riceve quello di SIOC di novembre. Vale anche
per un import annullato nel selettore; se la risposta porta già un altro rifiuto,
l'avviso resta per quella dopo. Se intanto un nuovo import dello stesso archivio
riesce, l'avviso cade, perché non c'è più nulla da ripetere: la copia rimasta è già
nominata nella conferma di quell'import.

La copia dell'import è un archivio apribile, e un altro programma può approvarvi una
revisione dopo la verifica. Per questo:

- il ripristino non la tocca: resta accanto all'archivio rimesso al suo posto e si può
  usare con «Seleziona archivio storico»;
- finché il ripristino è in sospeso, le due cartelle dell'import non si possono aprire
  dall'app (`archive_busy`);
- prima di installarla, o di rimuoverla dopo un rifiuto, l'import la verifica di nuovo.
  Se la storia non è più quella verificata, c'è un journal o la rimozione non riesce,
  la copia resta e la risposta è `import_left`, con l'archivio del flusso invariato.

`imported` è `{lines:[{organization, revisions, records, periods}], line_count,
organizations_differ, replaced}` o `null`. `lines` porta al più 32 linee e
`periods` al più 32 periodi per linea, nella forma `2027-01` o `2027-T1` letta
dal legame verificato della revisione (un periodo libero di vecchio formato resta
com'è), i testi al più 128 byte; `line_count` e
`revisions` dicono sempre quanti sono. La conferma nativa usa gli stessi limiti
(T-UR-127).
Nel core l'unica aggiunta è la lettura `verify_history_lines`.

`analysis_history_start` avvia Full di un profilo storico (CAD, SIOC) sul
piano preparato in Analisi: stesso producer, stessa run e stesso CAS di
`history_run_start`, con l'archivio del flusso risolto, ogni tracciato del
profilo obbligatorio (`traces_required`), ID di invio generato
(`analisi-<flusso>-<data>-<8 hex>`) e la politica dei dati di riferimento
dell'Analisi. Se il core produce una preview il worker la approva da solo
(`approve_reviewed` sulla review che ha generato, nessun dialogo): i quattro
file dell'approvazione vanno in una cartella nuova di
`storico/approvazioni`, con le verifiche di `prepare`; una destinazione che
chiederebbe un consenso (remota o indeterminata) rifiuta il commit
(`destination_not_local`). Una run fallita, interrotta, parziale, Unknown o
con violazioni non scrive nulla. LocalOnly non scrive mai.
`validation_start` rifiuta Full di un profilo storico (`IPC_INVALID_STATE`);
il renderer prova prima `analysis_history_start` e torna all'avvio
ordinario solo se Rust risponde `not_historical`.

## Cosa non attraversa l'IPC

Record, valori di correlazione delle origini C1, percorsi (anche del
documento di prova), byte del documento, chiave, report, contenuto dello
snapshot, `history_commitment`, righe dell'audit della run. I byte del
fingerprint compaiono solo dentro la conferma, come nella CLI. I valori di
correlazione compaiono solo nella conferma nativa dell'attestazione, fuori
dalla webview. Della run attraversano solo i fatti aggregati di
`history_run_state` (U-CAD-05): conteggi, stati e il verdetto del core.
Delle letture (U-CAD-07) attraversano provenienza, conteggi e revisioni:
le righe del diff vanno solo nei file dell'export nativo, i valori della
chiave di un record solo nel dialogo nativo, e l'identità protetta non
lascia Rust.

## Stato dell'implementazione

- Implementato (U-CAD-02): `apps/lintra-desktop/src-tauri/src/history.rs`,
  registrazione nel dispatcher, client e decoder stretti in
  `apps/lintra-desktop/src/ipc.ts`.
- Implementato (U-CAD-03): `apps/lintra-desktop/src-tauri/src/history/preflight.rs`,
  `HistoricalValidationService::preflight_snapshot` nel core, selettore
  nativo di cartelle in `native_picker.rs`, client in `ipc.ts`.
- Implementato (U-CAD-04): `apps/lintra-desktop/src-tauri/src/history/origins.rs`,
  `validate_snapshot_with_missing_origins` e `MissingHistoricalOrigin` nel
  core, client in `ipc.ts`.
- Implementato (U-CAD-05): il producer in
  `apps/lintra-desktop/src-tauri/src/history/run.rs` (worker, preview,
  gating, pubblicazione di origini e omissioni), le quattro operazioni della
  run, client in `ipc.ts` e la sezione «Storico» della GUI (`History.tsx`).
  Nel core solo il getter `ResolvedHistoricalSchema::schema`.
- Implementato (U-CAD-06): `apps/lintra-desktop/src-tauri/src/history/approval.rs`
  (dialoghi, destinazioni, spool dell'audit, pubblicazione dei quattro
  file), il ciclo di decisione in `history/run.rs` (`approve_reviewed`,
  `settle`), `history_candidate_approve`, client in `ipc.ts` e «Approva»
  nella sezione «Storico». Nessuna modifica al core.
- Implementato (U-CAD-07): `apps/lintra-desktop/src-tauri/src/history/read.rs`
  (revisioni, worker del diff, export nativo, ricerca per chiave), dialogo
  della chiave in `native_picker.rs` (GTK; Win32 verificato solo per tipi),
  le sei operazioni `history_read_*`, il flag `namespace` dei parametri,
  client in `ipc.ts` e il pannello «Consultazione dello storico» in
  `History.tsx`. Nel core, in modo additivo:
  `HistoricalValidationService::history_namespace`,
  `HistoricalAuditService::{for_profile, prepare_committed}`,
  `historical_record_key_fields`, `protect_historical_record_key` e il
  metodo di porta `lookup_identity_occurrence_before` (SQLite; gli altri
  adapter falliscono chiusi).
- Implementato (U-NORM-04): profili cross-run SIOC nel percorso storico
  (`history/preflight.rs`, `history/run.rs`, `start_history_run`),
  `preflight_cross_run`, il budget storico cross-run, `history_namespace`
  e la ricerca per chiave anche per profili cross-run nel core
  (`record_key_plans` del profilo compilato, letto solo dalla ricerca),
  client in `ipc.ts` e tabella del confronto in `History.tsx`.
- Implementato (M-FLUSSI-02): `history/preflight/storico.rs` (archivio del
  flusso, chiave ricordata, import), `approval::automatic`,
  `run::commit_automatically`, `Configuration::start_analysis_history`;
  nel core `SQLitePersistenceAdapter::verify_history_lines`; client in
  `ipc.ts`, stato dell'archivio ed esito dello storico in `RunPanel.tsx`,
  azioni del flusso in `History.tsx`.
